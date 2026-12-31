# SPDX-License-Identifier: Apache-2.0
"""Recount the qubit codes the field published in the week of December 24 to 31, 2026, with the proved checker.

    python3 lean/proven/Distance/week.py [--budget GB] [--jobs N]     writes Distance/week.json
    python3 lean/proven/Distance/week.py --exact                      adds the witness checker's verdicts
    python3 lean/proven/Distance/week.py --partial                    week.json from what has run so far
    python3 lean/proven/Distance/week.py --summary                    prints what week.json says

Needs out/checker and out/witness (docs/proven.md) and `cc -O2 -o out/fast fast.c`. Four records, each fetched at a
pinned commit or Zenodo version into Distance/out/week and checked there:

- Wayde Lyle's 740 codes over GF(2) to GF(5) (aiXiv aixiv.261230.000011, December 30), MIT: the 20 over GF(2).
- Lyle's three codes of distance 7 on 252 to 255 qubits (December 29), MIT.
- The QEC Challenge of the Unitary Foundation, Apache 2.0: every code with a claimed distance of at most 7.
- Version 1.1.0 of Arda Turgut's record (December 26), CC BY 4.0: its codes with d up to 7.

For each code with a claimed distance d of 3 to 7, on at most 256 qubits and 256 rows, it writes the certificate at
t = (d - 1) / 2 and streams it into Distance/out/checker, as recount.py does; for t = 3 the certificate is written by
fast.c, which first lists the Paulis that share a syndrome, and a code with any is not streamed, since the checker
must then print 0. A 1 proves the pure distance is at
least 2t + 1: d for an odd d, d - 1 for an even one. The checker's 0 proves nothing, so every 0 is looked at again
by `collide`, which shares nothing with the checker: it groups every Pauli of weight at most t by its syndrome and
multiplies each pair that share one. A product has weight at most 2t and syndrome zero. If every product is in the
group of the rows, the code is degenerate and nothing lighter than 2t + 1 is logical. If one is not, it is a logical
operator lighter than d, so the claimed distance is wrong; it is then written as a witness for the proved witness
checker (Distance/out/witness, up to 62 rows), and kept in Distance/week/.

Nothing here is trusted but the checkers' 1. What is trusted is that the rows read from each file are the code's
(`rows_of`, below), and, for a 0, `collide`, which is not proved.
"""

import argparse
import collections
import csv
import hashlib
import itertools
import json
import pathlib
import subprocess
import sys
import time
import urllib.request
import zipfile
from concurrent.futures import ProcessPoolExecutor
from math import comb

here = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(here))
import certify  # noqa: E402
import recount  # noqa: E402
import witness  # noqa: E402
from witness_check import meaning  # noqa: E402

store = here / "out" / "week"
progress = here / "out" / "week-progress.jsonl"
uppers = here / "out" / "week-exact.jsonl"
kept = here / "week"
checker = here / "out" / "checker"
witness_checker = here / "out" / "witness"

SOURCES = {
    "lyle": {
        "who": "Wayde Lyle",
        "title": "740 Certified Quantum Error-Correcting Code Improvements Over codetables.de Across GF(2), GF(3), "
        "GF(4), and GF(5)",
        "paper": "https://aixiv.science/abs/aixiv.261230.000011",
        "date": "2026-12-30",
        "record": "https://github.com/waydelyle/qecc-nonbinary-codetables-740",
        "doi": "10.5281/zenodo.25768142",
        "commit": "3b377ab2079cce368dacb908712491c3c0c78f5f",
        "licence": "MIT",
        # The sha256 of SHA256SUMS at that commit. Each record file must have the sha256 it lists.
        "sums": "d52912dff6d2d4dc811dbb9ba952b2dbabed0d4d3e6994737310a7b899f2dd11",
        "paths": ["SHA256SUMS", "records"],
    },
    "lyle255": {
        "who": "Wayde Lyle",
        "title": "Binary Quantum Stabilizer Code Records: [[255, 219, 7]], [[253, 215, 7]], and [[252, 214, 7]]",
        "date": "2026-12-29",
        "record": "https://github.com/waydelyle/qecc-stabilizer-records-255",
        "commit": "67212303de9df733a711539b45a82eb0ef0c69c0",
        "licence": "MIT",
        "sums": "fc24b52b98ac0cbb01b24fb38ee01e5f6fc237e003aab4d84bc13262bf6c1cb8",
        "paths": ["SHA256SUMS", "codes"],
    },
    "unitary": {
        "who": "Unitary Foundation",
        "title": "QEC Challenge: verified quantum LDPC code leaderboard",
        "paper": "https://unitary.foundation/posts/2026_qec_challenge",
        "date": "2026-12-31",
        "record": "https://github.com/unitaryfoundation/qldpc-challenge",
        "board": "https://unitaryfoundation.github.io/qldpc-challenge/",
        "commit": "96c32be611a4ade7ce812aaf3c544dbfdc434854",
        "licence": "Apache 2.0",
        # The git tree of codes/ at that commit: git checks every file against it as it fetches. certs/ holds the
        # board's own certificates of each distance, from SAT solvers, read only to compare.
        "tree": "c7f5b8ad938c876d2461830e4b63ebeb16f06206",
        "paths": ["codes", "certs"],
    },
    "turgut11": {
        "who": "Arda Turgut",
        "title": "195 qubit stabilizer codes improving the lower bounds of codetables.de, version 1.1.0",
        "date": "2026-12-26",
        "record": "https://zenodo.org/records/25647439",
        "doi": "10.5281/zenodo.25647439",
        "licence": "CC BY 4.0",
        # The md5 that Zenodo lists for each file. codes.csv lists the sha256 of each code file.
        "files": {"matrices.zip": "f4226eb95f35220c13a6cb4c2da51819", "codes.csv": "99729c9423d108191670894bea3c791d"},
    },
}


def git(*args, cwd=None):
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True).stdout.strip()


def fetch():
    """Each repository at its pinned commit, into out/week/<source>: only the paths that are read."""
    for source, info in SOURCES.items():
        folder = store / source
        if "files" in info:  # a Zenodo record: its files, each checked against the md5 Zenodo lists
            folder.mkdir(parents=True, exist_ok=True)
            for name, md5 in info["files"].items():
                path = folder / name
                if not path.exists():
                    url = info["record"].replace("/records/", "/api/records/") + f"/files/{name}/content"
                    with urllib.request.urlopen(url, timeout=120) as got:
                        path.write_bytes(got.read())
                assert hashlib.md5(path.read_bytes()).hexdigest() == md5, (source, name)
            continue
        bare = store / f"{source}.git"
        if not bare.exists():
            git("init", "--quiet", "--bare", str(bare))
            git("-C", str(bare), "fetch", "--quiet", "--depth", "1", info["record"], info["commit"])
        for path in info["paths"]:
            if not (folder / path).exists():
                tmp = store / f"{source}.new"
                tmp.mkdir(parents=True, exist_ok=True)
                archive = subprocess.run(["git", "-C", str(bare), "archive", info["commit"], path],
                                         check=True, capture_output=True).stdout
                subprocess.run(["tar", "-x", "-C", str(tmp)], input=archive, check=True)
                folder.mkdir(exist_ok=True)
                (tmp / path).rename(folder / path)
                tmp.rmdir()
        if "tree" in info:
            assert git("-C", str(bare), "rev-parse", f"{info['commit']}:codes") == info["tree"], source
        if "sums" in info:
            sums = folder / "SHA256SUMS"
            assert hashlib.sha256(sums.read_bytes()).hexdigest() == info["sums"], source


def listed(source):
    """The sha256 that SHA256SUMS lists for each file, by path."""
    out = {}
    for line in (store / source / "SHA256SUMS").read_text().splitlines():
        sha, path = line.split(maxsplit=1)
        out[path.lstrip("*")] = sha
    return out


def pauli_row(n, xs, zs):
    """A Pauli string from the qubits with an X part and those with a Z part. Both is Y."""
    x, z = set(xs), set(zs)
    assert all(0 <= i < n for i in x | z)
    return "".join("IXZY"[(i in x) + 2 * (i in z)] for i in range(n))


def rows_of(source, data, n):
    """The generators of a code file as Pauli strings, qubit 0 first."""
    if source == "lyle":  # JSON: H_x and H_z, row r is (H_x[r] | H_z[r])
        d = json.loads(data)
        rows = ["".join("IXZY"[a + 2 * b] for a, b in zip(x, z)) for x, z in zip(d["H_x"], d["H_z"])]
    elif source == "turgut11":  # as in version 1.0.0: 2n bits a line, X on qubits 1..n, then Z
        return recount.rows_of("turgut", data, n)
    elif source == "lyle255":  # a Pauli string a line
        rows = data.decode("ascii").split()
    else:  # unitary: checks S as {X: qubits, Z: qubits}, or CSS checks X and Z as lists of qubits
        checks = json.loads(data)["checks"]
        if "S" in checks:
            rows = [pauli_row(n, c.get("X", []), c.get("Z", [])) for c in checks["S"]]
        else:
            rows = [pauli_row(n, c, []) for c in checks["X"]] + [pauli_row(n, [], c) for c in checks["Z"]]
    assert rows and all(len(r) == n and set(r) <= set("IXYZ") for r in rows)
    return rows


def codes():
    """Every code of the four records: source, file, bytes, n, k, d, and what the record says of d."""
    out = []
    sums = listed("lyle")
    for path in sorted((store / "lyle" / "records").glob("q2_*.json")):
        data = path.read_bytes()
        name = f"records/{path.name}"
        assert hashlib.sha256(data).hexdigest() == sums[name], name
        d = json.loads(data)
        assert d["q"] == 2
        out.append({"source": "lyle", "file": name, "data": data, "n": d["n"], "k": d["k"], "d": d["d_claimed"],
                    "claim": d["distance_proof"], "date": SOURCES["lyle"]["date"]})
    sums = listed("lyle255")
    for path in sorted((store / "lyle255" / "codes").glob("n*/stabilizer.txt")):
        data = path.read_bytes()
        name = str(path.relative_to(store / "lyle255"))
        assert hashlib.sha256(data).hexdigest() == sums[name], name
        n = int(path.parent.name[1:])
        k = n - len(data.split())
        out.append({"source": "lyle255", "file": name, "data": data, "n": n, "k": k, "d": 7,
                    "claim": "weight <= 3 syndromes distinct, by the author's verifier", "date": SOURCES["lyle255"]["date"]})
    for path in sorted((store / "unitary" / "codes").glob("*.json")):
        data = path.read_bytes()
        d = json.loads(data)
        if d["distance"]["d"] > 7:
            continue
        dist = d["distance"]
        claim = sorted({v.get("confidence", "") for v in (dist.get(key) for key in ("P", "X", "Z")) if v})
        out.append({"source": "unitary", "file": f"codes/{path.name}", "data": data, "n": d["n"], "k": d["k"],
                    "d": dist["d"], "type": d["code_type"], "claim": "/".join(claim),
                    "date": d.get("provenance", {}).get("date")})
    table = {r["file"].rsplit("/", 1)[-1]: r["sha256"] for r in csv.DictReader(
        (store / "turgut11" / "codes.csv").read_text().splitlines())}
    with zipfile.ZipFile(store / "turgut11" / "matrices.zip") as z:
        for name in sorted(z.namelist()):
            m = recount.NAMES["turgut"].fullmatch(name)
            if not m or int(m.group(3)) > 7:
                continue
            data = z.read(name)
            assert hashlib.sha256(data).hexdigest() == table[name.rsplit("/", 1)[-1]], name
            n, k, d = map(int, m.groups())
            out.append({"source": "turgut11", "file": name, "data": data, "n": n, "k": k, "d": d,
                        "claim": "the author's verifier", "date": SOURCES["turgut11"]["date"]})
    return out


def basis(rows):
    """The rows as 2n-bit numbers in echelon form, for asking whether a Pauli is a product of rows."""
    out = {}
    for r in rows:
        v = vec(r)
        while v:
            top = v.bit_length() - 1
            if top not in out:
                out[top] = v
                break
            v ^= out[top]
    return out


def vec(p):
    x, z = witness.bits(p)
    return (x << len(p)) | z


def in_group(b, p):
    v = vec(p)
    while v:
        top = v.bit_length() - 1
        if top not in b:
            return False
        v ^= b[top]
    return True


def product(a, b):
    """The product of two Pauli strings, up to phase."""
    return "".join("IXZY"["IXZY".index(x) ^ "IXZY".index(y)] for x, y in zip(a, b))


def paulis_with_syndrome(rows, t):
    """Every Pauli of weight at most t, as (syndrome, places), places as `5X,17Y`. For t = 3 by certify_big and
    sort on disk, so that tens of millions fit; else in memory."""
    xs, zs = certify.columns(rows)
    n = len(rows[0])
    part = [{"X": int(xs[i], 2), "Z": int(zs[i], 2), "Y": int(xs[i], 2) ^ int(zs[i], 2)} for i in range(n)]
    if t <= 2:
        for w in range(t + 1):
            for places in itertools.combinations(range(n), w):
                for letters in itertools.product("XYZ", repeat=w):
                    s = 0
                    for i, c in zip(places, letters):
                        s ^= part[i][c]
                    yield s, ",".join(f"{i}{c}" for i, c in zip(places, letters))
        return
    tmp = store / "rows" / f"{hashlib.sha256(''.join(rows).encode()).hexdigest()[:16]}.txt"
    tmp.parent.mkdir(exist_ok=True)
    tmp.write_text("\n".join(rows) + "\n")
    emit = subprocess.Popen([sys.executable, str(here / "certify_big.py"), str(t), str(tmp)], stdout=subprocess.PIPE)
    sort = subprocess.Popen(["sort", "-S", "1G", "-T", str(store)], stdin=emit.stdout, stdout=subprocess.PIPE,
                            env={"LC_ALL": "C", "PATH": "/usr/bin:/bin"}, text=True)
    emit.stdout.close()
    for line in sort.stdout:
        s, _, places = line.rstrip("\n").partition(" ")
        yield int(s, 16), places
    assert emit.wait() == 0 and sort.wait() == 0
    tmp.unlink()


def collide(rows, t):
    """Not proved. Pairs of Paulis of weight at most t with one syndrome, and whether their product is in the group of
    the rows. Returns the number of shared syndromes, and the lightest product that is not in the group, if any."""
    n = len(rows[0])
    b = basis(rows)
    groups = collections.defaultdict(list)
    shared, lightest = 0, None
    if t <= 2:
        for s, places in paulis_with_syndrome(rows, t):
            groups[s].append(places)
        runs = (g for g in groups.values() if len(g) > 1)
    else:
        def runs_sorted():
            last, group = None, []
            for s, places in paulis_with_syndrome(rows, t):
                if s != last:
                    if len(group) > 1:
                        yield group
                    last, group = s, []
                group.append(places)
            if len(group) > 1:
                yield group
        runs = runs_sorted()

    def string(places):
        p = ["I"] * n
        for one in places.split(",") if places else []:
            p[int(one[:-1])] = one[-1]
        return "".join(p)

    for group in runs:
        shared += len(group) - 1
        first = string(group[0])
        for other in group[1:]:
            p = product(first, string(other))
            w = sum(c != "I" for c in p)
            if (lightest is None or w < lightest[1]) and not in_group(b, p):
                lightest = (p, w)
    return shared, lightest


def fast(mode, rows, t, stream=False):
    tmp = store / "rows" / f"{hashlib.sha256(''.join(rows).encode()).hexdigest()[:16]}-{mode}.txt"
    tmp.parent.mkdir(exist_ok=True)
    tmp.write_text("\n".join(rows) + "\n")
    if not stream:
        out = subprocess.run([here / "out" / "fast", mode, str(t), tmp], capture_output=True, check=True).stdout
        tmp.unlink()
        return out
    return subprocess.Popen([here / "out" / "fast", mode, str(t), tmp], stdout=subprocess.PIPE), tmp


def check(rows, t):
    """recount.check, with the certificate for t = 3 written by fast.c and streamed into the checker, hashed."""
    if t <= 2:
        return recount.check(rows, t)
    start = time.time()
    run = subprocess.Popen([checker], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    write, tmp = fast("cert", rows, t, stream=True)
    digest, size = hashlib.sha256(), 0
    while chunk := write.stdout.read(1 << 20):
        digest.update(chunk)
        size += len(chunk)
        run.stdin.write(chunk)
    run.stdin.close()
    out = run.stdout.read()
    assert run.wait() == 0 and write.wait() == 0
    tmp.unlink()
    return int(out), size, digest.hexdigest(), round(time.time() - start, 1)


def collide_pairs(rows, pairs):
    """collide, from the pairs fast.c printed: how many, and the lightest product not in the group of the rows."""
    n = len(rows[0])
    b = basis(rows)

    def string(places):
        p = ["I"] * n
        for one in places.split(",") if places else []:
            p[int(one[:-1])] = one[-1]
        return "".join(p)

    lightest, seen = None, set()
    for line in pairs:
        a, _, c = line.partition(" ")
        p = product(string(a), string(c))
        if p in seen:
            continue
        seen.add(p)
        w = sum(ch != "I" for ch in p)
        if (lightest is None or w < lightest[1]) and not in_group(b, p):
            lightest = (p, w)
    return len(pairs), lightest


def refute(rows, p, w):
    """A witness that p, of weight w, is a logical operator, checked by the proved witness checker when it can read
    the rows (at most 62). Returns the row for week.json, and keeps the witness in Distance/week/."""
    q = witness.partner(rows, p)
    assert q is not None
    t = w // 2  # so that w <= 2t + 1
    text = witness.certificate(rows, t, p, q)
    out = {"P": p, "weight": w, "Q": q, "witness_sha256": hashlib.sha256(text.encode()).hexdigest(),
           "independent": meaning(text)["holds"]}
    if len(rows) <= 62 and len(p) <= 256:
        done = subprocess.run([witness_checker], input=text.encode(), capture_output=True, timeout=600)
        assert done.returncode == 0, done
        out["witness_verdict"] = int(done.stdout)
        out["witness_checker_sha256"] = hashlib.sha256(witness_checker.read_bytes()).hexdigest()
    else:
        out["witness_verdict"] = None
        out["witness_note"] = f"{len(rows)} rows: the proved witness checker reads at most 62"
    return out, text


def one(code, budget, checker_sha):
    """The verdict for one code, as a row of week.json."""
    source, n, k, d = code["source"], code["n"], code["k"], code["d"]
    sha = hashlib.sha256(code["data"]).hexdigest()
    row = {"source": source, "file": code["file"], "sha256": sha, "n": n, "k": k, "d": d, "claim": code["claim"],
           "date": code["date"]}
    if "type" in code:
        row["type"] = code["type"]
    rows = rows_of(source, code["data"], n)
    t = (d - 1) // 2
    row.update(t=t, rows=len(rows))
    if t == 0:
        return row | {"verdict": None, "reason": f"d = {d}: at t = 0 the checker can show only a distance of 1"}
    if n > 256 or len(rows) > 256:
        return row | {"verdict": None, "reason": f"{n} qubits and {len(rows)} rows: the checker reads at most 256 of each"}
    lightest_row = min(sum(c != "I" for c in r) for r in rows)
    estimate = recount.total(n, t) * (n + len(rows) + 2)
    pairs = None
    if t >= 3:
        # In C, in memory: first the pairs of Paulis with one syndrome. If there are any, the checker, which needs the
        # syndromes strictly increasing, must print 0, and the certificate is not streamed.
        start = time.time()
        pairs = fast("pairs", rows, t).decode().splitlines()
        row["pairs_seconds"] = round(time.time() - start, 1)
        if pairs:
            row.update(verdict=None, reason=f"{len(pairs):,} pairs of Paulis of weight at most {t} share a syndrome "
                       "(fast.c), so the checker must print 0, and it was not run")
            if lightest_row <= 2 * t:
                row["reason"] += f"; a row has weight {lightest_row}"
    if pairs is None or not pairs:
        if estimate > budget:
            return row | {"verdict": None, "estimated_bytes": estimate, "reason": "past the budget"}
        recount.checker_sha = checker_sha
        verdict, size, cert_sha, seconds = check(rows, t)
        row.update(verdict=verdict, certificate_bytes=size, certificate_sha256=cert_sha, seconds=seconds)
        if verdict == 1:
            row["shown"] = 2 * t + 1
            return row
    start = time.time()
    shared, lightest = collide(rows, t) if pairs is None else collide_pairs(rows, pairs)
    row.update(shared_syndromes=shared, collide_seconds=round(time.time() - start, 1))
    if lightest is None:
        row["finding"] = "degenerate"
        return row
    found, text = refute(rows, *lightest)
    row.update(finding="lighter logical", lighter=found)
    kept.mkdir(exist_ok=True)
    (kept / (pathlib.Path(code["file"]).stem + ".witness")).write_text(text)
    return row


def recorded_logical(source, data, n, rows, d):
    """The logical operator of weight d that the record itself gives, if it gives one and it is one."""
    found = []
    if source == "lyle":
        bits = json.loads(data)["logical_witness"]
        found.append("".join("IXZY"[a + 2 * b] for a, b in zip(bits[:n], bits[n:])))
    elif source == "lyle255":
        found.append((store / "lyle255" / "codes" / f"n{n}" / "logical.txt").read_text().strip())
    elif source == "unitary":
        dist = json.loads(data)["distance"]
        for key in ("P", "X", "Z"):
            w = (dist.get(key) or {}).get("witness")
            if isinstance(w, dict):
                found.append(pauli_row(n, w.get("X", []), w.get("Z", [])))
            elif isinstance(w, list) and all(isinstance(i, int) for i in w):
                found += [pauli_row(n, w, []), pauli_row(n, [], w)]
    def commutes(p, r):
        return sum(a != "I" and b != "I" and a != b for a, b in zip(p, r)) % 2 == 0

    for p in found:
        if (len(p) == n and sum(c != "I" for c in p) == d and all(commutes(p, r) for r in rows)
                and witness.partner(rows, p) is not None):
            return p, "the record's"
    return None


def exact(jobs):
    """For each code that passed with an odd d and at most 62 rows: a logical operator of weight d, the record's own
    or one found by witness.find, checked by the proved witness checker at the same t. With the distance checker's 1
    on the same rows and t, exact_distance (Proven/Exact.lean) makes the distance exactly d."""
    doc = json.loads((here / "week.json").read_text())
    data = {(c["source"], c["file"]): c["data"] for c in codes()}
    sha = hashlib.sha256(witness_checker.read_bytes()).hexdigest()
    todo = [r for r in doc["codes"] if r.get("verdict") == 1 and r["d"] % 2 == 1 and r["rows"] <= 62
            and "witness_verdict" not in r]
    with ProcessPoolExecutor(jobs) as pool:
        done = list(pool.map(upper, [(r, data[(r["source"], r["file"])]) for r in todo], chunksize=4))
    with uppers.open("a") as f:
        for r, extra in zip(todo, done):
            extra["witness_checker_sha256"] = sha
            r.update(extra)
            f.write(json.dumps({"file": r["file"], "sha256": r["sha256"], **extra}) + "\n")
    doc["summary"] = summary(doc["codes"])
    dump(doc)
    print(json.dumps(doc["summary"]))


def upper(args):
    r, blob = args
    n, d, t = r["n"], r["d"], r["t"]
    rows = rows_of(r["source"], blob, n)
    start = time.time()
    got = recorded_logical(r["source"], blob, n, rows, d)
    if got:
        p, whose = got
        q = witness.partner(rows, p)
    else:
        found = witness.find(rows, d, seed=int(r["sha256"][:8], 16), budget=2e7)
        if found is None:
            return {"witness_verdict": None, "witness_note": f"no logical operator of weight {d} found"}
        (p, q), whose = found, "found by witness.find"
    text = witness.certificate(rows, t, p, q)
    run = subprocess.run([witness_checker], input=text.encode(), capture_output=True, timeout=600)
    assert run.returncode == 0, run
    verdict = int(run.stdout)
    assert (verdict == 1) == meaning(text)["holds"], r["file"]
    if t <= 2:  # the certificate fits in memory: it is the one the checker accepted, and starts with these lines
        prefix = "".join(text.splitlines(keepends=True)[:n + 1]).encode()
        cert = certify.certificate(rows, t).encode()
        assert hashlib.sha256(cert).hexdigest() == r["certificate_sha256"] and cert.startswith(prefix), r["file"]
    print(f"{r['source']} {r['file']}: witness {verdict}", flush=True)
    return {"witness_verdict": verdict, "P": p, "Q": q, "P_from": whose,
            "witness_sha256": hashlib.sha256(text.encode()).hexdigest(), "witness_seconds": round(time.time() - start, 2),
            "exact": d if verdict == 1 else None}


def board(file):
    """What the board's own certificate says of the distance (certs/<slug>.json, from SAT solvers, not proved)."""
    path = store / "unitary" / "certs" / pathlib.Path(file).name
    if not path.exists():
        return {"board_certificate": None}
    c = json.loads(path.read_text())
    return {"board_certificate": {"d": c.get("d"), "d_exact": c.get("d_exact"), "d_lower": c.get("d_lower"),
                                  "solver": c.get("solver")}}


def dump(doc):
    """week.json with one line a code, so that it stays small and a change shows as the lines of its codes."""
    head = {k: v for k, v in doc.items() if k != "codes"}
    text = json.dumps(head, indent=1)[:-2] + ',\n "codes": [\n'
    text += ",\n".join("  " + json.dumps(r, separators=(",", ":")) for r in doc["codes"])
    (here / "week.json").write_text(text + "\n ]\n}\n")


def work(args):
    code, budget, checker_sha = args
    row = one(code, budget, checker_sha)
    with progress.open("a") as f:
        f.write(json.dumps(row) + "\n")
    print(f"{row['source']} {row['file']} {row['n']} {row['k']} {row['d']}: {row.get('verdict')} "
          f"{row.get('finding', row.get('reason', ''))}", flush=True)
    return row


def why(r):
    """What a row says, in a few words: its verdict and finding, or why it was not run."""
    if r.get("exact"):
        return "1, and exact by the witness checker"
    if r.get("verdict") == 1:
        return "1"
    if r.get("finding"):
        return r["finding"]
    reason = r["reason"]
    if reason.startswith("d = "):
        return "d below 3"
    if "reads at most 256" in reason:
        return "past 256 qubits or rows"
    return reason if reason in ("past the budget", "not yet run") else "a row of weight at most 2t"


def summary(rows):
    return dict(sorted(collections.Counter(why(r) for r in rows).items()))


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--budget", type=float, default=4.0, help="largest certificate to run, in GB")
    args.add_argument("--jobs", type=int, default=3)
    args.add_argument("--summary", action="store_true")
    args.add_argument("--partial", action="store_true", help="write week.json from what has run so far")
    args.add_argument("--exact", action="store_true", help="add the witness checker's verdict to week.json")
    a = args.parse_args()
    if a.exact:
        exact(a.jobs)
        return
    if a.summary:
        print(json.dumps(json.loads((here / "week.json").read_text())["summary"], indent=1))
        return
    fetch()
    recount.store.mkdir(parents=True, exist_ok=True)
    checker_sha = hashlib.sha256(checker.read_bytes()).hexdigest()
    done = {}
    if progress.exists():
        for line in progress.read_text().splitlines():
            r = json.loads(line)
            if r.get("verdict") is not None or "finding" in r or r.get("reason") != "past the budget":
                done[(r["source"], r["file"], r["sha256"])] = r
    # Version 1.1.0 of Turgut's record keeps the 112 codes of 1.0.0 unchanged: a code with the same bytes, the same t
    # and the same checker in records.json keeps that verdict, marked as kept.
    earlier = {(r["sha256"], r["t"]): r for r in json.loads((here / "records.json").read_text())["codes"]
               if r["source"] == "turgut" and r.get("checker_sha256") == checker_sha}
    todo, rows = [], []
    for c in codes():
        sha = hashlib.sha256(c["data"]).hexdigest()
        key = (c["source"], c["file"], sha)
        old = earlier.get((sha, (c["d"] - 1) // 2)) if c["source"] == "turgut11" else None
        if key in done:
            rows.append(done[key])
        elif old:
            rows.append({"source": c["source"], "file": c["file"], "sha256": sha, "n": c["n"], "k": c["k"], "d": c["d"],
                         "claim": c["claim"], "date": c["date"], "t": old["t"], "rows": old["rows"],
                         "verdict": old["verdict"], "certificate_bytes": old["certificate_bytes"],
                         "certificate_sha256": old["certificate_sha256"], "seconds": old["seconds"],
                         "shown": 2 * old["t"] + 1, "kept": f"records.json, {old['file']}"})
        else:
            todo.append(c)
    todo.sort(key=lambda c: recount.total(c["n"], (c["d"] - 1) // 2) * c["n"])
    if a.partial:  # week.json from what has run so far, the rest marked as not yet run
        rows += [{"source": c["source"], "file": c["file"], "sha256": hashlib.sha256(c["data"]).hexdigest(), "n": c["n"],
                  "k": c["k"], "d": c["d"], "claim": c["claim"], "date": c["date"], "t": (c["d"] - 1) // 2,
                  "rows": len(rows_of(c["source"], c["data"], c["n"])), "verdict": None, "reason": "not yet run"}
                 for c in todo]
    else:
        with ProcessPoolExecutor(a.jobs) as pool:
            rows += list(pool.map(work, [(c, a.budget * 1e9, checker_sha) for c in todo], chunksize=1))
    rows.sort(key=lambda r: (list(SOURCES).index(r["source"]), r["n"], r["k"], r["d"], r["file"]))
    found = {}
    if uppers.exists():
        for line in uppers.read_text().splitlines():
            x = json.loads(line)
            found[(x.pop("file"), x.pop("sha256"))] = x
    for r in rows:
        if r["source"] == "unitary":
            r.update(board(r["file"]))
        if r.get("verdict") == 1:
            r.update(found.get((r["file"], r["sha256"]), {}))
    out = {
        "note": "Written by Distance/week.py. The qubit codes published from December 24 to 31, 2026 with a claimed "
        "distance d of at most 7, each recounted at t = (d - 1) / 2 by the proved distance checker. verdict 1 proves "
        "that every Pauli of weight at most t has its own syndrome for these rows, so the pure distance is at least "
        "shown = 2t + 1. verdict 0 proves nothing; finding says what collide (not proved) found: degenerate, every "
        "Pauli of weight at most 2t that every row misses is a product of rows, or lighter logical, one that is not, "
        "so the distance is at most its weight. witness_verdict 1: the proved witness checker accepts that it is a "
        "logical operator. verdict null: not run, for the reason given.",
        "checker_sha256": checker_sha,
        "budget_gb": a.budget,
        "sources": SOURCES,
        "summary": summary(rows),
        "codes": rows,
    }
    dump(out)
    print(json.dumps(out["summary"]))


if __name__ == "__main__":
    main()
