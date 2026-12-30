# Makes program.json, requests.json, heard.json and results.json out of the folder a run of mind.py wrote.
#   python3 bench/mind/pack.py <run folder> [<where to write>]
import json, os, re, sys
RUN, TO = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else os.path.dirname(os.path.abspath(__file__))
read = lambda f: json.load(open(os.path.join(RUN, f)))
def write(f, s): open(os.path.join(TO, f), "w").write(s + "\n")
rows = lambda v: "[\n" + ",\n".join(json.dumps(x, separators=(",", ":"), ensure_ascii=False) for x in v) + "\n]"
MODELS = {"qwen": "Qwen/Qwen3-4B-Base", "smol": "HuggingFaceTB/SmolLM3-3B-Base", "granite": "ibm-granite/granite-3.3-2b-base"}; G = list(MODELS)
states, programs, fit, texts = read("states.json"), read("programs.json"), read("fit.json"), read("texts.json"); heard, every = {g: read(f"heard-{g}.json") for g in G}, {g: read(f"every-{g}.json") for g in G}

p = programs["qwen-12-checked"]; order = [states["at"].index(i) for i in p["at"]]; names = sorted({l for _, l in states["requests"]}); assert len(names) == 150
write("program.json", '{"reads":%s,\n"lists":%s}' % (json.dumps(p["at"]), rows(p["lists"])))
write("requests.json", rows([{"request": r, "topic": l, "state": [x[i] for i in order]} for x, (r, l) in zip(states["states"], states["requests"])]))
write("heard.json", '{"topics":%s,\n"messages":%s}' % (json.dumps(names), rows([{"heard": q, **{g: names.index(every[g]["top"][i][0]) for g in G}} for i, q in enumerate(every["qwen"]["requests"])])))

each = lambda k, i=0: {g: heard[g][k][i] for g in G}; codes = []
for k in heard["qwen"]:
    m = re.match(r"^(\w+), (\d+) bits, (.+)$", k)
    if not m or ", another request's" in k or ", looked up" in k: continue
    codes.append({"sender": m[1], "bits": int(m[2]), "made": m[3], "right": each(k), "in_top_five": each(k, 1), "right_with_another_requests_message": each(k + ", another request's message"),
        "looked_up_with_the_answers": max(each(k + ", looked up with the answers").values()), "fit": fit[k]})
size = lambda k: round(sum(len(x.encode()) for x in texts[k]) / len(texts[k]), 2)
out = {"run_on": "2026-12-30", "models": MODELS, "stranger": "granite",
    "data": {"what": "CLINC150, 150 topics: 15,000 requests to learn from, 3,000 to choose with, 1,500 to score", "from": "https://github.com/clinc/oos-eval/tree/828f8093932c8fe6ca7936c3d2e52903b1c523de", "sha256": "36923c3705a59e08fe9c3883d8bc2dd966ef93e22cb78ac41171782a698d56e0", "license": "CC BY 3.0"},
    "chance": round(1 / 150, 4),
    "without_a_message": {"reads the request": each("reads the request"), "its own state, whole": each("its own state"), "its usual state": each("the usual state"), "one word from qwen": each("one word from the sender"), "three words from qwen": each("three words from the sender")},
    "bytes_of_text": {"one word": size("one word from the sender"), "three words": size("three words from the sender")}, "codes": codes,
    "by_requests_learned_from": {g: heard[g]["by requests heard"] for g in G}, "listening": {g: {k: v for k, v in heard[g]["picked"].items() if k != "val"} for g in G},
    "search": [{"sender": p["sender"], "bits": p["k"], "kept_only_if_better": p["mode"] == "checked", "tried": p["tried"], "kept": p["kept"], "fit_before": p["trail"][0][2], "fit_after": p["trail"][-1][2], "numbers_read": p["reads"]} for p in programs.values()],
    # copied from the log of the first try, which stopped before it made a message
    "first_try": {"date": "2026-12-29", "stopped_after_seconds": 1754, "rule": "every model must name the topic from its own whole state at least half as often as from the request, on 300 requests to choose with", "half_needed": {"olmo": .2734}, "right": {"qwen": [.54, .70], "smol": [.45, .7067], "granite": [.31, .4433], "olmo": [.2633, .5467]}, "missed": "allenai/OLMo-2-0425-1B"}}
s = json.dumps(out, indent=1); s = re.sub(r'\{\s*("qwen": [\d.]+),\s*("smol": [\d.]+),\s*("granite": [\d.]+)\s*\}', r"{ \1, \2, \3 }", s); write("results.json", re.sub(r"\[\s*([\d.]+),\s*([\d.]+)\s*\]", r"[\1, \2]", s))
