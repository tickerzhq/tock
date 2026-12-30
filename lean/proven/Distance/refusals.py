# SPDX-License-Identifier: Apache-2.0
"""Break the distance checker's certificate in four ways and keep what Lean says to each.

    python3 lean/proven/Distance/refusals.py      writes lean/proven/Distance/refusals.json

Needs `lake build distance` in lean/proven. The unbroken certificate goes through the same steps as a
control. Each check makes Lean's kernel compile the checker again, a few minutes each.
"""

import datetime
import json
import pathlib
import re
import subprocess

here = pathlib.Path(__file__).resolve().parent
root = here.parent
out = here / "out"
out.mkdir(exist_ok=True)
ACCEPTED = "'program_checks' depends on axioms: [propext, Classical.choice, Quot.sound]"
subprocess.run([root / ".lake/build/bin/distance", out / "checker", out / "Broken.lean"], check=True)
good = (out / "Broken.lean").read_text()


def swap(old, new):
    assert good.count(old) == 1, (old, good.count(old))
    return good.replace(old, new)


rows = re.findall(r"^  0x[0-9a-f]+", good, re.M)
# The first row from the middle on that occurs once: the start values of the variables repeat.
row = next(r for r in rows[len(rows) // 2:] if good.count(r + ",") == 1)
flipped = row[:-1] + format(int(row[-1], 16) ^ 1, "x")

breaks = [
    ("control", "Nothing is changed.", good),
    ("program", f"One bit of the checker is flipped, in the middle of its {(out / 'checker').stat().st_size:,} bytes.",
     swap(row + ",", flipped + ",")),
    ("half", "The theorem now claims distinct syndromes up to one more than the half distance.",
     swap("DistinctUpTo (rowsOf input) (halfOf input)", "DistinctUpTo (rowsOf input) (halfOf input + 1)")),
    ("distance", "The theorem now claims no quiet Pauli up to weight 2t + 1, a distance of 2t + 2.",
     swap("NoQuietPauli (rowsOf input) (2 * halfOf input)", "NoQuietPauli (rowsOf input) (2 * halfOf input + 1)")),
    ("hole", "The proof that the checker compiles to these bytes is replaced by a promise.",
     swap("checker_compiled (by decide +kernel)", "sorry")),
]

lean = (root / "lean-toolchain").read_text().strip().removeprefix("leanprover/lean4:v")
today = datetime.datetime.now(datetime.timezone.utc)
kept = []
for name, what, text in breaks:
    (out / "Broken.lean").write_text(text)
    done = subprocess.run(["lake", "env", "lean", "Distance/out/Broken.lean"], cwd=root, capture_output=True, text=True)
    said = (done.stdout + done.stderr).strip().replace("Distance/out/Broken.lean", "Checker.lean")
    accepted = done.returncode == 0 and said == ACCEPTED
    assert accepted == (name == "control"), (name, said[:2000])
    print(f"{name}: {'accepted' if accepted else 'refused'}, exit {done.returncode}, {len(said)} characters", flush=True)
    if len(said) > 4000:
        first, last = said.split("\n", 1)[0], "\n".join(said.split("\n")[-4:])
        said = f"{first}\n[{len(said) - len(first) - len(last):,} characters cut here, most of them the program’s bytes]\n{last}"
    kept.append({"name": name, "what": what, "accepted": accepted, "exit": done.returncode, "said": said})
(here / "refusals.json").write_text(json.dumps({"lean": lean, "recorded": f"{today:%B} {today.day}, {today.year}", "breaks": kept},
                                             indent=1, ensure_ascii=False) + "\n")
