# SPDX-License-Identifier: Apache-2.0
"""certify.py for certificates too big to sort in memory. Not trusted.

    python3 symplectic.py CODE > rows.txt
    python3 certify_big.py T rows.txt | LC_ALL=C sort -S 2G -T DIR | python3 certify_big.py finish T rows.txt > cert

The first pass prints every Pauli of weight at most T as `syndrome-in-hex pauli`, unsorted. `sort` orders them
(the hex has a fixed width, so text order is number order). The last pass writes the header, the qubit
lines, the Pauli lines and the count.
"""

import itertools
import sys

import certify


def load(path):
    rows = [r.strip() for r in open(path) if r.strip()]
    xs, zs = certify.columns(rows)
    return rows, xs, zs


def emit(t, path):
    rows, xs, zs = load(path)
    n, m = len(rows[0]), len(rows)
    width = (m + 3) // 4
    part = {}
    for i in range(n):
        x, z = int(xs[i], 2), int(zs[i], 2)
        part[i] = {"X": x, "Z": z, "Y": x ^ z}
    out = sys.stdout
    for w in range(t + 1):
        for places in itertools.combinations(range(n), w):
            for letters in itertools.product("XYZ", repeat=w):
                s = 0
                p = ["I"] * n
                for i, c in zip(places, letters):
                    s ^= part[i][c]
                    p[i] = c
                out.write(f"{s:0{width}x} {''.join(p)}\n")


def finish(t, path):
    rows, xs, zs = load(path)
    n, m = len(rows[0]), len(rows)
    out = sys.stdout
    out.write(f"{n} {m} {t}\n")
    for x, z in zip(xs, zs):
        out.write(f"{x} {z}\n")
    count = 0
    for line in sys.stdin:
        s, p = line.split()
        out.write(f"{p} {format(int(s, 16), f'0{m}b')}\n")
        count += 1
    out.write(f"{count}\n")


if __name__ == "__main__":
    if sys.argv[1] == "finish":
        finish(int(sys.argv[2]), sys.argv[3])
    else:
        emit(int(sys.argv[1]), sys.argv[2])
