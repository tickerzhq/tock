# Draft for the QEC Challenge: not sent

A draft issue for [unitaryfoundation/qldpc-challenge](https://github.com/unitaryfoundation/qldpc-challenge), written as its `CONTRIBUTING.md` and `.agents/skills/integrate-tool/SKILL.md` ask for a new certification method. **It has not been posted.** Posting it, or anything else, needs the founder's yes.

---

**Title:** A distance certifier whose machine code is proved in Lean: an independent lower bound for 3,163 board codes at d ≤ 7

**Role (Stage 0):** certifier. It returns a lower bound by exhaustion, and with a logical operator of weight d an exact distance, and nothing else.

**What it is.** Two small Linux programs from [tickerzhq/tock](https://github.com/tickerzhq/tock), `lean/proven` (Apache 2.0). The distance checker (41,475 bytes, sha256 `3c21b10a47cdcdfe76531427b17ad142fd5d37b80e7d5ee209f63e97db152b83`) reads a certificate listing every Pauli of weight at most t with its syndrome, in strictly increasing order, and prints 1 or 0. The witness checker (26,517 bytes, sha256 `557041da04d82ac9f47b1e07163150a4d9d472803b3ddd3d92639394aac77fef`) reads a logical operator P and a partner Q. Lean's kernel checks theorems about those exact bytes, against a model of x86-64 and Linux: a 1 from the first means the pure distance is at least 2t + 1, a 1 from both on the same rows means the distance is exactly 2t + 1. No solver, compiler or SAT result is trusted; the trusted parts are the model, the kernel and about 40 lines of Lean that say how the certificate's text becomes rows (`docs/proven.md`, What you still trust).

**The gap it fills.** The board's lower bounds come from SAT solvers whose UNSAT answers are trusted (`verification.level` `solver`). This one comes from a program that is itself proved. It is a second, independent route, not a faster one.

**Hard limits.** Qubit codes, CSS or not, of at most 256 qubits and 256 rows; t at most 7, and in practice 3, since certificates at t = 3 and n = 256 are 22 GB. Only odd distances 2t + 1 are shown. It shows the pure distance, so a degenerate code cannot pass, even when its distance is right. The witness checker reads at most 62 rows.

**What it found on the board at commit `96c32be`.** `lean/proven/Distance/week.py` (pinned commit and tree of `codes/`), every code with a claimed d of at most 7: the counts are in `lean/proven/Distance/week.json`, summary `python3 lean/proven/Distance/week.py --summary`. 3,163 board codes pass at t = (d - 1) / 2, and for all 1,128 of them with an odd d and at most 62 rows, the witness checker accepts the board's own witness, so the distance is exactly the listed one. 354 are degenerate: the checker cannot pass them, and a separate, unproved search finds no logical operator lighter than 2t + 1. **No listed distance was refuted, within what was searched:** for the board codes checked with an odd d, no logical operator lighter than d was found; for those with an even d, none lighter than d - 1, so one of weight d - 1 is not ruled out. Codes past 256 qubits or rows, and those with d of 1 or 2, were not searched.

**Command on one code.** In a checkout of tock, after `sh lean/proven/build.sh` and the two `lake build` lines in `docs/proven.md`:

```sh
cd lean/proven
cc -O2 -o Distance/out/fast Distance/fast.c    # the certificate writer for t = 3, not trusted
python3 Distance/week.py            # fetches the board at the pinned commit, recounts, writes Distance/week.json
python3 Distance/week.py --exact    # adds the witness checker's verdict for each pass with an odd d
```

A per-code command that takes `codes/<slug>.json` is not written yet; it would be the first thing to add before Stage 1.

**Not measured.** Run on 4 cores and 15 GB, one machine, the checker at about 8.5 MB a second. No comparison of cost against `verify/sat_certify.py`. Nothing about circuit distance.
