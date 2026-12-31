# SPDX-License-Identifier: Apache-2.0
"""Send bench/meaning's prompts to two companies' models on Amazon Bedrock, under one spending cap, and save every reply.

    python3 bench/meaning/bedrock.py <out>      reads families/stage.json and families/prompts-<phase>.json

Run only by .github/workflows/meaning-bedrock.yml: GitHub's token opens a role that can call these models, and no key is kept
anywhere. Nothing is graded here; families.mjs grade does that, with the inventor's own Lean. The client follows
bench/world/world.py: one fresh mind per prompt, no history, an answer saved as it comes, a call that cannot be paid for refused.
"""

import json
import os
import random
import re
import sys
import threading
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
MODELS = {
    "gpt-oss-20b": {"id": "openai.gpt-oss-20b-1:0", "usd_per_million": [0.07, 0.3], "extra": {"reasoning_effort": "medium"}, "max_tokens": 32000},
    "qwen3-coder-30b": {"id": "qwen.qwen3-coder-30b-a3b-v1:0", "usd_per_million": [0.15, 0.6], "max_tokens": 8000},
}
lock, spent, held, calls, dead, made_at, runtime = threading.Lock(), 0.0, 0.0, 0, None, 0.0, None
clean = lambda e: re.sub(r"\d{12}", "<account>", str(e))[:300]  # AWS names the account in its errors, and this log is public


def client():
    global runtime, made_at
    import boto3
    from botocore.config import Config
    with lock:
        if time.time() - made_at > 2400:
            req = urllib.request.Request(os.environ["ACTIONS_ID_TOKEN_REQUEST_URL"] + "&audience=sts.amazonaws.com",
                                         headers={"Authorization": "bearer " + os.environ["ACTIONS_ID_TOKEN_REQUEST_TOKEN"]})
            token = json.load(urllib.request.urlopen(req, timeout=30))["value"]
            k = boto3.client("sts", region_name="us-east-1").assume_role_with_web_identity(
                RoleArn=os.environ["AWS_LEARNER_ROLE"], RoleSessionName="tock-meaning", WebIdentityToken=token)["Credentials"]
            runtime = boto3.client("bedrock-runtime", region_name="us-east-1", aws_access_key_id=k["AccessKeyId"], aws_secret_access_key=k["SecretAccessKey"],
                                   aws_session_token=k["SessionToken"], config=Config(retries={"max_attempts": 1}, read_timeout=1800, tcp_keepalive=True, max_pool_connections=32))
            made_at = time.time()
        return runtime


def ask(who, prompt, cap, temperature):
    global spent, held, calls, dead
    m = MODELS[who]
    a, b = m["usd_per_million"]
    most, failed, wait = (len(prompt.encode()) * a + m["max_tokens"] * b) / 1e6, 0, 1.0
    while failed < 6:
        with lock:
            if dead or spent + held + most > cap:
                dead = dead or f"the cap of {cap} USD is reached"
                return {"error": dead}
            held += most
        try:
            r = client().converse(modelId=m["id"], messages=[{"role": "user", "content": [{"text": prompt}]}],
                                  inferenceConfig={"temperature": temperature, "maxTokens": m["max_tokens"]},
                                  **({"additionalModelRequestFields": m["extra"]} if m.get("extra") else {}))
        except Exception as e:  # noqa: BLE001  every kind is counted, and the kinds that cannot get better stop the run
            code = getattr(e, "response", {}).get("Error", {}).get("Code", type(e).__name__)
            with lock:
                held -= most
                if code != "ThrottlingException":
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
        text = "".join(x.get("text", "") for x in r["output"]["message"]["content"])
        return {"text": text, "finish": r["stopReason"], "tokens": [u["inputTokens"], u["outputTokens"]]}
    return {"error": "failed six times"}


def main(out):
    stage = json.load(open(os.path.join(HERE, "families", "stage.json"), encoding="utf-8"))
    prompts = json.load(open(os.path.join(HERE, "families", f"prompts-{stage['phase']}.json"), encoding="utf-8"))
    assert all(p["family"] in MODELS for p in prompts.values()), "a prompt names a model this run cannot call"
    log = []

    def one(item):
        key, p = item
        got = ask(p["family"], p["prompt"], stage["cap_usd"], stage["temperature"])
        path = os.path.join(out, "replies", key + ".raw.md")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        if "text" in got:
            open(path, "w", encoding="utf-8").write(got["text"])
        log.append({"key": key, **{k: v for k, v in got.items() if k != "text"}})
        print(key, "saved" if "text" in got else got["error"], flush=True)

    with ThreadPoolExecutor(8) as pool:
        list(pool.map(one, sorted(prompts.items())))
    json.dump({"phase": stage["phase"], "calls": calls, "usd": round(spent, 4), "cap_usd": stage["cap_usd"], "stopped": dead,
               "log": sorted(log, key=lambda r: r["key"])}, open(os.path.join(out, "calls.json"), "w"), indent=1)
    print(f"{calls} calls, {spent:.4f} USD of {stage['cap_usd']}, stopped: {dead}", flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
