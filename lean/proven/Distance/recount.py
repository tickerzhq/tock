# SPDX-License-Identifier: Apache-2.0
"""Recount published qubit codes with the proved distance checker.

    python3 lean/proven/Distance/recount.py [--budget GB|disk] [--jobs N] [--fresh]     writes Distance/records.json

Fetches four CC BY 4.0 records from Zenodo and two from GitHub into Distance/out/records (their checksums are
pinned below), reads every code with an odd distance d of 5 or 7, and of 9 in version 1.1.0 of Turgut's record,
writes the certificate for t = (d - 1) / 2 and streams it into Distance/out/checker, hashing it as it goes. A
certificate whose size passes --budget (in GB, default 4; `disk` is the free disk where the records are, measured at
the start) is not run and keeps its row. A file of version 1.1.0 with the same bytes as a file of version 1.0.0 that
has a verdict keeps that verdict, with `same_bytes_as` naming the row it came from. A code already in records.json
with a verdict, from the same file bytes and the same checker,
is kept, unless --fresh. A 0 is checked again with the brute force of differential.py, which shares nothing with
the checker or certify.py, so a 0 is a finding and not a fault of the pipeline.

Nothing here is trusted: the checker proves what it accepts, from the rows it reads. What is trusted is that the
rows read from each file are the code's stabilizer generators (`rows_of`, below, about 20 lines).
"""

import argparse
import csv
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import threading
import time
import shutil
import urllib.error
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from math import comb

here = pathlib.Path(__file__).resolve().parent
checker = here / "out" / "checker"
store = here / "out" / "records"
checker_sha = None
progress = here / "out" / "progress.jsonl"
saving = threading.Lock()
sys.path.insert(0, str(here))
import certify  # noqa: E402
import differential  # noqa: E402

SOURCES = {
    "demin": {
        "who": "Daniil Demin",
        "title": "Seventy-Seven New Pure Binary Qubit Stabilizer Codes via Depth-10 Forward Expurgation and "
        "Coordinate-Ascent Repair",
        "record": "https://zenodo.org/records/25069087",
        "doi": "10.5281/zenodo.25069087",
        "licence": "CC BY 4.0",
        "files": {"qec-77-world-records-v1.zip": "a69afe52d192878e90453050172e7c4d"},
    },
    "turgut": {
        "who": "Arda Turgut",
        "title": "112 qubit stabilizer codes improving the lower bounds of codetables.de, version 1.0.0",
        "record": "https://zenodo.org/records/25108366",
        "doi": "10.5281/zenodo.25108366",
        "licence": "CC BY 4.0",
        "files": {"matrices.zip": "2ff8bc3319528ce468f2e173e3b71e15", "codes.csv": "e8f80dbff88d3e0123fdd0d7ea42e7f3"},
    },
    "turgut-1.1.0": {
        "who": "Arda Turgut",
        "title": "195 qubit stabilizer codes improving the lower bounds of codetables.de, version 1.1.0",
        "record": "https://zenodo.org/records/25647439",
        "doi": "10.5281/zenodo.25647439",
        "concept_doi": "10.5281/zenodo.25108365",
        "licence": "CC BY 4.0",
        "files": {"matrices.zip": "f4226eb95f35220c13a6cb4c2da51819", "codes.csv": "99729c9423d108191670894bea3c791d"},
    },
    "volokitin": {
        "who": "Eugene Volokitin",
        "title": "New Record-Breaking Qubit Stabilizer Codes via Exact MacWilliams-Guided Search",
        "record": "https://zenodo.org/records/25095439",
        "doi": "10.5281/zenodo.25095439",
        "licence": "CC BY 4.0",
        "files": {"zenodo_release.zip": "99d92470432e369ab29a597541e523a4"},
    },
    "girard": {
        "who": "Marin Girard",
        "title": "192 binary stabilizer codes, n = 53-254, d = 5-13",
        "record": "https://github.com/MarinAndreGirard/qubit-stabilizer-codes-2026",
        "commit": "1dfc1a45364bfafeb5226227761ee0c335dce39e",
        "licence": "CC BY 4.0",
        # The sha256 of codes.csv at that commit. Each stabilizer file is then checked against codes.csv.
        "files": {"codes.csv": "c56dc6bb22fae71e3c4cce9f84ba486264bee1519fb76eadebcc6021babf68df"},
    },
    "marchesi": {
        "who": "Marco Marchesi",
        "title": "Breaking 72 Records in Grassl's Quantum Code Tables on a Laptop via Subset-Exact Expurgation",
        "record": "https://github.com/marcomarchesi/qecc",
        "paper": "https://hexagonmath.org/2612.01298v1",
        "doi": "10.5281/zenodo.25215057",
        "commit": "8d5c48b02c12ffd3e81a23ae9dbf97bbaac0947e",
        "licence": "MIT (the code files), CC BY 4.0 (the paper)",
        # The sha256 of codes/records.json at that commit. It lists, for each code, the sha256 of its generators as
        # Pauli strings joined by newlines, which each file's rows, as read here, must give.
        "files": {"records.json": "da46228049daed8e709acd498f6194df9dfcb63b2fa95cf647640971ec06894e"},
    },
}
NAMES = {
    "demin": re.compile(r"(?:.*/)?code_(\d+)_(\d+)_(\d+)\.txt"),
    "turgut": re.compile(r"(?:.*/)?n(\d+)_k(\d+)_d(\d+)\.txt"),
    "turgut-1.1.0": re.compile(r"(?:.*/)?n(\d+)_k(\d+)_d(\d+)\.txt"),
    "volokitin": re.compile(r"(?:.*/)?matrices/q2_n(\d+)_k(\d+)_d(\d+)_stabilizer\.txt"),
    "girard": re.compile(r"(?:.*/)?n(\d+)_k(\d+)_d(\d+)\.txt"),
    "marchesi": re.compile(r"(?:.*/)?n(\d+)_k(\d+)_d(\d+)\.txt"),
}
# The distances recounted in each record. d = 9 (t = 4) only where it was asked for.
DISTANCES = {"turgut-1.1.0": (5, 7, 9)}


def wanted(source, d):
    return d in DISTANCES.get(source, (5, 7))


GIT = ("girard", "marchesi")


def marchesi_table():
    """Marchesi's records.json: one record per code, with the sha256 of its generators."""
    return json.loads((store / "marchesi" / "records.json").read_text())["records"]


def marchesi_name(r):
    return f"n{r['n']:03d}_k{r['k']:03d}_d{r['d']:02d}.txt"


def fetch_marchesi():
    """Marchesi's codes from his repository at the pinned commit. Each file's rows must hash to his listed sha256."""
    info = SOURCES["marchesi"]
    folder = store / "marchesi"
    folder.mkdir(parents=True, exist_ok=True)
    raw = info["record"].replace("https://github.com/", "https://raw.githubusercontent.com/") + "/" + info["commit"]
    table = folder / "records.json"
    if not table.exists():
        with urllib.request.urlopen(f"{raw}/codes/records.json", timeout=120) as got:
            table.write_bytes(got.read())
    assert hashlib.sha256(table.read_bytes()).hexdigest() == info["files"]["records.json"]
    for r in marchesi_table():
        if r["d"] not in (5, 7):
            continue
        path = folder / marchesi_name(r)
        if not path.exists():
            with urllib.request.urlopen(f"{raw}/codes/stabilizers/{path.name}", timeout=120) as got:
                path.write_bytes(got.read())
        rows = rows_of("marchesi", path.read_bytes(), r["n"])
        assert hashlib.sha256("\n".join(rows).encode()).hexdigest() == r["sha256"], path


def girard_table():
    """Girard's codes.csv: one row per code, with the file and its sha256."""
    return list(csv.DictReader((store / "girard" / "codes.csv").read_text().splitlines()))


def fetch_girard():
    """Girard's record is a git repository, not a Zenodo record: its files at the pinned commit, each checked."""
    info = SOURCES["girard"]
    folder = store / "girard"
    folder.mkdir(parents=True, exist_ok=True)
    raw = info["record"].replace("https://github.com/", "https://raw.githubusercontent.com/") + "/" + info["commit"]
    table = folder / "codes.csv"
    if not table.exists():
        with urllib.request.urlopen(f"{raw}/codes/codes.csv", timeout=120) as got:
            table.write_bytes(got.read())
    assert hashlib.sha256(table.read_bytes()).hexdigest() == info["files"]["codes.csv"]
    for r in girard_table():
        if int(r["d"]) not in (5, 7):
            continue
        path = folder / r["stabilizer_file"].rsplit("/", 1)[-1]
        if not path.exists():
            with urllib.request.urlopen(f"{raw}/codes/{r['stabilizer_file']}", timeout=120) as got:
                path.write_bytes(got.read())
        assert hashlib.sha256(path.read_bytes()).hexdigest() == r["stabilizer_sha256"], path


def fetch():
    if "girard" in SOURCES:
        fetch_girard()
    if "marchesi" in SOURCES:
        fetch_marchesi()
    for source, info in SOURCES.items():
        if source in GIT:
            continue
        folder = store / source
        folder.mkdir(parents=True, exist_ok=True)
        record = info["record"].replace("/records/", "/api/records/")
        for name, md5 in info["files"].items():
            path = folder / name
            for wait in (60, 120, 240, None):  # Zenodo answers 429 to a burst: wait and try again, three times
                if path.exists():
                    break
                try:
                    with urllib.request.urlopen(f"{record}/files/{name}/content", timeout=120) as got:
                        path.write_bytes(got.read())
                except urllib.error.HTTPError as e:
                    if e.code != 429 or wait is None:
                        raise
                    time.sleep(wait)
            assert hashlib.md5(path.read_bytes()).hexdigest() == md5, (source, name)


def codes():
    """Every code of the three records: source, member name, its bytes, n, k, d."""
    out = []
    for source in (s for s in GIT if s in SOURCES):
        for path in sorted((store / source).glob("*.txt")):
            m = NAMES[source].fullmatch(path.name)
            if m:
                n, k, d = map(int, m.groups())
                out.append((source, path.name, path.read_bytes(), n, k, d))
    for source in SOURCES:
        for path in sorted((store / source).glob("*.zip")):
            with zipfile.ZipFile(path) as z:
                for name in sorted(z.namelist()):
                    m = NAMES[source].fullmatch(name)
                    if m:
                        n, k, d = map(int, m.groups())
                        out.append((source, name, z.read(name), n, k, d))
    return out


def listed():
    """The sha256 that each author lists for each code file, by source and file name."""
    out = {}
    for source in SOURCES:
        for path in sorted((store / source).glob("*.zip")):
            with zipfile.ZipFile(path) as z:
                for name in z.namelist():
                    if name.endswith("SHA256SUMS.txt"):
                        for line in z.read(name).decode().splitlines():
                            parts = line.split()
                            if len(parts) == 2:
                                out[(source, parts[1].lstrip("*").rsplit("/", 1)[-1])] = parts[0]
        table = store / source / "codes.csv"
        if source == "girard":
            for r in girard_table():
                out[(source, r["stabilizer_file"].rsplit("/", 1)[-1])] = r["stabilizer_sha256"]
        elif source == "marchesi":
            # He lists the sha256 of the generators, not of the file: a file counts as listed when its rows give it.
            for r in marchesi_table():
                path = store / source / marchesi_name(r)
                if path.exists() and hashlib.sha256("\n".join(rows_of(source, path.read_bytes(), r["n"])).encode()
                                                    ).hexdigest() == r["sha256"]:
                    out[(source, path.name)] = hashlib.sha256(path.read_bytes()).hexdigest()
        elif table.exists():
            for r in csv.DictReader(table.read_text().splitlines()):
                out[(source, r["file"].rsplit("/", 1)[-1])] = r["sha256"]
    return out


def rows_of(source, data, n):
    """The generators of a code file as Pauli strings. X and Z both set is Y."""
    text = data.decode("ascii")
    if source == "demin":  # a line `n r`, then r Pauli strings
        lines = text.split()
        assert int(lines[0]) == n
        rows = lines[2:2 + int(lines[1])]
    elif source.startswith("turgut"):  # 2n bits a line: X on qubits 1..n, then Z
        rows = []
        for line in text.split():
            assert len(line) == 2 * n and set(line) <= set("01")
            rows.append("".join("IXZY"[int(a) + 2 * int(b)] for a, b in zip(line[:n], line[n:])))
    else:  # volokitin, girard, marchesi: comment lines, then `X bits | Z bits`
        rows = []
        for line in text.splitlines():
            m = re.fullmatch(r"\s*([01]+)\s*\|\s*([01]+)\s*", line)
            if m:
                x, z = m.groups()
                assert len(x) == len(z) == n
                rows.append("".join("IXZY"[int(a) + 2 * int(b)] for a, b in zip(x, z)))
    assert rows and all(len(r) == n and set(r) <= set("IXYZ") for r in rows)
    return rows


def total(n, t):
    return sum(comb(n, j) * 3 ** j for j in range(t + 1))


def lines_big(rows, t):
    """certify_big.py's three passes, in one pipe: the Pauli lines sorted on disk by syndrome."""
    tmp = store / "rows" / f"{hashlib.sha256(''.join(rows).encode()).hexdigest()[:16]}.txt"
    tmp.parent.mkdir(exist_ok=True)
    tmp.write_text("\n".join(rows) + "\n")
    big = [sys.executable, str(here / "certify_big.py")]
    emit = subprocess.Popen(big + [str(t), str(tmp)], stdout=subprocess.PIPE)
    sort = subprocess.Popen(["sort", "-S", "1G", "-T", str(store)], stdin=emit.stdout, stdout=subprocess.PIPE,
                            env={"LC_ALL": "C", "PATH": "/usr/bin:/bin"})
    emit.stdout.close()
    finish = subprocess.Popen(big + ["finish", str(t), str(tmp)], stdin=sort.stdout, stdout=subprocess.PIPE)
    sort.stdout.close()
    return finish, [emit, sort, finish], tmp


def check(rows, t):
    """Stream the certificate into the checker; its verdict, size, sha256 and the seconds it took."""
    start = time.time()
    run = subprocess.Popen([checker], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    digest, size = hashlib.sha256(), 0
    if t <= 2:
        text = certify.certificate(rows, t).encode()
        digest.update(text)
        size = len(text)
        out, _ = run.communicate(text)
        procs, tmp = [], None
    else:
        finish, procs, tmp = lines_big(rows, t)
        while chunk := finish.stdout.read(1 << 20):
            digest.update(chunk)
            size += len(chunk)
            run.stdin.write(chunk)
        run.stdin.close()
        out = run.stdout.read()
        run.wait()
    for p in procs:
        assert p.wait() == 0
    if tmp:
        tmp.unlink()
    assert run.returncode == 0
    return int(out), size, digest.hexdigest(), round(time.time() - start, 1)


def one(code, budget, before):
    source, name, data, n, k, d = code
    t = (d - 1) // 2
    rows = rows_of(source, data, n)
    row = {"source": source, "file": name, "sha256": hashlib.sha256(data).hexdigest(), "n": n, "k": k, "d": d, "t": t,
           "rows": len(rows)}
    kept = before.get((source, name, row["sha256"], t))
    if kept and kept.get("verdict") is not None and kept.get("checker_sha256") == checker_sha:
        return kept
    if len(rows) != n - k:
        row["note"] = f"{len(rows)} rows, not n - k = {n - k}"
    estimate = total(n, t) * (n + len(rows) + 2)
    if estimate > budget:
        row.update(verdict=None, estimated_bytes=estimate,
                   not_run=f"the certificate, about {size(estimate)}, passes the budget of {size(budget)}")
        return row
    verdict, got, sha, seconds = check(rows, t)
    row.update(verdict=verdict, certificate_bytes=got, certificate_sha256=sha, seconds=seconds,
               checker_sha256=checker_sha)
    if verdict != 1:
        row["brute_force_distinct"] = differential.brute_masks(rows, t)
    print(f"{source} {n} {k} {d}: {verdict} in {seconds} s, {got:,} bytes", flush=True)
    with saving, progress.open("a") as f:
        f.write(json.dumps(row) + "\n")
    return row


def size(b):
    return f"{b / 1e9:.2f} GB" if b >= 1e9 else f"{b / 1e6:.1f} MB"


def table():
    """records.json as a markdown table."""
    rows = json.loads((here / "records.json").read_text())["codes"]
    out = ["| source | file | sha256 | n | k | d | t | verdict | certificate | seconds |",
           "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for r in rows:
        if r["verdict"] is None:
            verdict, cert, secs = "not run", f"{size(r['estimated_bytes'])} (estimated)", ""
        else:
            verdict, cert, secs = str(r["verdict"]), size(r["certificate_bytes"]), str(r["seconds"])
            if r.get("same_bytes_as"):
                verdict += ", same bytes as 1.0.0"
            if r["verdict"] != 1:
                verdict += f", brute force: {'distinct' if r['brute_force_distinct'] else 'a shared syndrome'}"
        name = r["file"].rsplit("/", 1)[-1]
        out.append(f"| {r['source']} | `{name}` | `{r['sha256'][:16]}` | {r['n']} | {r['k']} | {r['d']} | {r['t']} | "
                   f"{verdict} | {cert} | {secs} |")
    return "\n".join(out) + "\n"


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--budget", default="4", help="largest certificate to run, in GB, or `disk` for the free disk")
    args.add_argument("--jobs", type=int, default=3)
    args.add_argument("--table", action="store_true", help="print records.json as a markdown table")
    args.add_argument("--fresh", action="store_true", help="run every code again, even with a verdict")
    args.add_argument("--sources", default=",".join(SOURCES), help="the records to read, by name, comma separated")
    a = args.parse_args()
    for s in [s for s in SOURCES if s not in a.sources.split(",")]:
        del SOURCES[s]
    if a.table:
        sys.stdout.write(table())
        return
    fetch()
    budget = shutil.disk_usage(store).free / 1e9 if a.budget == "disk" else float(a.budget)
    budget = float(f"{budget:.1f}")
    before = {}
    global checker_sha
    checker_sha = hashlib.sha256(checker.read_bytes()).hexdigest()
    if not a.fresh:
        # Verdicts of this checker from a run that stopped part way are kept too.
        done = json.loads((here / "records.json").read_text())["codes"] if (here / "records.json").exists() else []
        if progress.exists():
            done += [json.loads(line) for line in progress.read_text().splitlines()]
        for r in done:
            before[(r["source"], r["file"], r["sha256"], r["t"])] = r
    else:
        progress.unlink(missing_ok=True)
    todo = sorted((c for c in codes() if wanted(c[0], c[5])), key=lambda c: total(c[3], (c[5] - 1) // 2) * c[3])
    # A file of version 1.1.0 with the bytes of a file of version 1.0.0 is that code: it is not run, and keeps the
    # row of version 1.0.0 from this run, with same_bytes_as naming it. This holds with --fresh too.
    v100 = {(hashlib.sha256(c[2]).hexdigest(), c[1]): c for c in todo if c[0] == "turgut"}
    same = [c for c in todo if c[0] == "turgut-1.1.0" and (hashlib.sha256(c[2]).hexdigest(), c[1]) in v100]
    todo = [c for c in todo if c not in same]
    with ThreadPoolExecutor(a.jobs) as pool:
        rows = list(pool.map(lambda c: one(c, budget * 1e9, before), todo))
    first = {(r["sha256"], r["file"], r["t"]): r for r in rows if r["source"] == "turgut"}
    for c in same:
        r = first[(hashlib.sha256(c[2]).hexdigest(), c[1], (c[5] - 1) // 2)]
        rows.append({**r, "source": "turgut-1.1.0", "same_bytes_as": f"turgut {c[1]}"})
    rows.sort(key=lambda r: (r["source"], r["n"], r["k"], r["d"]))
    by_author = listed()
    for r in rows:
        r["sha256_as_listed"] = by_author.get((r["source"], r["file"].rsplit("/", 1)[-1])) == r["sha256"]
    older = {hashlib.sha256(c[2]).hexdigest() for c in codes() if c[0] == "turgut"}
    for r in rows:
        if r["source"] == "turgut-1.1.0":
            r["in_version_1_0_0"] = r["sha256"] in older
    skipped = {s: sum(1 for c in codes() if c[0] == s and not wanted(s, c[5])) for s in SOURCES}
    # Girard's files are fetched only for d of 5 or 7, so his own table counts the rest.
    if "girard" in skipped:
        skipped["girard"] = sum(1 for r in girard_table() if int(r["d"]) not in (5, 7))
    beyond = {s: "d = 11" if s == "turgut-1.1.0" else "d of 9 or more" if s == "girard" else "d = 9" for s in SOURCES}
    out = {
        "note": "Written by Distance/recount.py. Each code with an odd distance d of 5 or 7, and of 9 in version "
        "1.1.0 of Turgut's record, recounted at t = (d - 1) / 2 by the proved checker. verdict 1 proves that every "
        "Pauli of weight at most t has its own syndrome for these rows, so the pure distance is at least "
        "2t + 1 = d. verdict null: not run, the certificate would pass the budget (not_run says by how much). "
        "sha256_as_listed: the file's sha256 is the one its author lists (SHA256SUMS.txt or codes.csv in the "
        "record). same_bytes_as: a file of version 1.1.0 with the same bytes as one of version 1.0.0, whose "
        "verdict it keeps. in_version_1_0_0: the file's bytes are in version 1.0.0.",
        "budget_gb": budget,
        "budget": "the free disk where the records are, at the start of the run" if a.budget == "disk" else "set",
        "sources": SOURCES,
        "left_out": {s: f"{v} with an even d or {beyond[s]}" for s, v in skipped.items()},
        "codes": rows,
    }
    (here / "records.json").write_text(json.dumps(out, indent=1) + "\n")


if __name__ == "__main__":
    main()
