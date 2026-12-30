# SPDX-License-Identifier: Apache-2.0
"""Turn generators in symplectic form, `X bits|Z bits` a line with `#` comments, into Pauli rows for
certify.py: X and Z both set is Y. Not trusted, like certify.py.

    python3 symplectic.py codes/girard-n062-k033-d07.txt | python3 certify.py 3 | out/checker
"""

import sys

for line in open(sys.argv[1]):
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    x, z = line.split("|")
    assert len(x) == len(z) and set(x + z) <= set("01"), line
    print("".join("IXZY"[int(a) + 2 * int(b)] for a, b in zip(x, z)))
