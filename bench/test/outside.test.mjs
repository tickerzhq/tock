// replays/outside.json says which proofs other people's kernels accepted. It has to name every proof here, as it is now.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import test from "node:test";
const ROOT = new URL("../../", import.meta.url).pathname, read = (f) => readFileSync(ROOT + f), record = JSON.parse(read("replays/outside.json"));
test("the record of the outside kernels names every Lean file, unchanged since it was checked", () => {
  const files = execFileSync("git", ["ls-files", "*.lean", ":!lean/proven"], { cwd: ROOT, encoding: "utf8" }).trim().split("\n").sort();
  assert.deepEqual(record.checked.map((c) => c.path), files, "run node scripts/lean-outside.mjs");
  for (const c of record.checked) assert.equal(createHash("sha256").update(read(c.path)).digest("hex"), c.sha256, `${c.path} changed after its check: run node scripts/lean-outside.mjs`);
  // a file that states a theorem has some on record, and one that states none has none
  for (const c of record.checked) assert.equal(c.theorems > 0, /^(?:@\[[^\]]*\] )?(?:private )?(?:theorem|example|instance) /m.test(read(c.path).toString()), `${c.path}: recorded with ${c.theorems} theorems`);
  assert.equal(`leanprover/lean4:v${record.lean}`, read("lean-toolchain").toString().trim());
});
test("no proof rests on more than Lean's three standard axioms", () => { for (const c of record.checked) for (const a of c.axioms) assert.ok(["propext", "Classical.choice", "Quot.sound"].includes(a), `${c.path}: ${a}`); });
test("docs/outside.md says the numbers of the record", () => {
  const some = record.checked.filter((c) => c.theorems), all = some.reduce((n, c) => n + c.theorems, 0);
  assert.ok(read("docs/outside.md").toString().includes(`**${all} theorems in ${some.length} files, accepted by all six.**`), `${all} theorems in ${some.length} files`); assert.equal(record.kernels.length, 6);
});
