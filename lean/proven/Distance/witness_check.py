# SPDX-License-Identifier: Apache-2.0
"""Check a witness for the witness checker without the checker, from the meaning in Proven/Logical.lean.

    python3 witness_check.py < witness.txt          prints what holds, as JSON

Shares nothing with witness.py or certify.py. It reads the rows from the qubit lines as Proven/Code.lean does (row
r has an X on qubit i where bit r of the syndrome of Z on it is 1, a Z where bit r of the syndrome of X is), and
asks of the rows and of P and Q, letter by letter: do the rows commute with one another, do P and Q commute with
every row, do P and Q anticommute, and what is the weight of P.
"""

import json
import sys


def anticommute(a, b):
    """Whether two single-qubit Paulis anticommute."""
    return a != "I" and b != "I" and a != b


def product(p, q):
    """The symplectic product of two Pauli strings: 1 if they anticommute."""
    return sum(anticommute(a, b) for a, b in zip(p, q)) % 2


def meaning(text):
    lines = text.split("\n")
    n, m, t = (int(w) for w in lines[0].split(" "))
    cols = [lines[1 + i].split(" ") for i in range(n)]
    rows = []
    for r in range(m):
        row = ""
        for i in range(n):
            x, z = cols[i][1][r] == "1", cols[i][0][r] == "1"
            row += "IXZY"[x + 2 * z]
        rows.append(row)
    p, q = lines[n + 1], lines[n + 2]
    given = lines[n + 3:n + 3 + m]
    return {
        "n": n, "m": m, "t": t,
        "rows commute": all(product(a, b) == 0 for a in rows for b in rows),
        "P commutes": all(product(p, r) == 0 for r in rows),
        "Q commutes": all(product(q, r) == 0 for r in rows),
        "P and Q anticommute": product(p, q) == 1,
        "weight of P": sum(c != "I" for c in p),
        "row lines are the rows": given == rows,
        "holds": all(product(a, b) == 0 for a in rows for b in rows) and all(product(p, r) == 0 for r in rows)
        and all(product(q, r) == 0 for r in rows) and product(p, q) == 1 and sum(c != "I" for c in p) <= 2 * t + 1,
    }


if __name__ == "__main__":
    print(json.dumps(meaning(sys.stdin.read())))
