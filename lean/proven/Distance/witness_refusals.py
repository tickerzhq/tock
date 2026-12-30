# SPDX-License-Identifier: Apache-2.0
"""Break the witness checker's certificate in four ways and keep what Lean says to each.

    python3 lean/proven/Distance/witness_refusals.py      writes lean/proven/Distance/witness_refusals.json

Needs `lake build witness` in lean/proven. The unbroken certificate goes through the same steps as a control. Each
check makes Lean's kernel compile the witness checker again, about a quarter of a minute each.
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
ACCEPTED = "'program_witnesses' depends on axioms: [propext, Classical.choice, Quot.sound]"
subprocess.run([root / ".lake/build/bin/witness", out / "witness", out / "BrokenWitness.lean"], check=True,
               capture_output=True)
good = (out / "BrokenWitness.lean").read_text()


def swap(old, new):
    assert good.count(old) == 1, (old, good.count(old))
    return good.replace(old, new)


rows = re.findall(r"^  0x[0-9a-f]+", good, re.M)
row = next(r for r in rows[len(rows) // 2:] if good.count(r + ",") == 1)
flipped = row[:-1] + format(int(row[-1], 16) ^ 1, "x")

breaks = [
    ("control", "Nothing is changed.", good),
    ("program", f"One bit of the witness checker is flipped, in the middle of its {(out / 'witness').stat().st_size:,} bytes.",
     swap(row + ",", flipped + ",")),
    ("weight", "The theorem now claims a logical operator of weight at most 2t, one less, a distance of at most 2t.",
     swap("p.weight ≤ 2 * halfOf input + 1", "p.weight ≤ 2 * halfOf input")),
    ("anyone", "The theorem now claims the logical operator for any input, not only for one the checker prints 1 for.",
     swap("(witness.run input = 1 → Valid", "(True → Valid")),
    ("hole", "The proof that the witness checker compiles to these bytes is replaced by a promise.",
     swap("witness_compiled (by decide +kernel)", "sorry")),
]

lean = (root / "lean-toolchain").read_text().strip().removeprefix("leanprover/lean4:v")
today = datetime.datetime.now(datetime.timezone.utc)
kept = []
for name, what, text in breaks:
    (out / "BrokenWitness.lean").write_text(text)
    done = subprocess.run(["lake", "env", "lean", "Distance/out/BrokenWitness.lean"], cwd=root, capture_output=True,
                          text=True)
    said = (done.stdout + done.stderr).strip().replace("Distance/out/BrokenWitness.lean", "Witness.lean")
    accepted = done.returncode == 0 and said == ACCEPTED
    assert accepted == (name == "control"), (name, said[:2000])
    print(f"{name}: {'accepted' if accepted else 'refused'}, exit {done.returncode}, {len(said)} characters", flush=True)
    if len(said) > 4000:
        first, last = said.split("\n", 1)[0], "\n".join(said.split("\n")[-4:])
        said = f"{first}\n[{len(said) - len(first) - len(last):,} characters cut here, most of them the program’s bytes]\n{last}"
    kept.append({"name": name, "what": what, "accepted": accepted, "exit": done.returncode, "said": said})
(here / "witness_refusals.json").write_text(json.dumps({"lean": lean, "recorded": f"{today:%B} {today.day}, {today.year}",
                                                        "breaks": kept}, indent=1, ensure_ascii=False) + "\n")
