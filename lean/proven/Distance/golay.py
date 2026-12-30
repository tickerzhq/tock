# SPDX-License-Identifier: Apache-2.0
"""The quantum Golay code [[23,1,7]]: CSS from the cyclic binary Golay code, g(x) = x^11 + x^10 + x^6 + x^5 + x^4
+ x^2 + 1. Its X and Z checks are the 11 shifts of (x + 1) g(x), which span the even-weight [23,11,8] subcode.
Prints the 22 rows as Pauli strings."""

g = [1, 0, 1, 0, 1, 1, 1, 0, 0, 0, 1, 1]          # coefficients of x^0 .. x^11
h = [0] * 13
for i, c in enumerate(g):                           # (x + 1) g(x)
    h[i] ^= c
    h[i + 1] ^= c
n = 23
words = [[h[j - s] if 0 <= j - s < len(h) else 0 for j in range(n)] for s in range(11)]
for letter in "XZ":
    for w in words:
        print("".join(letter if b else "I" for b in w))
