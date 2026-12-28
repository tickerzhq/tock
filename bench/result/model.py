"""Qwen2.5 in plain PyTorch with one LoRA adapter, for training and for sampling. No other training library.

Every prompt in a language begins with the same few thousand tokens, the guide to the language. Here they are read once
for a whole batch and not once for each answer. The numbers are the ones a separate pass for each answer gives:
bench/test/result_model.py holds this file to the Hugging Face model.
"""
import json, math
from pathlib import Path

import torch
import torch.nn.functional as F
from safetensors.torch import load_file, save_file
from torch.utils.checkpoint import checkpoint

PARTS = {"self_attn": ("q_proj", "k_proj", "v_proj", "o_proj"), "mlp": ("gate_proj", "up_proj", "down_proj")}


class Model:
    def __init__(self, folder: str, device: str, dtype: torch.dtype, rank: int, alpha: int, seed: int = 1):
        c = json.loads(Path(folder, "config.json").read_text())
        assert c["model_type"] == "qwen2" and not c.get("use_sliding_window"), "only the Qwen2 shape is written here"
        self.w, self.merged = {}, {}
        for f in sorted(Path(folder).glob("*.safetensors")):
            self.w.update({k: v.to(device, dtype) for k, v in load_file(f).items()})
        self.layers, self.heads, self.kv, self.eps = c["num_hidden_layers"], c["num_attention_heads"], c["num_key_value_heads"], c["rms_norm_eps"]
        self.dim, self.device, self.dtype = c["hidden_size"] // c["num_attention_heads"], device, dtype
        self.head = self.w.get("lm_head.weight", self.w["model.embed_tokens.weight"])
        theta = c.get("rope_theta") or c["rope_parameters"]["rope_theta"]
        self.inv = 1.0 / theta ** (torch.arange(0, self.dim, 2, device=device).float() / self.dim)
        # B starts at zero, so a new adapter changes nothing.
        self.scale, g, self.lora = alpha / rank, torch.Generator().manual_seed(seed), {}
        for i in range(self.layers):
            for part, names in PARTS.items():
                for n in names:
                    out, inp = self.w[f"model.layers.{i}.{part}.{n}.weight"].shape
                    a = (torch.rand(rank, inp, generator=g) * 2 - 1) * math.sqrt(3.0 / inp) / math.sqrt(3.0)
                    self.lora[f"{i}.{n}.a"] = a.to(device).requires_grad_()
                    self.lora[f"{i}.{n}.b"] = torch.zeros(out, rank, device=device, requires_grad=True)

    def params(self) -> list:
        return list(self.lora.values())

    def state(self) -> dict:
        return {k: v.detach().cpu().clone() for k, v in self.lora.items()}

    def restore(self, state: dict) -> None:
        with torch.no_grad():
            for k, v in self.lora.items():
                v.copy_(state[k])

    def save(self, path: str) -> None:
        save_file({k: v.half() for k, v in self.state().items()}, path)

    def _norm(self, x, name):
        y = x.float()
        return (y * torch.rsqrt(y.pow(2).mean(-1, keepdim=True) + self.eps)).to(x.dtype) * self.w[name]

    def _lin(self, x, i, part, n):
        k = f"model.layers.{i}.{part}.{n}"
        if self.merged:
            return F.linear(x, self.merged[k], self.w.get(k + ".bias"))
        a, b = self.lora[f"{i}.{n}.a"].to(x.dtype), self.lora[f"{i}.{n}.b"].to(x.dtype)
        return F.linear(x, self.w[k + ".weight"], self.w.get(k + ".bias")) + F.linear(F.linear(x, a), b) * self.scale

    def _mlp(self, x, i):
        return self._lin(F.silu(self._lin(x, i, "mlp", "gate_proj")) * self._lin(x, i, "mlp", "up_proj"), i, "mlp", "down_proj")

    def _turn(self, pos):
        """The rotary angles of some positions, broadcast over heads."""
        a = pos.float()[..., None] * self.inv
        a = torch.cat((a, a), -1).unsqueeze(-3)
        return a.cos().to(self.dtype), a.sin().to(self.dtype)

    @staticmethod
    def _rotate(x, turn):
        h = x.shape[-1] // 2
        return x * turn[0] + torch.cat((-x[..., h:], x[..., :h]), -1) * turn[1]

    def _qkv(self, x, i, turn):
        b, n, _ = x.shape
        f = lambda name, heads: self._lin(x, i, "self_attn", name).view(b, n, heads, self.dim).transpose(1, 2)
        return self._rotate(f("q_proj", self.heads), turn), self._rotate(f("k_proj", self.kv), turn), f("v_proj", self.kv)

    # Training: one long row that holds a tree. The guide first, then each task, then the answers to it.
    def _layer(self, x, i, turn, mask):
        h = self._norm(x, f"model.layers.{i}.input_layernorm.weight")
        q, k, v = self._qkv(h, i, turn)
        r = self.heads // self.kv
        y = F.scaled_dot_product_attention(q, k.repeat_interleave(r, 1), v.repeat_interleave(r, 1), attn_mask=mask)
        x = x + self._lin(y.transpose(1, 2).reshape(x.shape), i, "self_attn", "o_proj")
        return x + self._mlp(self._norm(x, f"model.layers.{i}.post_attention_layernorm.weight"), i)

    def logprobs(self, prefix: list, tasks: list, temperature: float = 1.0) -> list:
        """tasks: [(task tokens, [answer tokens, ...]), ...]. For each task and answer, the log probability of its tokens.

        An answer sees the guide, its own task and itself, at the positions it would have alone.
        """
        ids, pos, seg, at, want = list(prefix), list(range(len(prefix))), [(0, len(prefix), ())], [], []
        for t, answers in tasks:
            s = len(ids)
            ids += t
            pos += range(len(prefix), len(prefix) + len(t))
            seg.append((s, len(ids), ((0, len(prefix)),)))
            for a in answers:
                e, first = len(ids), len(prefix) + len(t)
                ids += a[:-1]
                pos += range(first, first + len(a) - 1)
                seg.append((e, len(ids), ((0, len(prefix)), (s, s + len(t)))))
                at += [s + len(t) - 1, *range(e, len(ids))]
                want += a
        n, d = len(ids), self.device
        mask = torch.zeros(n, n, dtype=torch.bool, device=d)
        for a, b, sees in seg:
            mask[a:b, a:b] = torch.ones(b - a, b - a, dtype=torch.bool, device=d).tril()
            for p, q in sees:
                mask[a:b, p:q] = True
        x = F.embedding(torch.tensor([ids], device=d), self.w["model.embed_tokens.weight"])
        turn = self._turn(torch.tensor([pos], device=d))
        for i in range(self.layers):
            x = checkpoint(self._layer, x, i, turn, mask[None, None], use_reentrant=False)
        x = self._norm(x[0, torch.tensor(at, device=d)], "model.norm.weight")
        want = torch.tensor(want, device=d)
        score = lambda h, w: -F.cross_entropy(F.linear(h, self.head).float() / temperature, w, reduction="none")
        lp = torch.cat([checkpoint(score, h, w, use_reentrant=False) for h, w in zip(x.split(512), want.split(512))])
        parts = iter(lp.split([len(a) for _, answers in tasks for a in answers]))
        return [[next(parts) for _ in answers] for _, answers in tasks]

    # Sampling: the guide is held once, and every row looks at the same copy of it.
    def _step(self, x, i, turn, shared, own, seen):
        """x: rows of new tokens. shared: the guide's keys and values. own: each row's. seen: what each may look at of its own."""
        b, n, _ = x.shape
        q, k, v = self._qkv(self._norm(x, f"model.layers.{i}.input_layernorm.weight"), i, turn)
        if own is not None:
            k, v = torch.cat((own[0], k), 2), torch.cat((own[1], v), 2)
        r, h = self.heads // self.kv, self.kv
        q = q.reshape(b, h, r * n, self.dim) / math.sqrt(self.dim)
        mine = (q @ k.transpose(2, 3)).float().masked_fill(~seen.repeat(1, r, 1)[:, None], -math.inf)
        if shared is None:
            p = mine.softmax(-1).to(x.dtype)
            y = p @ v
        else:
            flat = q.transpose(0, 1).reshape(h, b * r * n, self.dim)
            guide = (flat @ shared[0][0].transpose(1, 2)).view(h, b, r * n, -1).transpose(0, 1).float()
            p = torch.cat((guide, mine), -1).softmax(-1).to(x.dtype)
            size = guide.shape[-1]
            y = (p[..., :size].transpose(0, 1).reshape(h, b * r * n, size) @ shared[1][0]).view(h, b, r * n, self.dim).transpose(0, 1) + p[..., size:] @ v
        y = y.reshape(b, self.heads, n, self.dim).transpose(1, 2).reshape(b, n, -1)
        x = x + self._lin(y, i, "self_attn", "o_proj")
        return x + self._mlp(self._norm(x, f"model.layers.{i}.post_attention_layernorm.weight"), i), (k, v)

    @torch.no_grad()
    def read(self, prefix: list) -> list:
        """The guide's keys and values, a layer at a time."""
        n, d = len(prefix), self.device
        x, turn = F.embedding(torch.tensor([prefix], device=d), self.w["model.embed_tokens.weight"]), self._turn(torch.arange(n, device=d)[None])
        seen, out = torch.ones(1, n, n, dtype=torch.bool, device=d).tril(), []
        for i in range(self.layers):
            x, kv = self._step(x, i, turn, None, None, seen)
            out.append(kv)
        return out

    def _merge(self) -> None:
        """The adapter added into the weights, for as long as nothing is learned: a third of the work a token."""
        for k in self.lora:
            if k.endswith(".a"):
                i, n, _ = k.split(".")
                name = f"model.layers.{i}.{'mlp' if n in PARTS['mlp'] else 'self_attn'}.{n}"
                self.merged[name] = (self.w[name + ".weight"].float() + self.lora[k[:-1] + "b"] @ self.lora[k] * self.scale).to(self.dtype)

    def _read_tasks(self, tasks: list, guide: list, P: int) -> tuple:
        """The last hidden state, keys and values of some tasks, and which places are real. A task shorter than the longest is filled up behind."""
        d, wide = self.device, max(map(len, tasks))
        size, ids = torch.tensor([len(t) for t in tasks], device=d), torch.tensor([t + [0] * (wide - len(t)) for t in tasks], device=d)
        real, tril = torch.arange(wide, device=d)[None] < size[:, None], torch.ones(wide, wide, dtype=torch.bool, device=d).tril()[None]
        x, turn, own = F.embedding(ids, self.w["model.embed_tokens.weight"]), self._turn(P + torch.arange(wide, device=d)[None]), []
        for i in range(self.layers):
            x, kv = self._step(x, i, turn, guide[i], None, tril & real[:, None])
            own.append(kv)
        return x[torch.arange(len(tasks), device=d), size - 1], own, real, size

    @torch.no_grad()
    def sample(self, prefix: list, tasks: list, each: int, stop: set, most: int, temperature: float, top_p: float, rng: torch.Generator, at_once: int = 10 ** 9) -> list:
        """`each` answers to every task: [[(tokens, finished), ...], ...]. At most `at_once` are written together, and a finished one gives its place to the next task."""
        try:
            self._merge()
            return self._sample(prefix, tasks, each, stop, most, temperature, top_p, rng, max(at_once, each))
        finally:
            self.merged = {}

    def _sample(self, prefix, tasks, each, stop, most, temperature, top_p, rng, at_once):
        d, guide, P, ends = self.device, self.read(prefix), len(prefix), torch.tensor(sorted(stop), device=self.device)
        out, todo, history, step = [[] for _ in range(len(tasks) * each)], list(range(len(tasks))), [], 0
        live = torch.zeros(0, dtype=torch.long, device=d)
        while True:
            if step % 16 == 0:  # asking the GPU who is done costs time, so not at every token
                if history:
                    for r, col in zip(live.tolist(), torch.stack(history, 1).tolist()):
                        out[r].extend(col)
                    history = []
                    gone = over | (wrote >= most)
                    if int(gone.sum()) * 8 >= len(live) or (todo and int(gone.sum()) >= each) or bool(gone.all()):
                        keep = (~gone).nonzero()[:, 0]
                        live, over, wrote, size, x, real = live[keep], over[keep], wrote[keep], size[keep], x[keep], real[keep]
                        first = int(real.any(0).int().argmax()) if len(keep) else real.shape[1]  # places no row looks at any more
                        real, own = real[:, first:], [(k[keep][:, :, first:], v[keep][:, :, first:]) for k, v in own]
                while todo and len(live) + each <= at_once:
                    now = todo[: min(8, (at_once - len(live)) // each)]  # every token of a task looks at the whole guide, so a few tasks at a time
                    todo = todo[len(now):]
                    nx, nown, nreal, nsize = self._read_tasks([tasks[t] for t in now], guide, P)
                    many = lambda t: t.repeat_interleave(each, 0)
                    nx, nown, nreal, nsize = many(nx), [(many(k), many(v)) for k, v in nown], many(nreal), many(nsize)
                    rows = torch.tensor([t * each + e for t in now for e in range(each)], device=d)
                    none = lambda like: torch.zeros(len(rows), dtype=like, device=d)
                    if len(live) == 0:
                        x, own, real, size, live, over, wrote = nx, nown, nreal, nsize, rows, none(torch.bool), none(torch.long)
                        continue
                    wide = max(real.shape[1], nreal.shape[1])  # filled up in front, so that all rows go on at the same place
                    fill = lambda t: F.pad(t, (0, 0, wide - t.shape[2], 0))
                    front = lambda t: F.pad(t, (wide - t.shape[1], 0), value=False)
                    own = [(torch.cat((fill(k), fill(a))), torch.cat((fill(v), fill(b)))) for (k, v), (a, b) in zip(own, nown)]
                    x, real, size = torch.cat((x, nx)), torch.cat((front(real), front(nreal))), torch.cat((size, nsize))
                    live, over, wrote = torch.cat((live, rows)), torch.cat((over, none(torch.bool))), torch.cat((wrote, none(torch.long)))
                if len(live) == 0:
                    break
            logits = F.linear(self._norm(x, "model.norm.weight"), self.head).float() / temperature
            top, idx = logits.topk(min(1024, logits.shape[-1]), -1)  # the nucleus of a peaked distribution lies well inside
            p = (top - logits.logsumexp(-1, keepdim=True)).exp()
            p = p.masked_fill(p.cumsum(-1) - p > top_p, 0)
            new = idx.gather(1, torch.multinomial(p, 1, generator=rng))[:, 0]
            history.append(new)
            over, wrote, step = over | torch.isin(new, ends), wrote + 1, step + 1
            real = torch.cat((real, torch.ones(len(live), 1, dtype=torch.bool, device=d)), 1)
            turn, size = self._turn((P + size)[:, None]), size + 1
            x = F.embedding(new[:, None], self.w["model.embed_tokens.weight"])
            for i in range(self.layers):
                x, own[i] = self._step(x, i, turn, guide[i], own[i], real[:, None])
            x = x[:, 0]
        done = []
        for o in out:  # what was written after the end or past the limit, while others went on, is not part of the answer
            o = o[:most]
            cut = next((j for j, t in enumerate(o) if t in stop), None)
            done.append((o, False) if cut is None else (o[: cut + 1], True))
        return [done[r * each: (r + 1) * each] for r in range(len(tasks))]
