# Mind to mind in a few bits. One frozen model reads a request; a small program turns its hidden state into k bits; other frozen models,
# from other makers, get only those bits, written into them as one hidden state, and say what the request was about.
# Nobody is trained: a listener's meaning for a message is the average of its own hidden state on the training requests that make it.
import collections, hashlib, json, os, subprocess, sys, time, urllib.request
SMALL = os.environ.get("SMALL") == "1"; OUT = os.environ.get("OUT", "."); WORK = os.environ.get("WORK", "/tmp/mind"); os.makedirs(WORK, exist_ok=True); os.makedirs(OUT, exist_ok=True)
MODELS = json.loads(os.environ.get("MODELS", "null")) or {"qwen": "Qwen/Qwen3-4B-Base", "smol": "HuggingFaceTB/SmolLM3-3B-Base", "granite": "ibm-granite/granite-3.3-2b-base", "olmo": "allenai/OLMo-2-0425-1B"}
URL, SHA = "https://raw.githubusercontent.com/clinc/oos-eval/828f8093932c8fe6ca7936c3d2e52903b1c523de/data/data_full.json", "36923c3705a59e08fe9c3883d8bc2dd966ef93e22cb78ac41171782a698d56e0"
FR = (.6, .7, .8, .9); LISTEN = (.6, .7, .8, .9); READ = float(os.environ.get("READ", .8))  # how deep a state is read, and how deep one is written
MAKERS = list(MODELS)[:-1]  # the last one is a stranger: the search never asks what it felt
ASK = 'Request: "{}"\nTopic:'; T0 = time.time()
say = lambda *a: print(f"[{time.time() - T0:6.0f}]", *a, flush=True)

def data():
    p = f"{WORK}/clinc.json"
    if not os.path.exists(p): urllib.request.urlretrieve(URL, p)
    raw = open(p, "rb").read(); sha = hashlib.sha256(raw).hexdigest(); assert sha == SHA, sha
    import random; r = random.Random(7); d = json.loads(raw); out = {}
    for s in ("train", "val", "test"):
        by = collections.defaultdict(list)
        for t, l in d[s]: by[l].append(t)
        keep = {"train": 4 if SMALL else 100, "val": 2 if SMALL else 20, "test": 1 if SMALL else 10}[s]
        rows = [(t, l) for l in sorted(by) for t in r.sample(by[l], keep)]; r.shuffle(rows); out[s] = rows
    return out, sha

class Mind:
    """One frozen model: it can read a request, have a state written into it, and rank the topics."""
    def __init__(s, tag, dev):
        import torch; from transformers import AutoModelForCausalLM, AutoTokenizer
        s.t = torch; torch.set_grad_enabled(False); s.dev = dev; s.tag = tag
        s.tok = AutoTokenizer.from_pretrained(MODELS[tag]); s.m = AutoModelForCausalLM.from_pretrained(MODELS[tag], dtype=torch.float16 if dev != "cpu" else torch.float32).eval().to(dev)
        s.pad = s.tok.pad_token_id if s.tok.pad_token_id is not None else (s.tok.eos_token_id or 0); s.L = s.m.config.num_hidden_layers; s.put = None; s.keep = {}
        s.names = sorted({l for _, l in DATA["train"]}); ids = [s.tok(" " + n.replace("_", " "), add_special_tokens=False).input_ids for n in s.names]; W = max(map(len, ids))
        s.nid = torch.tensor([a + [s.pad] * (W - len(a)) for a in ids], device=dev); s.nmask = torch.tensor([[1] * len(a) + [0] * (W - len(a)) for a in ids], device=dev)
        for i, b in enumerate(s.m.model.layers): b.register_forward_hook(s.hook(i + 1))
    def at(s, f): return max(1, round(s.L * f))
    def hook(s, i):
        def f(mod, a, o):
            h = o[0] if isinstance(o, tuple) else o
            if s.put and s.put[0] == i and h.shape[1] > 1: h = h.clone(); h[:, -1] = s.put[1].to(h.dtype); o = (h,) + tuple(o[1:]) if isinstance(o, tuple) else h
            if i in s.keep: s.keep[i] = h[:, -1]
            return o
        return f
    def prefix(s, texts):
        ids = [s.tok(ASK.format(x)).input_ids for x in texts]; W = max(map(len, ids))
        x = s.t.tensor([[s.pad] * (W - len(a)) + a for a in ids], device=s.dev); k = s.t.tensor([[0] * (W - len(a)) + [1] * len(a) for a in ids], device=s.dev); return x, k, (k.cumsum(1) - 1).clamp(min=0)
    def read(s, texts, fr, b=64):
        order = sorted(range(len(texts)), key=lambda i: len(texts[i])); out = s.t.zeros(len(fr), len(texts), s.m.config.hidden_size)
        for a in range(0, len(texts), b):
            ix = order[a:a + b]; x, k, p = s.prefix([texts[i] for i in ix]); s.keep = {s.at(f): None for f in fr}; s.m.model(input_ids=x, attention_mask=k, position_ids=p, use_cache=False)
            for j, f in enumerate(fr): out[j, ix] = s.keep[s.at(f)].float().cpu()
        s.keep = {}; return out
    def rank(s, texts=None, states=None, layer=None, b=2):
        """Log likelihood of each topic's name: after reading texts, or after a blank request with states written in."""
        t = s.t; n = len(texts if texts is not None else states); out = []; N, W = s.nid.shape; scale = getattr(s.m.config, "logits_scaling", 1)
        for a in range(0, n, b):
            m = min(b, n - a); x, k, p = s.prefix(texts[a:a + b] if texts is not None else ["..."] * m); s.put = None if states is None else (layer, states[a:a + b].to(s.dev))
            o = s.m(input_ids=x, attention_mask=k, position_ids=p, use_cache=True, logits_to_keep=1); s.put = None; first = t.log_softmax(o.logits[:, -1].float(), -1)[:, s.nid[:, 0]]
            c = o.past_key_values; c.batch_repeat_interleave(N)
            ids = s.nid.repeat(m, 1); mk = s.nmask.repeat(m, 1); q = p[:, -1:].repeat_interleave(N, 0) + 1 + t.arange(W, device=s.dev)
            h = s.m.model(input_ids=ids[:, :-1], attention_mask=t.cat([k.repeat_interleave(N, 0), mk[:, :-1]], 1), position_ids=q[:, :-1], past_key_values=c, use_cache=True).last_hidden_state
            # every word of the vocabulary for every token is too much to hold at once, so a few names at a time
            rest = t.cat([(t.log_softmax(s.m.lm_head(h[i:i + 48]).float() / scale, -1).gather(-1, ids[i:i + 48, 1:, None])[..., 0] * mk[i:i + 48, 1:]).sum(1) for i in range(0, len(h), 48)]).reshape(m, N); out.append((first + rest).cpu())
        return t.cat(out)
    def words(s, states, layer, new=6, b=64):
        """What a message makes it say, in its own words."""
        out = []
        for a in range(0, len(states), b):
            m = min(b, len(states) - a); x, k, p = s.prefix(["..."] * m); s.put = (layer, states[a:a + b].to(s.dev)); o = s.m(input_ids=x, attention_mask=k, position_ids=p, use_cache=True, logits_to_keep=1); s.put = None; ids = []
            for i in range(new):
                y = o.logits[:, -1].argmax(-1, keepdim=True); ids.append(y); k = s.t.cat([k, s.t.ones_like(y)], 1)
                o = s.m(input_ids=y, attention_mask=k, position_ids=p[:, -1:] + 1 + i, past_key_values=o.past_key_values, use_cache=True)
            out += [x.split("\n")[0].strip() for x in s.tok.batch_decode(s.t.cat(ids, 1))]
        return out

DATA, DSHA = data()

def phase_read(tag, dev):
    import torch; m = Mind(tag, dev); r = {"sender": {}, "listener": {}}
    for s, rows in DATA.items(): h = m.read([x for x, _ in rows], sorted(set(FR + LISTEN))); r[s] = h.half()
    r["fr"] = sorted(set(FR + LISTEN)); torch.save(r, f"{WORK}/{tag}.pt"); say(tag, "read", {s: tuple(r[s].shape) for s in DATA}, "finite", bool(torch.isfinite(r["train"]).all()))
    # the blank's own ranking, what reading the request itself gives, and its own state written back in, by depth
    names = m.names; gold = {s: torch.tensor([names.index(l) for _, l in DATA[s]]) for s in DATA}; res = {}; base = m.rank(texts=["..."]); V = 300 if not SMALL else 20
    val = lambda z: acc(z - base, gold["val"][:V]); res["reads the request, val"] = val(m.rank(texts=[x for x, _ in DATA["val"][:V]]))
    for f in LISTEN: res[f"its own state at {f}, val"] = val(m.rank(states=r["val"][r["fr"].index(f)][:V].float(), layer=m.at(f)))
    # the listener's depth is the one where its own average state for a topic says that topic best on val
    json.dump(res, open(f"{WORK}/{tag}.read.json", "w")); say(tag, res)

def acc(z, g):
    top = z.topk(5, -1).indices; return [round((top[:, 0] == g).float().mean().item(), 4), round((top == g[:, None]).any(-1).float().mean().item(), 4)]

# ---- the languages: programs that turn a state into k bits. None of them sees a topic's name or a label.
def spread(tags):
    """What the listeners felt while reading the same requests: each one's states, on its 48 widest directions, equally loud. The target of the search."""
    import torch; out = {s: [] for s in DATA}
    for g in tags:
        r = torch.load(f"{WORK}/{g}.pt"); h = {s: r[s][r["fr"].index(READ)].float() for s in DATA}; mu = h["train"].mean(0); h = {s: x - mu for s, x in h.items()}
        big = h["train"].abs().mean(0); ok = big < 20 * big.median(); h = {s: x * ok for s, x in h.items()}
        _, S, Vh = torch.linalg.svd(h["train"][:: max(1, len(h["train"]) // 4000)], full_matrices=False); P = Vh[:48].T; sc = (h["train"] @ P).pow(2).sum(1).mean().sqrt()
        for s in DATA: out[s].append(h[s] @ P / sc)
    return {s: torch.cat(v, 1) / len(tags) ** .5 for s, v in out.items()}

def heard(c, Y, d, Z, k, lam=1.):
    """How much of what they felt on new requests d,Z the message alone tells, after learning it on c,Y. 1 is all, 0 is nothing. c: B x n codes."""
    import torch; B, n = c.shape; K = 1 << k; off = torch.arange(B, device=c.device)[:, None] * K; i = (c + off).reshape(-1)
    s = torch.zeros(B * K, Y.shape[1], device=Y.device).index_add_(0, i, Y.repeat(B, 1)); q = torch.zeros(B * K, device=Y.device).index_add_(0, i, torch.ones(B * n, device=Y.device))
    p = (s / (q + lam)[:, None])[(d + off).reshape(-1)].reshape(B, *Z.shape); return 1 - (p - Z).pow(2).sum((1, 2)) / Z.pow(2).sum()

def phase_evolve(sender, k, dev, seconds, reads=16, seed=0, mode="checked"):
    """The search. A program is k bits; a bit is a sum of `reads` numbers of the state, each times a whole number from -7 to 7, held against a whole number.
    A changed program replaces the old one only when the listeners get more from it on two halves of the requests it has not learned from."""
    import torch; g = torch.Generator(device=dev).manual_seed(seed); R = lambda hi, *sh: torch.randint(0, hi, sh, generator=g, device=dev)
    X, Y = whole(sender, dev)["train"], spread(MAKERS)["train"].to(dev); n = len(X); a = n // 2; h = (n - a) // 2; X1, Y1, X2, Y2, X3, Y3 = X[:a], Y[:a], X[a:a + h], Y[a:a + h], X[a + h:], Y[a + h:]; D = X.shape[1]
    B = 48 if dev != "cpu" else 16; two = 2 ** torch.arange(k, device=dev)
    ix, w = R(D, k, reads), R(15, k, reads) - 7; summed = lambda X, ix, w: torch.einsum("nbr,br->nb", X[:, ix].float(), w.float()); th = summed(X1, ix, w).median(0).values.round()
    code = lambda X, ix, w, th: ((summed(X, ix, w) > th).long() * two).sum(1)
    bits = {j: (summed(x, ix, w) > th) for j, x in ((1, X1), (2, X2), (3, X3))}; now = [heard((bits[1] * two).sum(1)[None], Y1, (bits[j] * two).sum(1)[None], y, k)[0].item() for j, y in ((2, Y2), (3, Y3))]
    trail = [[0, 0, round(sum(now) / 2, 5)]]; tried = kept = 0; t0 = time.time(); rate = 1.; best = (sum(now), ix.clone(), w.clone(), th.clone())
    while time.time() - t0 < seconds:
        # B changed copies, each with one bit changed: a read moved, a weight moved, the line moved, or the whole bit new
        b = int(R(k, 1)); I, Wt = ix[b].repeat(B, 1), w[b].repeat(B, 1); what = R(4, B); r = R(reads, B); e = torch.arange(B, device=dev)
        I[e, r] = torch.where(what == 0, R(D, B), I[e, r]); Wt[e, r] = torch.where((what == 0) | (what == 1), R(15, B) - 7, Wt[e, r]); f = what == 3; I[f] = R(D, B, reads)[f]; Wt[f] = (R(15, B, reads) - 7)[f]
        s1 = torch.einsum("nbr,br->bn", X1[:, I].float(), Wt.float()); q = torch.where(what == 2, .3 + .4 * torch.rand(B, generator=g, device=dev), .5 * torch.ones(B, device=dev)); srt = s1.sort(1).values; t = srt[e, (q * (srt.shape[1] - 1)).long()].round()
        def codes(X, s, old): base = (old * two).sum(1) - old[:, b].long() * two[b]; return base[None] + (s > t[:, None]).long() * two[b]
        c1 = codes(X1, s1, bits[1]); s2 = torch.einsum("nbr,br->bn", X2[:, I].float(), Wt.float()); s3 = torch.einsum("nbr,br->bn", X3[:, I].float(), Wt.float())
        v2, v3 = heard(c1, Y1, codes(X2, s2, bits[2]), Y2, k), heard(c1, Y1, codes(X3, s3, bits[3]), Y3, k); tried += B
        if mode == "checked": j = int((v2 + v3).argmax()); ok = v2[j] > now[0] and v3[j] > now[1]
        else: j = int(R(B, 1)); ok = bool(torch.rand(1, generator=g, device=dev) < PLACEBO)  # the same changes, kept as often, without asking whether they help
        if ok:
            ix[b], w[b], th[b] = I[j], Wt[j], t[j]; bits[1][:, b], bits[2][:, b], bits[3][:, b] = s1[j] > t[j], s2[j] > t[j], s3[j] > t[j]; now = [v2[j].item(), v3[j].item()]; kept += 1; trail.append([tried, kept, round(sum(now) / 2, 5)])
            if sum(now) > best[0]: best = (sum(now), ix.clone(), w.clone(), th.clone())
    if len(trail) > 400: trail = trail[:: len(trail) // 300] + trail[-1:]
    return {"sender": sender, "k": k, "reads": reads, "mode": mode, "tried": tried, "kept": kept, "trail": trail, "at": ix.tolist(), "w": w.tolist(), "line": [int(x) for x in th]}
PLACEBO = .0
def dist(X, C): return (X.pow(2).sum(1)[:, None] - 2 * X @ C.T + C.pow(2).sum(1)[None])
def groups(Y, K, g, rounds=30):
    import torch; C = Y[torch.randperm(len(Y), generator=g, device=Y.device)[:K]]
    for _ in range(rounds):
        c = torch.cat([dist(y, C).argmin(1) for y in Y.split(4096)]); n = torch.bincount(c, minlength=K); C = torch.where(n[:, None] > 0, torch.zeros_like(C).index_add_(0, c, Y) / n.clamp(min=1)[:, None], C)
    return c
def phase_near(sender, k, dev, seconds, reads=32, seed=0, mode="checked"):
    """The search. A program looks at `reads` numbers of the state and says which of 2^k short lists of whole numbers they are nearest to: that is the message.
    It starts from groups of requests the listeners felt alike. A changed program, one that looks at another number or has its lists made again, replaces
    the old one only when the listeners get more from it on two halves of the requests it has not learned from."""
    import torch; g = torch.Generator(device=dev).manual_seed(seed); K = 1 << k; X, Y = whole(sender, dev)["train"].float(), spread(MAKERS)["train"].to(dev); n = len(X); a = n * 6 // 10; h = (n - a) // 2; D = X.shape[1]
    cut = {1: slice(0, a), 2: slice(a, a + h), 3: slice(a + h, n)}; Y1 = Y[cut[1]]
    def lists(c, ix): q = torch.bincount(c, minlength=K).clamp(min=1); return (torch.zeros(K, ix.numel(), device=dev).index_add_(0, c, X[cut[1]][:, ix]) / q[:, None]).round().clamp(-99, 99)
    def score(d): c = d.argmin(1); return [heard(c[cut[1]][None], Y1, c[cut[j]][None], Y[cut[j]], k)[0].item() for j in (2, 3)]
    c = groups(Y1, K, g); m = lists(c, torch.arange(D, device=dev)); q = torch.bincount(c, minlength=K).float(); told = (q[:, None] * m.pow(2)).sum(0) / X[cut[1]].pow(2).sum(0).clamp(min=1)
    ix = told.topk(reads).indices; C = lists(c, ix); d = dist(X[:, ix], C); now = score(d); trail = [[0, 0, round(sum(now) / 2, 5)]]; tried = kept = 0; t0 = time.time(); best = (sum(now), ix.clone(), C.clone())
    while time.time() - t0 < seconds:
        tried += 1; r = int(torch.randint(0, reads, (1,), generator=g, device=dev)); what = float(torch.rand(1, generator=g, device=dev)); ix2, C2 = ix.clone(), C.clone(); own = d[cut[1]].argmin(1)
        if what < .7:  # look at another number instead of this one
            ix2[r] = torch.multinomial(told, 1, generator=g) if what < .5 else torch.randint(0, D, (1,), generator=g, device=dev); C2[:, r] = lists(own, ix2[r:r + 1])[:, 0]; d2 = d - (X[:, ix[r]][:, None] - C[:, r][None]).pow(2) + (X[:, ix2[r]][:, None] - C2[:, r][None]).pow(2)
        else:  # the lists made again: from what each now stands for, or some of them moved to where the listeners are told least
            if what > .85: y = torch.zeros(K, Y.shape[1], device=dev).index_add_(0, own, Y1) / (torch.bincount(own, minlength=K) + 1.)[:, None]; own = torch.where(torch.rand(len(own), generator=g, device=dev) < .3, dist(Y1, y).argmin(1), own)
            C2 = lists(own, ix2); d2 = dist(X[:, ix2], C2)
        v = score(d2); ok = v[0] > now[0] and v[1] > now[1] if mode == "checked" else bool(torch.rand(1, generator=g, device=dev) < PLACEBO)
        if ok:
            ix, C, d, now = ix2, C2, d2, v; kept += 1; trail.append([tried, kept, round(sum(now) / 2, 5)])
            if sum(now) > best[0]: best = (sum(now), ix.clone(), C.clone())
    if len(trail) > 400: trail = trail[:: len(trail) // 300] + trail[-1:]
    return {"sender": sender, "k": k, "reads": reads, "mode": mode, "tried": tried, "kept": kept, "trail": trail, "at": ix.tolist(), "lists": C.int().tolist()}

_W = {}
def whole(tag, dev):
    """The state a program reads, as whole numbers: 16ths of how much each number usually moves."""
    import torch
    if tag not in _W:
        r = torch.load(f"{WORK}/{tag}.pt"); j = r["fr"].index(READ); mu = r["train"][j].float().mean(0); sd = r["train"][j].float().std(0) + 1e-6
        _W[tag] = ({s: ((r[s][j].float() - mu) / sd * 16).round().clamp(-2 ** 11, 2 ** 11) for s in DATA}, mu, sd)
    return {s: x.to(dev) for s, x in _W[tag][0].items()}
def run_program(p, X):
    import torch
    if "lists" in p: C = torch.tensor(p["lists"], device=X.device).float(); x = X[:, torch.tensor(p["at"], device=X.device)].float(); return torch.cat([dist(y, C).argmin(1) for y in x.split(4096)])
    s = torch.einsum("nbr,br->nb", X[:, torch.tensor(p["at"], device=X.device)].float(), torch.tensor(p["w"], device=X.device).float()); return ((s > torch.tensor(p["line"], device=X.device)).long() * 2 ** torch.arange(p["k"], device=X.device)).sum(1)

def textbook(sender, k, dev):
    """What a textbook would do, with every number of the state and no limit on the arithmetic."""
    import torch; X = {s: x.float() for s, x in whole(sender, dev).items()}; two = 2 ** torch.arange(k, device=dev); g = torch.Generator(device=dev).manual_seed(1); out = {}
    _, _, Vh = torch.linalg.svd(X["train"][:: max(1, len(X["train"]) // 6000)], full_matrices=False); Z = {s: x @ Vh[:k].T for s, x in X.items()}
    out["signs of the widest directions"] = {s: ((z > 0).long() * two).sum(1) for s, z in Z.items()}
    Q = torch.linalg.qr(torch.randn(k, k, generator=g, device=dev))[0]  # iterative quantization (Gong and Lazebnik, 2011)
    for _ in range(60): U, _, Wh = torch.linalg.svd(torch.sign(Z["train"] @ Q).T @ Z["train"]); Q = (U @ Wh).T
    out["iterative quantization"] = {s: ((z @ Q > 0).long() * two).sum(1) for s, z in Z.items()}
    P = torch.randn(X["train"].shape[1], k, generator=g, device=dev); out["random signs"] = {s: ((x @ P > 0).long() * two).sum(1) for s, x in X.items()}
    V = {s: x @ Vh[:256].T for s, x in X.items()}; C = V["train"][torch.randperm(len(V["train"]), generator=g, device=dev)[: 1 << k]]  # k-means
    if len(C) == 1 << k:
        for _ in range(40):
            c = torch.cat([torch.cdist(x, C).argmin(1) for x in V["train"].split(2048)]); n = torch.bincount(c, minlength=1 << k); C = torch.where(n[:, None] > 0, torch.zeros_like(C).index_add_(0, c, V["train"]) / n.clamp(min=1)[:, None], C)
        out["nearest of 2^k averages"] = {s: torch.cat([torch.cdist(x, C).argmin(1) for x in v.split(2048)]) for s, v in V.items()}
    return out

def meaning(c, H, k, scale=1., n=None):
    """A listener's dictionary: for each message, the average of its own states on the requests that made it, pulled to its usual state when few did."""
    import torch; c, H = c[:n], H[:n].float(); mu = H.mean(0); s = torch.zeros(1 << k, H.shape[1]).index_add_(0, c, H - mu); q = torch.bincount(c, minlength=1 << k); return mu + scale * s / (q + 1.)[:, None], q

def phase_hear(tag, dev, langs):
    import torch; m = Mind(tag, dev); r = torch.load(f"{WORK}/{tag}.pt"); g = {s: torch.tensor([m.names.index(l) for _, l in DATA[s]]) for s in DATA}; base = m.rank(texts=["..."]); res = {}; test = [x for x, _ in DATA["test"]]; V = 20 if SMALL else 600
    # depth and loudness are chosen once, on val, with the plain textbook language, and then used for every language
    c = langs["pick"]; tries = {}
    for f in LISTEN:
        for scale in (1., 2.): D, _ = meaning(c["train"], r["train"][r["fr"].index(f)], c["k"], scale); tries[(f, scale)] = acc(m.rank(states=D[c["val"][:V]], layer=m.at(f)) - base, g["val"][:V])
    f, scale = max(tries, key=lambda x: sum(tries[x])); H = r["train"][r["fr"].index(f)]; l = m.at(f); res["picked"] = {"depth": f, "layer": l, "of": m.L, "scale": scale, "val": {f"{a} x{b}": v for (a, b), v in tries.items()}}; say(tag, res["picked"])
    def hear(c, k, n=None):
        D, q = meaning(c["train"], H, k, scale, n); u, inv = torch.unique(c["test"], return_inverse=True); return (m.rank(states=D[u], layer=l) - base)[inv], D, q
    z = m.rank(texts=test) - base; res["reads the request"] = acc(z, g["test"]); res["its own state"] = acc(m.rank(states=r["test"][r["fr"].index(f)].float(), layer=l) - base, g["test"]);
    res["the usual state"] = acc((m.rank(states=H.float().mean(0)[None], layer=l) - base).expand(len(test), -1), g["test"])
    for name, w in langs["texts"].items(): res[name] = acc(m.rank(texts=w) - base, g["test"])
    say(tag, {k: v for k, v in res.items() if k != "picked"}); save(tag, res); pred = {}
    for name, c in langs["codes"].items():
        z, D, q = hear(c, c["k"]); res[name] = acc(z, g["test"]); pred[name] = z.argmax(-1); perm = torch.randperm(len(test), generator=torch.Generator().manual_seed(3)); res[name + ", another request's message"] = acc(z[perm], g["test"])
        # what the message holds at most for this: the most common topic behind it in training, which uses the answers
        t = torch.zeros(1 << c["k"], 150).index_put_((c["train"], g["train"]), torch.ones(len(g["train"])), accumulate=True); res[name + ", looked up with the answers"] = acc(t[c["test"]] + 1e-3 * torch.rand(150), g["test"]); say(tag, name, "HEARD", res[name], "control", res[name + ", another request's message"], "ceiling, no model", res[name + ", looked up with the answers"]); save(tag, res)
    c = langs["codes"][langs["main"]]; res["by requests heard"] = {n: acc(hear(c, c["k"], n)[0], g["test"]) for n in (100, 300, 1000, 3000, len(H))}; save(tag, res)
    # every message there is
    _, D, q = hear(c, c["k"]); z = m.rank(states=D, layer=l) - base; w = m.words(D, l); json.dump({"model": MODELS[tag], "top": [[m.names[i] for i in row] for row in z.topk(3, -1).indices.tolist()], "says": w, "requests": q.tolist()}, open(f"{OUT}/every-{tag}.json", "w")); say(tag, "every message heard", len(w), w[:12])

def save(tag, res): json.dump(res, open(f"{OUT}/heard-{tag}.json", "w"), indent=1)
def phase_texts(sender, dev):
    """The same thought in words: the sender names the topic in one word and in three."""
    import torch; m = Mind(sender, dev); out = {}; shot = 'Request: "how do i get a stain out of my shirt"\nTopic: laundry\n\nRequest: "who won the game last night"\nTopic: sports scores\n\n'
    for what, new in (("one word from the sender", 1), ("three words from the sender", 3)):
        got = []; T = [x for x, _ in DATA["test"]]
        for a in range(0, len(T), 32):
            m.tok.padding_side = "left"; m.tok.pad_token = m.tok.pad_token or m.tok.eos_token; e = m.tok([shot + ASK.format(x) for x in T[a:a + 32]], return_tensors="pt", padding=True).to(dev); y = m.m.generate(**e, max_new_tokens=8, do_sample=False, pad_token_id=m.tok.pad_token_id)
            got += [" ".join(z.split("\n")[0].split()[:new]) for z in m.tok.batch_decode(y[:, e.input_ids.shape[1]:], skip_special_tokens=True)]
        out[what] = got; say(what, got[:8], "bytes", sum(len(x.encode()) for x in got) / len(got))
    json.dump(out, open(f"{WORK}/texts.json", "w")); json.dump(out, open(f"{OUT}/texts.json", "w"))

def main():
    import torch; G = torch.cuda.device_count(); dev = lambda i: f"cuda:{i % G}" if G else "cpu"; tags = list(MODELS); S = tags[0]; ks = (4, 6, 8, 10, 12) if not SMALL else (4, 6, 8); K = max(ks[-2:]) if not SMALL else 8
    say("gpus", G, "models", MODELS, "data", DSHA, {s: len(x) for s, x in DATA.items()})
    def each(phase, jobs):  # two at a time, one on each card
        run = {}; jobs = list(jobs)
        while jobs or run:
            for i in range(max(G, 1)):
                if i in run and run[i].poll() is not None: assert run[i].returncode == 0, (phase, run[i].args); del run[i]
                if i not in run and jobs: run[i] = subprocess.Popen([sys.executable, "-u", __file__, phase, dev(i), *jobs.pop(0)])
            time.sleep(1)
    each("read", [[t] for t in tags] ); each("texts", [[S]])
    T = float(os.environ.get("EVOLVE", 420)); jobs = [[S, str(k), "checked", str(T)] for k in ks] + [[t, str(K), "checked", str(T)] for t in tags[1:]] + [[S, str(K), "placebo", str(T / 3)]]
    # nothing said about messages means anything unless a model can hear its own state, whole, written into a blank request
    own = {t: json.load(open(f"{WORK}/{t}.read.json")) for t in tags}; say("own state against reading", {t: [o["reads the request, val"][0], max(v[0] for n, v in o.items() if "own state" in n)] for t, o in own.items()})
    json.dump(own, open(f"{OUT}/own.json", "w"), indent=1); assert all(max(v[0] for n, v in o.items() if "own state" in n) >= .5 * o["reads the request, val"][0] for o in own.values()), "a model does not hear its own state"
    each("near", jobs[:-1]); each("near", jobs[-1:])  # the control keeps as often as the checked search did, so that has to be over
    P = {n: json.load(open(f"{WORK}/p-{n}.json")) for n in [f"{j[0]}-{j[1]}-{j[2]}" for j in jobs]}; json.dump(P, open(f"{OUT}/programs.json", "w"))
    codes = {}
    for n, p in P.items(): X = whole(p["sender"], "cpu"); codes[f"{p['sender']}, {p['k']} bits, {'evolved' if p['mode'] == 'checked' else 'changed without the check'}"] = {"k": p["k"], **{s: run_program(p, x) for s, x in X.items()}}
    d0 = dev(0); Y = {s: y.to(d0) for s, y in spread(MAKERS).items()}; fit = {}
    for k in ks:
        for n, c in textbook(S, k, d0).items(): codes[f"{S}, {k} bits, {n}"] = {"k": k, **{s: x.cpu() for s, x in c.items()}}
    for n, c in codes.items(): fit[n] = round(heard(c["train"].to(d0)[None], Y["train"], c["test"].to(d0)[None], Y["test"], c["k"])[0].item(), 4)
    json.dump(fit, open(f"{OUT}/fit.json", "w"), indent=1); say(fit); main = f"{S}, {K} bits, evolved"
    torch.save({"pick": codes[f"{S}, {K} bits, iterative quantization"], "codes": codes, "main": main, "texts": json.load(open(f"{WORK}/texts.json"))}, f"{WORK}/langs.pt"); json.dump({n: c["test"].tolist() for n, c in codes.items()}, open(f"{OUT}/messages.json", "w"))
    X, mu, sd = whole(S, "cpu"), _W[S][1], _W[S][2]; p = P[f"{S}-{K}-checked"]; at = sorted({i for b in p["at"] for i in (b if isinstance(b, list) else [b])}); json.dump({"at": at, "states": X["test"][:, at].int().tolist(), "requests": DATA["test"]}, open(f"{OUT}/states.json", "w"))
    each("hear", [[t] for t in tags]); say("done")

if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        import transformers; v = tuple(int(x) for x in transformers.__version__.split(".")[:2])
        if v < (4, 56): subprocess.run([sys.executable, "-m", "pip", "install", "-q", "-U", "transformers==4.57.3"], check=True)
        main()
    elif a[0] == "read": phase_read(a[2], a[1])
    elif a[0] == "texts": phase_texts(a[2], a[1])
    elif a[0] in ("evolve", "near"):
        if a[4] == "placebo": q = json.load(open(f"{WORK}/p-{a[2]}-{a[3]}-checked.json")); PLACEBO = q["kept"] / max(1, q["tried"])
        p = (phase_near if a[0] == "near" else phase_evolve)(a[2], int(a[3]), a[1], float(a[5]), mode=a[4]); json.dump(p, open(f"{WORK}/p-{a[2]}-{a[3]}-{a[4]}.json", "w")); say(a[2:], "tried", p["tried"], "kept", p["kept"], p["trail"][0], p["trail"][-1])
    elif a[0] == "hear": import torch; phase_hear(a[2], a[1], torch.load(f"{WORK}/langs.pt"))
