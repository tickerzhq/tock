# SPDX-License-Identifier: Apache-2.0
"""Write a certificate for the distance checker from check rows. Not trusted: the checker reads what this
writes and proves what it accepts.

    python3 certify.py T ROW ROW ...        rows as Pauli strings, e.g. XZZXI
    python3 certify.py T < rows.txt         one row a line

The format is in docs/proven.md: the header `n m t`, a line per qubit with the syndromes of X and of Z
on it, every Pauli of weight at most t with its syndrome in increasing order, then their count.
"""

import itertools
import sys


def columns(rows):
    n = len(rows[0])
    # Bit r of the syndrome of X on qubit i: does row r hold Z or Y there? Of Z: X or Y.
    xs = ["".join("1" if r[i] in "ZY" else "0" for r in rows) for i in range(n)]
    zs = ["".join("1" if r[i] in "XY" else "0" for r in rows) for i in range(n)]
    return xs, zs


def paulis(n, t):
    for w in range(t + 1):
        for places in itertools.combinations(range(n), w):
            for letters in itertools.product("XYZ", repeat=w):
                p = ["I"] * n
                for i, c in zip(places, letters):
                    p[i] = c
                yield "".join(p)


def syndrome(p, xs, zs):
    s = 0
    for i, c in enumerate(p):
        if c in "XY":
            s ^= int(xs[i], 2)
        if c in "ZY":
            s ^= int(zs[i], 2)
    return s


def certificate(rows, t):
    rows = [r.strip().upper() for r in rows if r.strip()]
    n, m = len(rows[0]), len(rows)
    assert all(len(r) == n and set(r) <= set("IXYZ") for r in rows), "rows are Pauli strings of one length"
    xs, zs = columns(rows)
    entries = sorted((syndrome(p, xs, zs), p) for p in paulis(n, t))
    out = [f"{n} {m} {t}\n"]
    out += [f"{x} {z}\n" for x, z in zip(xs, zs)]
    out += [f"{p} {format(s, f'0{m}b')}\n" for s, p in entries]
    out.append(f"{len(entries)}\n")
    return "".join(out)


if __name__ == "__main__":
    t = int(sys.argv[1])
    rows = sys.argv[2:] or sys.stdin.read().split()
    sys.stdout.write(certificate(rows, t))
