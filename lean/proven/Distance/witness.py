# SPDX-License-Identifier: Apache-2.0
"""Find a logical operator of weight d for a code, and write the witness for the proved witness checker. Not
trusted: the checker reads what this writes and proves what it accepts.

    python3 witness.py D ROW ROW ...        rows as Pauli strings; prints the witness, or exits 1 if none is found
    python3 witness.py D < rows.txt         one row a line

The format is in Proven/Witness.lean: the header and the qubit lines of the distance certificate (certify.py),
then P, a Pauli of weight d that commutes with every row, then Q, one that commutes with every row and not with
P, then the rows themselves.

The search is a meet in the middle on syndromes: random Paulis of weight (d - 1) / 2 and of weight (d + 1) / 2,
on qubits apart, whose syndromes are equal make a Pauli of weight d with syndrome zero. Q comes from Gaussian
elimination; if there is none, P is in the stabilizer group and the search goes on.
"""

import random
import sys

import numpy as np

import certify


def single(rows):
    """The syndrome of X, Y and Z on each qubit, as numbers: an n by 3 array."""
    xs, zs = certify.columns(rows)
    n = len(xs)
    out = np.zeros((n, 3), dtype=np.uint64)
    for i in range(n):
        x, z = int(xs[i], 2), int(zs[i], 2)
        out[i] = (x, x ^ z, z)
    return out


def sample(rng, n, w, count):
    """`count` random Paulis of weight w: their qubits (distinct, each row) and letters 0, 1, 2 for X, Y, Z."""
    places = rng.integers(0, n, size=(count, w))
    ok = np.ones(count, dtype=bool)
    for a in range(w):
        for b in range(a + 1, w):
            ok &= places[:, a] != places[:, b]
    places = places[ok]
    letters = rng.integers(0, 3, size=places.shape)
    return places, letters


def syndromes(table, places, letters):
    s = np.zeros(len(places), dtype=np.uint64)
    for a in range(places.shape[1]):
        s ^= table[places[:, a], letters[:, a]]
    return s


def pauli(n, places, letters):
    p = ["I"] * n
    for i, c in zip(places, letters):
        p[int(i)] = "XYZ"[int(c)]
    return "".join(p)


def bits(p):
    """A Pauli string as two numbers, its X part and its Z part, qubit 0 the highest bit."""
    x = int("".join("1" if c in "XY" else "0" for c in p), 2)
    z = int("".join("1" if c in "ZY" else "0" for c in p), 2)
    return x, z


def partner(rows, p):
    """A Pauli that commutes with every row and not with p, or None if p is in the group of the rows."""
    n = len(p)
    # Unknowns: Q's X part then its Z part, 2n bits. The product of Q with a Pauli (x, z) is x.Qz + z.Qx.
    eqs = []
    for r in rows + [p]:
        x, z = bits(r)
        eqs.append(((z << n) | x, 1 if r is p else 0))
    pivots = []
    for row, rhs in eqs:
        for prow, prhs, bit in pivots:
            if row >> bit & 1:
                row ^= prow
                rhs ^= prhs
        if row == 0:
            if rhs:
                return None
            continue
        bit = row.bit_length() - 1
        pivots = [((pr ^ row, ph ^ rhs, b) if pr >> bit & 1 else (pr, ph, b)) for pr, ph, b in pivots]
        pivots.append((row, rhs, bit))
    q = 0
    for prow, prhs, bit in pivots:
        if prhs:
            q |= 1 << bit
    qx, qz = q >> n, q & ((1 << n) - 1)
    return "".join("IXZY"[(qx >> (n - 1 - i) & 1) + 2 * (qz >> (n - 1 - i) & 1)] for i in range(n))


def find(rows, d, seed=0, budget=2e8):
    """A Pauli of weight d that commutes with every row and is not in their group, and its partner."""
    rows = [r.strip().upper() for r in rows if r.strip()]
    n = len(rows[0])
    table = single(rows)
    lo, hi = (d - 1) // 2, d - (d - 1) // 2
    rng = np.random.default_rng(seed)
    count, spent = 1 << 14, 0
    while spent < budget:
        pa, la = sample(rng, n, lo, count)
        pb, lb = sample(rng, n, hi, count)
        spent += 2 * count
        sa, sb = syndromes(table, pa, la), syndromes(table, pb, lb)
        order = np.argsort(sa)
        sa_sorted = sa[order]
        at = np.searchsorted(sa_sorted, sb)
        for j in np.nonzero((at < len(sa_sorted)) & (sa_sorted[np.minimum(at, len(sa_sorted) - 1)] == sb))[0]:
            k = at[j]
            while k < len(sa_sorted) and sa_sorted[k] == sb[j]:
                i = order[k]
                k += 1
                if set(pa[i].tolist()) & set(pb[j].tolist()):
                    continue
                p = pauli(n, list(pa[i]) + list(pb[j]), list(la[i]) + list(lb[j]))
                q = partner(rows, p)
                if q is not None:
                    return p, q
        count = min(count * 2, 1 << 21)
    return None


def certificate(rows, t, p, q):
    rows = [r.strip().upper() for r in rows if r.strip()]
    n, m = len(rows[0]), len(rows)
    xs, zs = certify.columns(rows)
    out = [f"{n} {m} {t}\n"]
    out += [f"{x} {z}\n" for x, z in zip(xs, zs)]
    out += [p + "\n", q + "\n"]
    out += [r + "\n" for r in rows]
    return "".join(out)


if __name__ == "__main__":
    d = int(sys.argv[1])
    rows = sys.argv[2:] or sys.stdin.read().split()
    found = find(rows, d, seed=random.randrange(1 << 30))
    if found is None:
        sys.exit(1)
    sys.stdout.write(certificate(rows, (d - 1) // 2, *found))
