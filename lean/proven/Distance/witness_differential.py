# SPDX-License-Identifier: Apache-2.0
"""Compare the proved witness checker with witness_check.py and a brute force, on small random codes and on broken
witnesses.

    python3 lean/proven/Distance/witness_differential.py     writes lean/proven/Distance/witness_differential.json

Needs the witness checker: `lake build witness && .lake/build/bin/witness Distance/out/witness Distance/out/Witness.lean`
in lean/proven. For every case the checker's verdict must equal what witness_check.py says holds, and a 1 must come
with what a brute force finds: rows that commute, and a logical operator (a Pauli that commutes with every row and is
not a product of rows) of weight at most 2t + 1.
"""

import itertools
import json
import pathlib
import random
import subprocess

here = pathlib.Path(__file__).resolve().parent
binary = here / "out" / "witness"
import certify  # noqa: E402
import witness  # noqa: E402
from witness_check import meaning, product  # noqa: E402


def run(text):
    done = subprocess.run([binary], input=text.encode(), capture_output=True, timeout=60)
    assert done.returncode == 0, done
    return int(done.stdout)


def times(p, q):
    """The product of two Pauli strings, up to a phase."""
    table = {("I", c): c for c in "IXYZ"}
    table.update({(c, "I"): c for c in "XYZ"})
    table.update({(a, a): "I" for a in "XYZ"})
    for a, b, c in [("X", "Y", "Z"), ("Y", "Z", "X"), ("Z", "X", "Y")]:
        table[(a, b)] = table[(b, a)] = c
    return "".join(table[(a, b)] for a, b in zip(p, q))


def group(rows):
    """Every product of rows."""
    n = len(rows[0])
    out = set()
    for pick in itertools.product([0, 1], repeat=len(rows)):
        g = "I" * n
        for r, k in zip(rows, pick):
            if k:
                g = times(g, r)
        out.add(g)
    return out


def logicals(rows):
    """Every logical operator, by brute force over all 4^n Paulis."""
    n = len(rows[0])
    inside = group(rows)
    return ["".join(p) for p in itertools.product("IXYZ", repeat=n)
            if all(product("".join(p), r) == 0 for r in rows) and "".join(p) not in inside]


def commuting_rows(rng, n, m):
    rows = []
    for _ in range(200):
        r = "".join(rng.choice("IXYZ") for _ in range(n))
        if r != "I" * n and all(product(r, s) == 0 for s in rows):
            rows.append(r)
        if len(rows) == m:
            break
    return rows


def main():
    rng = random.Random(20261230)
    cases = ones = 0
    kinds = {}

    def case(kind, rows, t, p, q):
        nonlocal cases, ones
        text = witness.certificate(rows, t, p, q)
        got = run(text)
        want = meaning(text)["holds"]
        assert (got == 1) == want, (kind, rows, t, p, q, got)
        if got == 1:
            assert all(product(a, b) == 0 for a in rows for b in rows)
            assert any(sum(c != "I" for c in x) <= 2 * t + 1 for x in logicals(rows)), (rows, t)
            assert p not in group(rows)
        cases += 1
        ones += got
        k = kinds.setdefault(kind, {"cases": 0, "checker said 1": 0})
        k["cases"] += 1
        k["checker said 1"] += got

    for _ in range(300):
        n = rng.randint(2, 7)
        rows = commuting_rows(rng, n, rng.randint(1, min(n, 6)))
        logs = logicals(rows)
        if not logs:
            continue
        light = min(sum(c != "I" for c in x) for x in logs)
        p = rng.choice([x for x in logs if sum(c != "I" for c in x) == light])
        q = witness.partner(rows, p)
        t = (light - 1 + 1) // 2
        case("lightest logical, 2t + 1 at least its weight", rows, t, p, q)
        if light >= 3:
            case("lightest logical, 2t + 1 below its weight", rows, (light - 3) // 2, p, q)
        other = rng.choice(logs)
        case("a logical and a random partner", rows, rng.randint(0, 3), other,
             "".join(rng.choice("IXYZ") for _ in range(n)))
        g = rng.choice(sorted(group(rows)))
        case("a member of the group", rows, 3, g, "".join(rng.choice("IXYZ") for _ in range(n)))
        case("random P and Q", rows, rng.randint(0, 3), "".join(rng.choice("IXYZ") for _ in range(n)),
             "".join(rng.choice("IXYZ") for _ in range(n)))
        loose = ["".join(rng.choice("IXYZ") for _ in range(n)) for _ in range(len(rows))]
        case("random rows, which may not commute", loose, 3, p, q)

    # Broken witnesses of a published code.
    rows = [line.strip() for line in subprocess.run(["python3", str(here / "symplectic.py"),
            str(here / "codes" / "girard-n062-k033-d07.txt")], capture_output=True, text=True).stdout.split()]
    p, q = witness.find(rows, 7, seed=1)
    good = witness.certificate(rows, 3, p, q)
    lines = good.split("\n")
    n, m = len(rows[0]), len(rows)

    def edit(i, new):
        out = list(lines)
        out[i] = new
        return "\n".join(out)

    def flip(s, j):
        return s[:j] + {"I": "X", "X": "Z", "Z": "Y", "Y": "I"}[s[j]] + s[j + 1:]

    first = next(j for j, c in enumerate(p) if c != "I")
    broken = {
        "control": good,
        "a letter of P changed": edit(n + 1, flip(p, first)),
        "a letter of Q changed": edit(n + 2, flip(q, next(j for j, c in enumerate(q) if c != "I"))),
        "Q the same as P": edit(n + 2, p),
        "the half distance lowered to 2": edit(0, f"{n} {m} 2"),
        "a letter of the first row line changed": edit(n + 3, flip(lines[n + 3], 0)),
        "a letter of the last row line changed": edit(n + 2 + m, flip(lines[n + 2 + m], n - 1)),
        "two row lines swapped": "\n".join(lines[:n + 3] + [lines[n + 4], lines[n + 3]] + lines[n + 5:]),
        "the last row line left out": "\n".join(lines[:-2]) + "\n",
        "a line after the rows": good + "I" * n + "\n",
        "no newline at the end": good[:-1],
        "one bit of a qubit's syndrome flipped": edit(1, ("1" if lines[1][0] == "0" else "0") + lines[1][1:]),
        "a lower-case letter in P": edit(n + 1, p.lower()),
    }
    refused = {}
    for name, text in broken.items():
        got = run(text)
        refused[name] = got
        assert (got == 1) == (name == "control"), (name, got)
        assert got == 0 or meaning(text)["holds"]
    # Past the limits the checker says 0.
    limits = {}
    five = ["XZZXI", "IXZZX", "XIXZZ", "ZXIXZ"]
    p5, q5 = "XXXXX", "ZZZZZ"
    text = witness.certificate(five, 2, p5, q5)
    limits["[[5,1,3]], XXXXX and ZZZZZ at t = 2"] = run(text)
    limits["257 qubits claimed"] = run(text.replace("5 4 2\n", "257 4 2\n", 1))
    limits["63 rows claimed"] = run(text.replace("5 4 2\n", "5 63 2\n", 1))
    limits["half distance 256"] = run(text.replace("5 4 2\n", "5 4 256\n", 1))
    assert limits == {"[[5,1,3]], XXXXX and ZZZZZ at t = 2": 1, "257 qubits claimed": 0, "63 rows claimed": 0, "half distance 256": 0}
    out = {
        "note": "Written by Distance/witness_differential.py. The witness checker's verdict against witness_check.py "
        "and a brute force over all 4^n Paulis, on random codes of 2 to 7 qubits with commuting rows, on broken "
        "witnesses of the [[62,33,7]] code of Girard, and past the limits. Every verdict equals what witness_check.py "
        "says holds, and every 1 comes with commuting rows and a logical operator of weight at most 2t + 1.",
        "cases": cases,
        "checker said 1": ones,
        "kinds": kinds,
        "broken": refused,
        "past the limits": limits,
    }
    (here / "witness_differential.json").write_text(json.dumps(out, indent=1) + "\n")
    print(f"{cases} random cases agree, {ones} passed; broken witnesses refused")


if __name__ == "__main__":
    main()
