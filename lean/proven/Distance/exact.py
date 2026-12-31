# SPDX-License-Identifier: Apache-2.0
"""The exact distance of every code in records.json: find a logical operator of weight d, and run the proved
witness checker on it.

    python3 lean/proven/Distance/exact.py         writes lean/proven/Distance/exact.json, and the witnesses to Distance/out

Needs the witness checker (`lake build witness && .lake/build/bin/witness Distance/out/witness
Distance/out/Witness.lean` in lean/proven) and the records that recount.py fetches. For each code it reads the
rows as recount.py does, searches for P and Q (witness.py, not trusted), writes the witness and streams it into the
checker. witness_check.py checks the same witness again with nothing shared.

The witness starts with the same header and qubit lines as the distance certificate the checker of records.json
accepted: both are written by certify.columns from the same rows and the same t. `code_sha256` is the sha256 of those
lines. For t up to 2 the certificate is written again and compared with its sha256 in records.json. With a 1 from each checker, `exact_distance` (Proven/Exact.lean) makes the distance exactly d.
"""

import hashlib
import json
import pathlib
import subprocess
import time

import certify
import recount
import witness
from witness_check import meaning

here = pathlib.Path(__file__).resolve().parent
binary = here / "out" / "witness"
kept = here / "out" / "witnesses"


def main():
    records = json.loads((here / "records.json").read_text())
    data = {(s, name): (blob, n, k, d) for s, name, blob, n, k, d in recount.codes()}
    checker_sha = hashlib.sha256(binary.read_bytes()).hexdigest()
    kept.mkdir(exist_ok=True)
    out = []
    for r in records["codes"]:
        # A file of version 1.1.0 with the bytes of a file of version 1.0.0 is that code, already here; a code whose
        # certificate was not run has no lower bound to pair with.
        if r.get("same_bytes_as") or r["verdict"] is None:
            continue
        blob, n, k, d = data[(r["source"], r["file"])]
        assert hashlib.sha256(blob).hexdigest() == r["sha256"], r["file"]
        rows = recount.rows_of(r["source"], blob, n)
        t = (d - 1) // 2
        start = time.time()
        found = witness.find(rows, d, seed=int(r["sha256"][:8], 16))
        row = {key: r[key] for key in ("source", "file", "sha256", "n", "k", "d", "t")}
        row["lower_bound_verdict"] = r["verdict"]
        if found is None:
            row.update(verdict=None, note=f"no logical operator of weight {d} found")
            out.append(row)
            print(f"{r['source']} {n} {k} {d}: none found", flush=True)
            continue
        p, q = found
        text = witness.certificate(rows, t, p, q)
        prefix = "".join(text.splitlines(keepends=True)[:n + 1])
        done = subprocess.run([binary], input=text.encode(), capture_output=True, timeout=600)
        assert done.returncode == 0, done
        verdict = int(done.stdout)
        check = meaning(text)
        name = r["file"].rsplit("/", 1)[-1].removesuffix(".txt") + ".witness"
        (kept / f"{r['source']}-{name}").write_text(text)
        row.update(weight=sum(c != "I" for c in p), P=p, Q=q, code_sha256=hashlib.sha256(prefix.encode()).hexdigest(),
                   witness_bytes=len(text),
                   witness_sha256=hashlib.sha256(text.encode()).hexdigest(), verdict=verdict,
                   independent=check["holds"] and check["row lines are the rows"],
                   seconds=round(time.time() - start, 2), checker_sha256=checker_sha)
        assert row["weight"] == d
        # For t up to 2 the distance certificate fits in memory: write it again, and see that it is the one the
        # distance checker accepted and that it starts with the lines of the witness.
        if t <= 2 and r["verdict"] == 1:
            cert = certify.certificate(rows, t).encode()
            row["certificate_matches"] = (hashlib.sha256(cert).hexdigest() == r["certificate_sha256"]
                                          and cert.startswith(prefix.encode()))
            assert row["certificate_matches"], r["file"]
        assert (verdict == 1) == row["independent"], row
        out.append(row)
        print(f"{r['source']} {n} {k} {d}: {verdict} in {row['seconds']} s", flush=True)
    summary = {
        "codes": len(out),
        "exact": sum(1 for x in out if x.get("verdict") == 1 and x["lower_bound_verdict"] == 1),
        "no witness found": sum(1 for x in out if x.get("verdict") is None),
        "certificate written again and matched": sum(1 for x in out if x.get("certificate_matches")),
    }
    doc = {
        "note": "Written by Distance/exact.py. For each code of records.json with a verdict, once (a file of version 1.1.0 "
        "with the bytes of one of version 1.0.0 is left out, as it is that code), a Pauli P of weight d that commutes with "
        "every row and a Pauli Q that commutes with every row and not with P, checked by the proved witness checker. "
        "verdict 1 proves the rows commute and P is a logical operator, so the distance is at most d; with the "
        "distance checker's 1 on a certificate with the same header and qubit lines (code_sha256), exact_distance in "
        "Proven/Exact.lean makes it exactly d. independent: witness_check.py agrees, sharing nothing with the checker. "
        "certificate_matches (t up to 2): the distance certificate, written again, has the sha256 in records.json and "
        "starts with the witness's header and qubit lines; for t of 3 or 4 both are written by certify.columns from the same "
        "rows.",
        "summary": summary,
        "codes": out,
    }
    (here / "exact.json").write_text(json.dumps(doc, indent=1) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
