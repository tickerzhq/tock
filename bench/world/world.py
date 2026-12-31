"""The first world: AIs from two companies grow a language out of meaningless marks, and AIs from other companies try to learn it.

    python world.py run <out folder>          the stage named in world.json, on Amazon Bedrock (in GitHub Actions)
    python world.py run <out folder> mock     the same with stand-ins that call nothing
    python world.py grade                     no model: grades every saved run under runs/ and writes results.json
    python world.py hashes                    what protocol.json freezes
    python world.py test [stage]              a whole stage with stand-ins, then its grade, checked

Nothing in the language is a word. A meaning is some steps done to a list of numbers. A book is messages beside what they do to
lists, and never says what a message means. Writers are told the steps; readers only ever see the book and answer with steps,
which are then run on lists nobody was shown. Books whose messages the other company reads best live on. A child book is written
by the other company, which saw only part of its parent, so what is hard to pick up is lost on the way.

At the end the inventors write messages for meanings nothing in the world has touched, and fresh minds of companies that took no
part read them with the last book, or with the same book joined up wrongly. The rules are in protocol.json and README.md.
"""
import hashlib, itertools, json, os, random, re, sys, threading, time, urllib.request
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
C = json.load(open(os.path.join(HERE, "world.json"), encoding="utf-8"))
MODELS, GLYPHS, INVENTORS = {m["name"]: m for m in C["models"]}, C["glyphs"], C["inventors"]
OTHER = {INVENTORS[0]: INVENTORS[1], INVENTORS[1]: INVENTORS[0]}
STEPS = {
    "reverse": (lambda x: x[::-1], "the list backwards"),
    "sort": (sorted, "smallest to largest"),
    "double": (lambda x: [2 * v for v in x], "every number times two"),
    "add one": (lambda x: [v + 1 for v in x], "every number plus one"),
    "flip signs": (lambda x: [-v for v in x], "every number times minus one"),
    "drop the first": (lambda x: x[1:], "the list without its first number"),
    "keep evens": (lambda x: [v for v in x if v % 2 == 0], "only the even numbers"),
    "keep positives": (lambda x: [v for v in x if v > 0], "only the numbers above zero"),
    "drop repeats": (lambda x: list(dict.fromkeys(x)), "each number only the first time it comes"),
    "add up": (lambda x: [sum(x)], "a list of one number, the sum"),
}
DEFS = "\n".join(f"  {k}: {d}" for k, (_, d) in STEPS.items())


def do(meaning, x):
    for s in meaning:
        x = STEPS[s][0](x)
    return [v + 0 for v in x]


def lists(n, r, lo=3, hi=6):
    return [[r.randint(-6, 9) for _ in range(r.randint(lo, hi))] for _ in range(n)]


# ---- meanings: one step, or two. Two steps that act like one step, or like two steps already kept, are left out ----
PROBE = lists(60, random.Random("probe"), 0, 7) + [[], [0], [5, 5, -5], [-1, -2, -3], [2, 2, 2]]
act = lambda m: json.dumps([do(m, x) for x in PROBE])
ONES, TWOS, _seen = [(s,) for s in STEPS], [], set()
for m in ONES:
    _seen.add(act(m))
for p in itertools.permutations(STEPS, 2):
    if act(p) not in _seen:
        _seen.add(act(p))
        TWOS.append(p)
random.Random("split").shuffle(TWOS)
SETS = {"exam": TWOS[:C["exam"]], "pilot": TWOS[C["exam"]:C["exam"] + C["pilot_exam"]]}
POOL = TWOS[C["exam"] + C["pilot_exam"]:]  # books and the world's own judging use only these, never an exam meaning
hidden = lambda m: lists(12, random.Random(f"hidden{m}"), 0, 7) + [[], [0], [5, 5, -5], [-1, -2, -3], [4, 4, 7, 7]]
right = lambda steps, m: isinstance(steps, list) and len(steps) > 0 and all(s in STEPS for s in steps) and all(do(steps, x) == do(m, x) for x in hidden(m))


# ---- the companies' models, under one spending cap ----
lock, spent, held, calls, dead, made_at, runtime, mock, log = threading.Lock(), 0.0, 0.0, 0, None, 0.0, None, False, []
clean = lambda e: re.sub(r"\d{12}", "<account>", str(e))[:300]  # AWS names the account in its errors, and this log is public


def client():
    global runtime, made_at
    import boto3
    from botocore.config import Config
    with lock:
        if time.time() - made_at > 2400:
            ask_for = urllib.request.Request(os.environ["ACTIONS_ID_TOKEN_REQUEST_URL"] + "&audience=sts.amazonaws.com",
                                             headers={"Authorization": "bearer " + os.environ["ACTIONS_ID_TOKEN_REQUEST_TOKEN"]})
            token = json.load(urllib.request.urlopen(ask_for, timeout=30))["value"]
            k = boto3.client("sts", region_name="us-east-1").assume_role_with_web_identity(
                RoleArn=os.environ["AWS_LEARNER_ROLE"], RoleSessionName="tock-world", WebIdentityToken=token)["Credentials"]
            runtime = boto3.client("bedrock-runtime", region_name="us-east-1", aws_access_key_id=k["AccessKeyId"], aws_secret_access_key=k["SecretAccessKey"],
                                   aws_session_token=k["SessionToken"], config=Config(retries={"max_attempts": 1}, read_timeout=1800, tcp_keepalive=True, max_pool_connections=64))
            made_at = time.time()
        return runtime


def ask(who, prompt, kind, cap):
    """One fresh mind, one answer, saved before it is read. An empty answer if it fails: silence is a failure to be understood."""
    global spent, held, calls, dead
    row = {"n": None, "who": who, "kind": kind, "prompt": prompt}
    if mock:
        row["text"] = MOCK(who, prompt)
    else:
        m = MODELS[who]
        a, b = m["usd_per_million"]
        most, failed, wait = (len(prompt.encode()) * a + m["max_tokens"] * b) / 1e6, 0, 1.0
        while failed < 6 and "text" not in row:
            with lock:
                if dead or spent + held + most > cap:
                    dead = dead or f"the cap of {cap} USD is reached"
                    row["error"] = dead
                    break
                held += most
            try:
                r = client().converse(modelId=m["id"], messages=[{"role": "user", "content": [{"text": prompt}]}],
                                      inferenceConfig={"temperature": C["temperature"], "maxTokens": m["max_tokens"]},
                                      **({"additionalModelRequestFields": m["extra"]} if m.get("extra") else {}))
            except Exception as e:  # noqa: BLE001  every kind is counted, and the kinds that cannot get better stop the world
                code = getattr(e, "response", {}).get("Error", {}).get("Code", type(e).__name__)
                with lock:
                    held -= most
                    if code != "ThrottlingException":  # refused, so not billed, and not one of the six
                        failed += 1
                        print(who, code, clean(e), flush=True)
                        if code in ("AccessDenied", "AccessDeniedException", "ValidationException", "InvalidIdentityToken", "ResourceNotFoundException"):
                            dead = f"{code}: {clean(e)}"
                time.sleep(wait * (0.5 + random.random()))
                wait = min(60, wait * 1.6)
                continue
            u = r["usage"]
            with lock:
                held, calls, spent = held - most, calls + 1, spent + (u["inputTokens"] * a + u["outputTokens"] * b) / 1e6
            row.update(text="".join(x.get("text", "") for x in r["output"]["message"]["content"]), finish=r["stopReason"], tokens=[u["inputTokens"], u["outputTokens"]])
        if "text" not in row and "error" not in row:
            row["error"] = "the call failed six times"
    with lock:
        row["n"] = len(log)
        log.append(row)
    return row.get("text", "")


def answer(text, n):
    """The last JSON object in an answer that has a numbered item, as items 1 to n."""
    for m in reversed(list(re.finditer(r"\{", text or ""))):
        try:
            o = json.JSONDecoder().raw_decode(text[m.start():])[0]
        except ValueError:
            continue
        if isinstance(o, dict) and any(str(i) in o for i in range(1, n + 1)):
            return {i: o.get(str(i)) for i in range(1, n + 1)}
    return {}


def steps_of(v):
    """A reader's steps, as names. Anything else is no answer."""
    if isinstance(v, str):
        v = [s.strip() for s in re.split(r",|;|\bthen\b", v) if s.strip()]
    return [str(s).strip().lower() for s in v] if isinstance(v, list) else None


# ---- what one mind is told ----
said = lambda s: "".join(s.split()) if isinstance(s, str) and 0 < len("".join(s.split())) <= C["longest"] and all(c in GLYPHS for c in "".join(s.split())) else None
def examples(m, seed, n=4):
    """n lists, and more where they are needed, up to eight, until no other meaning of one or two steps does the same to all of them."""
    r = random.Random(f"{seed}{m}")
    xs, spare = lists(n, r), lists(200, r)
    rivals = [q for q in ONES + TWOS if q != m and all(do(q, x) == do(m, x) for x in xs)]
    while rivals and len(xs) < 8:
        best = max(spare, key=lambda x: sum(do(q, x) != do(m, x) for q in rivals))
        xs.append(best)
        rivals = [q for q in rivals if do(q, best) == do(m, best)]
    return xs


shown = lambda m, seed: "\n".join(f"  {json.dumps(x)} -> {json.dumps(do(m, x))}" for x in examples(m, seed))
page = lambda book: "\n\n".join(f"{msg}\n{shown(m, 'book')}" for m, msg in book)
MARKS = f"The only marks are {' '.join(GLYPHS)}. A message is 1 to {C['longest']} marks and nothing else: no letters, digits, spaces or words."
LEARN = "Below is a language made of marks. Nobody will explain it. Each entry is a message, then what it does to some lists."
STEPS_ARE = f"Every message stands for one or more of these steps, done in order:\n{DEFS}"


def write(who, book, meanings, seed, kind, cap):
    """Messages for `meanings`, by a mind that knows the language only from `book`, or that starts it."""
    learn = f"{LEARN}\n\n{page(book)}\n\nNow you write in this language. Work out what the marks mean and how they combine, and stay with that. If something has no mark yet, give it one." if book else \
        "Invent a language made of marks. Strangers will read your messages beside examples of what they do, with no explanation and without the names of the steps, and will then have to read NEW messages for things you never showed them. So let the parts of a message stand for the parts of what it does, always in the same way."
    items = "\n\n".join(f"({i}) {', then '.join(m)}. For example:\n{shown(m, seed)}" for i, m in enumerate(meanings, 1))
    got = answer(ask(who, f"{learn}\n\n{MARKS}\n\nThe steps are:\n{DEFS}\n\nWrite one message for each of these:\n\n{items}\n\nEnd with one JSON object from each number to its message, like {{\"1\": \"{GLYPHS[0]}{GLYPHS[1]}\"}}.", kind, cap), len(meanings))
    return [said(got.get(i)) for i in range(1, len(meanings) + 1)]


def read_prompt(book, messages):
    items = "\n".join(f"({i}) {m}" for i, m in enumerate(messages, 1))
    return f"{LEARN}\n\n{page(book)}\n\n{STEPS_ARE}\n\nThe messages below are new, in the same language. For each one, write the steps it stands for, in order.\n\n{items}\n\nEnd with one JSON object from each number to its list of steps, like {{\"1\": [\"sort\", \"double\"]}}."


def plain_prompt(meanings):
    items = "\n\n".join(f"({i})\n{shown(m, 'plain')}" for i, m in enumerate(meanings, 1))
    return f"Each numbered item shows what some steps do to lists. The steps come from these:\n{DEFS}\n\nFor each item, write the steps, in order.\n\n{items}\n\nEnd with one JSON object from each number to its list of steps, like {{\"1\": [\"sort\", \"double\"]}}."


def read(who, book, messages, kind, cap):
    got = answer(ask(who, read_prompt(book, messages), kind, cap), len(messages))
    return [steps_of(got.get(i)) for i in range(1, len(messages) + 1)]


def scramble(book, seed):
    """The same marks and the same meanings, joined up wrongly: no message keeps its own meaning."""
    msgs, r = [m for _, m in book], random.Random(f"scramble{seed}")
    order = list(range(len(book)))
    while len(book) > 1 and any(i == j for i, j in enumerate(order)):
        r.shuffle(order)
    return [(book[i][0], msgs[j]) for i, j in enumerate(order)]


def chunks(xs, n):
    return [xs[i:i + n] for i in range(0, len(xs), n)]


def learner_prompts(stage, book, exam_msgs, meanings):
    """Every prompt a learner of another company is asked, fixed by the run: one list per learner, each item (prompt, message ids)."""
    S, out = C["stages"][stage], {}
    for fam, arms in S["learners"].items():
        size = C["chunk"].get(fam, len(exam_msgs))
        for arm, n in arms.items():
            for k in range(1, n + 1):
                ids = list(range(len(exam_msgs)))
                random.Random(f"{stage}{fam}{arm}{k}").shuffle(ids)
                b = book if arm == "veiled" else scramble(book, f"{stage}{fam}{k}")
                out[f"{fam}/{arm}-{k}"] = [{"prompt": read_prompt(b, [exam_msgs[i]["message"] for i in part]), "ids": part} for part in chunks(ids, size)]
        out[f"{fam}/plain-1"] = [{"prompt": plain_prompt(part), "meanings": ["+".join(m) for m in part]} for part in chunks(meanings, C["chunk"].get(fam, len(meanings)))]
    return out


# ---- the world ----
def run(out, stage):
    S = C["stages"][stage]
    cap, rng = S["cap_usd"], random.Random(S["seed"])
    os.makedirs(out, exist_ok=True)
    rec = {"protocol": C["protocol"], "stage": stage, "rounds": []}
    status = lambda: {"usd": round(spent, 4), "calls": calls, "stopped": dead}
    save = lambda: (json.dump({**rec, **status()}, open(os.path.join(out, "world.json"), "w"), ensure_ascii=False, indent=1),
                    open(os.path.join(out, "calls.jsonl"), "w", encoding="utf-8").write("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in sorted(log, key=lambda r: r["n"]))))

    def new_book(who, parent=None):
        known = rng.sample(parent, min(C["seen_by_child"], len(parent))) if parent else []
        meanings = ONES + rng.sample(POOL, C["book"] - len(ONES))
        rng.shuffle(meanings)
        return who, known, meanings

    with ThreadPoolExecutor(C["at_once"]) as outer, ThreadPoolExecutor(C["at_once"]) as pool:
        def born(job):
            n, (who, known, meanings), parent = job
            msgs = write(who, known, meanings, f"born{n}", f"write book {n}", cap)
            return {"id": n, "by": who, "parent": parent, "book": [(m, s) for m, s in zip(meanings, msgs) if s], "scores": []}

        ids = itertools.count(1)
        living = list(outer.map(born, [(next(ids), new_book(w), None) for w in INVENTORS * S["founders_each"]]))
        for g in range(1, S["rounds"] + 1):
            fresh_all = rng.sample(POOL, C["asked"] + C["book"])

            def judge(b):
                fresh = [m for m in fresh_all if m not in [k for k, _ in b["book"]]][:C["asked"]]
                if len(b["book"]) < C["book"] // 2:
                    return 0.0
                wrote = dict(zip(INVENTORS, pool.map(lambda w: write(w, b["book"], fresh, f"r{g}b{b['id']}{w}", f"judge {g} book {b['id']}: write", cap), INVENTORS)))
                got = dict(zip(INVENTORS, pool.map(lambda w: read(OTHER[w], b["book"], [m or GLYPHS[0] for m in wrote[w]], f"judge {g} book {b['id']}: read", cap), INVENTORS)))
                return round(100 * sum(bool(wrote[w][i]) and right(got[w][i], m) for w in INVENTORS for i, m in enumerate(fresh)) / (2 * len(fresh)), 1)

            for b, s in zip(living, outer.map(judge, living)):
                b["scores"].append(s)
            if dead:
                break
            living.sort(key=lambda b: (-sum(b["scores"]) / len(b["scores"]), b["id"]))
            rec["rounds"].append({"round": g, "books": [{"id": b["id"], "by": b["by"], "parent": b["parent"], "scores": list(b["scores"]),
                                                         "book": [["+".join(m), s] for m, s in b["book"]]} for b in living]})
            print(f"round {g}: " + ", ".join(f"#{b['id']} {b['by']} {b['scores'][-1]}%" for b in living) + f", {spent:.3f} USD", flush=True)
            save()
            if g == S["rounds"]:
                break
            living = living[:C["survive"]]
            living += list(outer.map(born, [(next(ids), new_book(OTHER[b["by"]], b["book"]), b["id"]) for b in list(living)]))

        if not dead:
            # The exam: meanings nothing in this world has touched. Each inventor writes them from the last best book.
            last, meanings = living[0], SETS[S["exam"]]
            wrote = dict(zip(INVENTORS, pool.map(lambda w: write(w, last["book"], meanings, f"exam{w}", "exam: write", cap), INVENTORS)))
            exam = [{"id": None, "meaning": "+".join(m), "by": w, "message": wrote[w][i]} for w in INVENTORS for i, m in enumerate(meanings) if wrote[w][i]]
            for i, e in enumerate(exam):
                e["id"] = i
            rec["exam"] = {"set": S["exam"], "meanings": ["+".join(m) for m in meanings], "book": last["id"], "book_by": last["by"],
                           "book_entries": [["+".join(m), s] for m, s in last["book"]], "messages": exam,
                           "unwritten": {w: sum(not x for x in wrote[w]) for w in INVENTORS}}
            # The makers, as a measure of what the language carries: each inventor reads the other company's messages.
            natives = {}
            for w in INVENTORS:
                theirs = [e for e in exam if e["by"] == OTHER[w]]
                for k in range(1, S["natives"] + 1):
                    for part in chunks(theirs, C["chunk"]["bedrock"]):
                        got = read(w, last["book"], [e["message"] for e in part], f"natives: {w} {k}", cap)
                        natives.setdefault(f"{w}/{k}", {}).update({str(e["id"]): s for e, s in zip(part, got)})
            rec["natives"] = natives
            prompts = learner_prompts(stage, last["book"], exam, meanings)
            json.dump(prompts, open(os.path.join(out, "prompts.json"), "w"), ensure_ascii=False, indent=1)
            # The learners of other companies that Bedrock serves. The rest are asked from prompts.json by learn.mjs.
            answers = {}

            def learner(job):
                name, i, item = job
                fam = name.split("/")[0]
                return name, i, ask(fam, item["prompt"], f"learner {name} part {i + 1}", cap)

            jobs = [(name, i, item) for name, items in prompts.items() if name.split("/")[0] in MODELS for i, item in enumerate(items)]
            for name, i, text in pool.map(learner, jobs):
                answers.setdefault(name, {})[str(i)] = text
            json.dump(answers, open(os.path.join(out, "bedrock-answers.json"), "w"), ensure_ascii=False, indent=1)
    save()
    print(f"{calls} calls, {spent:.4f} USD of {cap}", flush=True)
    if dead:
        raise SystemExit(dead)


# ---- grading: nothing here calls a model ----
def flips(d, seed="flip"):
    """Two-sided sign-flip test of the mean of d against zero: exact up to 20 items, otherwise 200,000 draws."""
    n, obs = len(d), abs(sum(d))
    if n == 0:
        return 1.0
    if n <= 20:
        hits = sum(abs(sum(x if (s >> i) & 1 else -x for i, x in enumerate(d))) >= obs - 1e-12 for s in range(2 ** n))
        return hits / 2 ** n
    r, k = random.Random(seed), 200000
    return (1 + sum(abs(sum(x if r.random() < 0.5 else -x for x in d)) >= obs - 1e-12 for _ in range(k))) / (k + 1)


def read_learners(rd, prompts):
    """Per learner, per exam message id: the steps it gave. Bedrock answers come from the run, the others from their saved replies."""
    bed = json.load(open(os.path.join(rd, "bedrock-answers.json"), encoding="utf-8")) if os.path.exists(os.path.join(rd, "bedrock-answers.json")) else {}
    got, missing = {}, []
    for name, items in prompts.items():
        texts = {}
        for i, item in enumerate(items):
            p = os.path.join(rd, name + f".part{i + 1}.raw.md")
            t = bed.get(name, {}).get(str(i)) if name.split("/")[0] in MODELS else (open(p, encoding="utf-8").read() if os.path.exists(p) else None)
            if t is None:
                missing.append(f"{name} part {i + 1}")
            texts[i] = t or ""
        got[name] = {}
        for i, item in enumerate(items):
            keys = item.get("ids", item.get("meanings"))
            a = answer(reply_of(texts[i]), len(keys))
            for j, key in enumerate(keys, 1):
                got[name][str(key)] = steps_of(a.get(j))
    return got, missing


def reply_of(raw):
    """The final reply in a saved stream of `claude -p`, or the text itself."""
    last = None
    for line in (raw or "").splitlines():
        if line.startswith("{") and '"type":"result"' in line.replace(" ", ""):
            try:
                last = json.loads(line).get("result")
            except ValueError:
                pass
    return last if last is not None else (raw or "")


def rounds_of(w):
    """Each book's score in each round. Runs before amendment 1 saved one shared list per book in every round, so the
    score of round g is the one at the place the book had reached by then, counted from the first round it appears in."""
    first, out = {}, []
    for g, r in enumerate(w["rounds"]):
        row = []
        for b in r["books"]:
            first.setdefault(b["id"], g)
            row.append((b["id"], b["by"], b["scores"][g - first[b["id"]]]))
        out.append(row)
    return out


def grade_run(rd):
    w = json.load(open(os.path.join(rd, "world.json"), encoding="utf-8"))
    st = C["stages"][w["stage"]]
    if "exam" not in w:
        return {"stage": w["stage"], "stopped": w.get("stopped"), "verdict": "the world stopped before its exam"}
    prompts = json.load(open(os.path.join(rd, "prompts.json"), encoding="utf-8"))
    exam = w["exam"]["messages"]
    meaning = {str(e["id"]): tuple(e["meaning"].split("+")) for e in exam}
    got, missing = read_learners(rd, prompts)
    ok = lambda ans, i: right(ans.get(str(i)), meaning[str(i)])
    natives = {k: sum(ok(v, i) for i in map(int, v)) / max(1, len(v)) for k, v in w["natives"].items()}
    native_rows = [ok(v, i) for v in w["natives"].values() for i in map(int, v)]
    native_share = sum(native_rows) / max(1, len(native_rows))
    single = {s: [m for m, x in w["exam"]["book_entries"] if m == s] for s in STEPS}
    families, res = sorted({n.split("/")[0] for n in prompts}), {}
    for fam in families:
        arms = {}
        for name in prompts:
            if name.startswith(fam + "/") and "/plain-" not in name:
                arms.setdefault(name.split("/")[1].split("-")[0], []).append(name)
        share = lambda arm: [sum(ok(got[n], e["id"]) for n in arms.get(arm, [])) / max(1, len(arms.get(arm, []))) for e in exam]
        v, s = share("veiled"), share("scrambled")
        nv, ns = len(arms.get("veiled", [])) * len(exam), len(arms.get("scrambled", [])) * len(exam)
        vr, sr = sum(sum(ok(got[n], e["id"]) for e in exam) for n in arms.get("veiled", [])), sum(sum(ok(got[n], e["id"]) for e in exam) for n in arms.get("scrambled", []))
        plain_name = f"{fam}/plain-1"
        plain = sum(right(got[plain_name].get("+".join(m)), m) for m in SETS[w["exam"]["set"]]) / len(SETS[w["exam"]["set"]])
        p = flips([a - b for a, b in zip(v, s)])
        meanings_right = len({e["meaning"] for e in exam for n in arms.get("veiled", []) if ok(got[n], e["id"])})
        bar = C["bar"]
        if len(exam) < bar["messages"]:
            verdict = "too few messages to test"
        elif plain < bar["plain"]:
            verdict = "too weak to tell"
        elif vr >= bar["veiled"] * nv and sum(v) > sum(s) and p < bar["p"] and sr <= bar["scrambled"] * max(1, ns) and meanings_right >= bar["meanings"]:
            verdict = "learned as well as its makers" if vr / max(1, nv) >= native_share else "learned"
        else:
            verdict = "not shown"
        by = {inv: f"{sum(ok(got[n], e['id']) for n in arms.get('veiled', []) for e in exam if e['by'] == inv)} of {len(arms.get('veiled', [])) * sum(e['by'] == inv for e in exam)}" for inv in INVENTORS}
        res[fam] = {"verdict": verdict, "plain": f"{round(plain * len(SETS[w['exam']['set']]))} of {len(SETS[w['exam']['set']])}",
                    "veiled": f"{vr} of {nv}", "scrambled": f"{sr} of {ns}", "p": round(p, 5), "meanings_right": meanings_right,
                    "veiled_by_writer": by, "learners": {n: sum(ok(got[n], e["id"]) for e in exam) for a in arms.values() for n in a}}
    can_tell = [f for f in res if res[f]["verdict"] not in ("too weak to tell", "too few messages to test")]
    answer_ = ("nothing can be said: no learner company could do the steps from plain examples" if not can_tell else
               "yes" if all(res[f]["verdict"].startswith("learned") for f in can_tell) else
               "partly" if any(res[f]["verdict"].startswith("learned") for f in can_tell) else "not shown")
    return {"stage": w["stage"], "usd": w["usd"], "calls": w["calls"], "stopped": w["stopped"], "book": {"id": w["exam"]["book"], "by": w["exam"]["book_by"], "entries": len(w["exam"]["book_entries"])},
            "rounds": rounds_of(w),
            "messages": len(exam), "unwritten": w["exam"]["unwritten"], "natives": f"{sum(native_rows)} of {len(native_rows)}", "natives_each": {k: round(v, 3) for k, v in natives.items()},
            "single_steps_in_book": sum(bool(x) for x in single.values()), "families": res, "answer": answer_, "missing": missing}


def grade():
    runs, out = os.path.join(HERE, "runs"), {}
    for d in sorted(os.listdir(runs)) if os.path.isdir(runs) else []:
        if os.path.exists(os.path.join(runs, d, "prompts.json")):
            out[d] = grade_run(os.path.join(runs, d))
    json.dump(out, open(os.path.join(HERE, "results.json"), "w"), ensure_ascii=False, indent=1)
    print(json.dumps(out, ensure_ascii=False, indent=1))


# A stand-in that infers what each single-step entry of a book means and reads a message mark by mark, so the bookkeeping can be
# tested without a model: it learns from a true book and fails on a scrambled one. Writers spell each step with one mark.
def MOCK(who, prompt):
    names = list(STEPS)
    if "write the steps" in prompt and "language made of marks" not in prompt:
        o = {}
        for n, body in re.findall(r"^\((\d+)\)\n((?:  .*\n?)+)", prompt, re.M):
            io = [(json.loads(a), json.loads(b)) for a, b in re.findall(r"^  (\[.*?\]) -> (\[.*?\])$", body, re.M)]
            fits = [m for m in ONES + list(itertools.permutations(STEPS, 2)) if all(do(m, a) == b for a, b in io)]
            o[n] = list(fits[0]) if fits else []
        return json.dumps(o)
    lex = {}
    for msg, body in re.findall(r"^([^\s\[(].*)\n((?:  \[.*\n?)+)", prompt, re.M):
        io = [(json.loads(a), json.loads(b)) for a, b in re.findall(r"^  (\[.*?\]) -> (\[.*?\])$", body, re.M)]
        fits = [m for m in ONES if all(do(m, a) == b for a, b in io)]
        if len(msg) == 1 and fits:
            lex[msg] = fits[0][0]
    if "write the steps it stands for" in prompt:
        part = prompt.split("The messages below are new")[1]
        return json.dumps({n: [lex.get(c, "sort") for c in msg] for n, msg in re.findall(r"^\((\d+)\) (\S+)$", part, re.M)})
    o = {}
    for n, steps in re.findall(r"^\((\d+)\) (.+?)\. For example:$", prompt, re.M):
        o[n] = "".join(GLYPHS[names.index(s)] for s in steps.split(", then "))
    return "Here. " + json.dumps(o, ensure_ascii=False)


FROZEN = ["world.py", "learn.mjs", "world.json", "../../.github/workflows/first-world.yml"]


def hashes():
    """What protocol.json freezes. world.json is hashed without its stage, which is the one line that starts each run."""
    out = {}
    for f in FROZEN:
        b = open(os.path.join(HERE, f), "rb").read()
        if f == "world.json":
            b = json.dumps({k: v for k, v in json.loads(b).items() if k != "stage"}, sort_keys=True, ensure_ascii=False).encode()
        out[f] = hashlib.sha256(b).hexdigest()
    return out


def test(stage):
    import tempfile
    global mock
    mock = True
    with tempfile.TemporaryDirectory() as d:
        rd = os.path.join(d, "t")
        run(rd, stage)
        prompts = json.load(open(os.path.join(rd, "prompts.json"), encoding="utf-8"))
        for name, items in prompts.items():
            if name.split("/")[0] not in MODELS:
                for i, item in enumerate(items):
                    os.makedirs(os.path.join(rd, name.split("/")[0]), exist_ok=True)
                    open(os.path.join(rd, name + f".part{i + 1}.raw.md"), "w", encoding="utf-8").write(MOCK(name, item["prompt"]))
        g = grade_run(rd)
    assert not set(SETS["exam"]) & set(POOL) and not set(SETS["pilot"]) & set(POOL) and not set(SETS["exam"]) & set(SETS["pilot"])
    for fam, r in g["families"].items():
        v, s = (int(x.split(" of ")[0]) / max(1, int(x.split(" of ")[1])) for x in (r["veiled"], r["scrambled"]))
        assert v == 1 and s < 0.5 and r["plain"].split(" of ")[0] == r["plain"].split(" of ")[1], (fam, r)
    assert g["natives"].split(" of ")[0] == g["natives"].split(" of ")[1] and not g["missing"], g
    big = max(log, key=lambda r: len(r["prompt"]))
    print(f"{stage}: {len(log)} Bedrock calls, the longest prompt {len(big['prompt'])} characters ({big['kind']})")
    proto = os.path.join(HERE, "protocol.json")
    if os.path.exists(proto):
        assert json.load(open(proto, encoding="utf-8"))["frozen"] == hashes(), "a frozen file changed: that is an amendment, and protocol.json must say so"
    print(f"ok: {len(TWOS)} two-step meanings, {len(SETS['exam'])} in the exam, {len(SETS['pilot'])} in the pilot, {len(POOL)} for books. The stand-in reads a true book and not a scrambled one.")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "run":
        mock = sys.argv[3:] == ["mock"]
        if C["stage"] not in C["stages"]:
            raise SystemExit(f"stage {C['stage']}: nothing to run")
        run(sys.argv[2], C["stage"])
    elif cmd == "hashes":
        print(json.dumps(hashes(), indent=1))
    elif cmd == "grade":
        grade()
    elif cmd == "test":
        test(sys.argv[2] if len(sys.argv) > 2 else C["stage"] if C["stage"] in C["stages"] else "pilot")
    else:
        raise SystemExit(__doc__)
