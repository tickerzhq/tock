# SPDX-License-Identifier: Apache-2.0
"""Compare the proved checker with a brute-force one on small random codes, and on broken certificates.

    python3 lean/proven/Distance/differential.py     writes lean/proven/Distance/differential.json

Needs the checker: `lake build distance && .lake/build/bin/distance Distance/out/checker Distance/out/Checker.lean`
in lean/proven. The brute force shares nothing with the checker or with certify.py: it takes the rows as
Pauli strings, forms every Pauli of weight at most t, takes its symplectic product with each row, and asks
whether all those syndromes differ. Random rows need not commute, and the meaning does not ask them to.
"""

import array
import itertools
import json
import pathlib
import random
import subprocess

here = pathlib.Path(__file__).resolve().parent
checker = here / "out" / "checker"
import certify  # noqa: E402  (beside this file)


def anticommute(a, b):
    """Whether two single-qubit Paulis anticommute."""
    return a != "I" and b != "I" and a != b


def brute(rows, t):
    n = len(rows[0])
    seen = set()
    count = 0
    for w in range(t + 1):
        for places in itertools.combinations(range(n), w):
            for letters in itertools.product("XYZ", repeat=w):
                p = ["I"] * n
                for i, c in zip(places, letters):
                    p[i] = c
                syn = tuple(sum(anticommute(p[i], r[i]) for i in range(n)) % 2 for r in rows)
                seen.add(syn)
                count += 1
    return len(seen) == count


def brute_masks(rows, t):
    """The same brute force with each Pauli as two bit masks, for rows too long to do letter by letter. Each
    syndrome is one number, and with at most 64 rows they go in an array that is sorted, so that tens of
    millions of Paulis fit in memory."""
    n = len(rows[0])
    rx = [sum(1 << i for i, c in enumerate(r) if c in "XY") for r in rows]
    rz = [sum(1 << i for i, c in enumerate(r) if c in "ZY") for r in rows]
    seen = array.array("Q") if len(rows) <= 64 else []
    for w in range(t + 1):
        for places in itertools.combinations(range(n), w):
            for letters in itertools.product("XYZ", repeat=w):
                px = sum(1 << i for i, c in zip(places, letters) if c in "XY")
                pz = sum(1 << i for i, c in zip(places, letters) if c in "ZY")
                syn = 0
                for x, z in zip(rx, rz):
                    syn = 2 * syn + (((px & z).bit_count() + (pz & x).bit_count()) & 1)
                seen.append(syn)
    ordered = sorted(seen)
    return all(a != b for a, b in zip(ordered, ordered[1:]))


def run(text):
    done = subprocess.run([checker], input=text.encode(), capture_output=True, timeout=600)
    assert done.returncode == 0, done
    return int(done.stdout)


def main():
    rng = random.Random(20261229)
    cases = agree = ones = 0
    for _ in range(600):
        n = rng.randint(1, 7)
        m = rng.randint(1, 8)
        t = rng.randint(0, 2)
        rows = ["".join(rng.choice("IXYZ") for _ in range(n)) for _ in range(m)]
        want = brute(rows, t)
        got = run(certify.certificate(rows, t))
        cases += 1
        agree += (got == 1) == want
        ones += got
        if (got == 1) != want:
            print("DISAGREE", rows, t, got, want)
        assert brute_masks(rows, t) == want, rows
    # Wide codes: more than 64 qubits and more than 64 rows, so a syndrome takes more than one word. A third
    # of them have one qubit's column copied onto another, so two Paulis of weight 1 share a syndrome.
    wide = wide_agree = wide_ones = 0
    shapes = [(rng.randint(65, 160), rng.randint(65, 160)) for _ in range(54)] + [(256, 256), (256, 255), (255, 256),
        (200, 65), (65, 200), (128, 128)]
    for k, (n, m) in enumerate(shapes):
        t = rng.choice([1, 2]) if n <= 90 else 1
        rows = ["".join(rng.choice("IXYZ") for _ in range(n)) for _ in range(m)]
        if k % 3 == 0:
            i, j = rng.sample(range(n), 2)
            rows = [r[:j] + r[i] + r[j + 1:] for r in rows]
        want = brute_masks(rows, t)
        got = run(certify.certificate(rows, t))
        wide += 1
        wide_agree += (got == 1) == want
        wide_ones += got
        if (got == 1) != want:
            print("DISAGREE wide", n, m, t, got, want)
    # Past the limits the checker says 0, whatever the rows.
    limits = {}
    for name, (n, m) in {"257 qubits": (257, 100), "257 rows": (100, 257)}.items():
        rows = ["".join(rng.choice("IXYZ") for _ in range(n)) for _ in range(m)]
        limits[name] = {"brute force": brute_masks(rows, 1), "checker": run(certify.certificate(rows, 1))}
        assert limits[name]["checker"] == 0, name
    # Known codes, from their stabilizers.
    known = {
        "[[5,1,3]] t=1": (["XZZXI", "IXZZX", "XIXZZ", "ZXIXZ"], 1, True),
        "[[5,1,3]] t=2": (["XZZXI", "IXZZX", "XIXZZ", "ZXIXZ"], 2, False),
        "Steane [[7,1,3]] t=1": (["IIIXXXX", "IXXIIXX", "XIXIXIX", "IIIZZZZ", "IZZIIZZ", "ZIZIZIZ"], 1, True),
        "repetition [[3,1,1]] t=1": (["ZZI", "IZZ"], 1, False),
    }
    named = {}
    for name, (rows, t, want) in known.items():
        got = run(certify.certificate(rows, t))
        assert brute(rows, t) == want, name
        named[name] = got
        cases += 1
        agree += (got == 1) == want
    good = certify.certificate(["XZZXI", "IXZZX", "XIXZZ", "ZXIXZ"], 1)
    lines = good.split("\n")

    def edit(i, new):
        out = list(lines)
        out[i] = new
        return "\n".join(out)

    broken = {
        "control": good,
        "one Pauli left out, count lowered to match": "\n".join(lines[:6] + lines[7:-2] + ["15", ""]),
        "two Paulis swapped": "\n".join(lines[:7] + [lines[8], lines[7]] + lines[9:]),
        "a claimed syndrome changed": edit(8, lines[8][:-1] + ("0" if lines[8][-1] == "1" else "1")),
        "one bit of a qubit's syndrome flipped": edit(1, ("1" if lines[1][0] == "0" else "0") + lines[1][1:]),
        "the count off by one": edit(len(lines) - 2, "17"),
        "half distance raised to 2, same Paulis": edit(0, "5 4 2"),
        "a Pauli of weight 2 in place of one of weight 1": edit(7, "XX" + lines[7][2:]),
        "64 qubits claimed": edit(0, "64 4 1"),
        "no newline at the end": good[:-1],
        "a byte after the count": good + "1",
        "a lower-case letter": edit(7, lines[7].lower()),
        "two spaces between words": edit(1, lines[1].replace(" ", "  ")),
    }
    refused = {}
    for name, text in broken.items():
        got = run(text)
        refused[name] = got
        assert (got == 1) == (name == "control"), (name, got)
    assert agree == cases, (agree, cases)
    assert wide_agree == wide, (wide_agree, wide)
    out = {
        "note": "Written by Distance/differential.py. The checker's verdict against a brute force on random rows "
        "(n 1 to 7, m 1 to 8, t 0 to 2), on random wide rows (n and m 65 to 256, t 1, or 2 up to 90 qubits; a "
        "third with two equal columns), on four known codes, on broken certificates of the [[5,1,3]] code, and "
        "past the limits of 256 qubits and 256 rows.",
        "random": {"cases": 600, "agree": agree - len(named), "checker said 1": ones},
        "wide": {"cases": wide, "agree": wide_agree, "checker said 1": wide_ones},
        "known": named,
        "broken": refused,
        "past the limits": limits,
    }
    (here / "differential.json").write_text(json.dumps(out, indent=1) + "\n")
    print(f"{agree} of {cases} agree; {ones} of 600 random cases passed; {wide_agree} of {wide} wide cases agree, "
          f"{wide_ones} passed; broken certificates refused")


if __name__ == "__main__":
    main()
