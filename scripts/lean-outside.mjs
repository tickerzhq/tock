#!/usr/bin/env node
// Runs every Lean proof in this repository through six kernels, four of them written apart from Lean's own, and writes replays/outside.json.
//   node scripts/lean-outside.mjs            all of them, about 10 minutes on 4 cores
//   node scripts/lean-outside.mjs --changed  only files that differ from the record, which keeps the rest. GitHub always asks for all of them
//   node scripts/lean-outside.mjs lean/      only paths that start with this, printed and not written
//
// scripts/lean-check.sh has Lean's own kernel accept each file. This asks it again and five more: Lean's kernel built to stop when its
// memory is damaged, lean4lean and nanoda (by other people), con-leche (by the Lean team, proven consistent in Lean) and con-ron (the
// same in Rust). They come with Lean and run through `lake check --paranoid`, which also refuses any axiom but the three in AXIOMS.
// A proof no kernel should accept goes in first; if one accepts it, nothing is written.
// lean/proven needs another Lean and is not in here: lean/proven/check.sh checks it.
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const ROOT = new URL("../", import.meta.url).pathname, changed = process.argv[2] === "--changed", only = changed ? undefined : process.argv[2], toolchain = readFileSync(join(ROOT, "lean-toolchain"), "utf8").trim(), D = mkdtempSync(join(tmpdir(), "lean-outside-"));
const KERNELS = ["Lean paranoid", "lean4lean", "nanoda", "con-leche", "con-ron", "Lean default"], AXIOMS = ["propext", "Classical.choice", "Quot.sound"];
const run = (command, args) => new Promise((ok) => { const p = spawn(command, args, { cwd: D, env: { ...process.env, LEAN_PATH: ".lake/build/lib/lean" } }); let out = "", err = ""; p.stdout.on("data", (x) => (out += x)); p.stderr.on("data", (x) => (err += x)); p.on("close", (code) => ok({ code: code ?? 1, out, err })); });
const all = execFileSync("git", ["ls-files", "*.lean", ":!lean/proven"], { cwd: ROOT, encoding: "utf8" }).trim().split("\n").filter((f) => !only || f.startsWith(only)).sort();
const version = toolchain.replace(/.*:v/, ""), sha = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");
// What the record already says of a file that is still the same, asked of the same Lean and the same kernels.
const record = changed ? JSON.parse(readFileSync(join(ROOT, "replays/outside.json"), "utf8")) : { checked: [] }, known = record.lean === version && String(record.kernels) === String(KERNELS) ? record.checked : [];
const kept = new Map(known.filter((k) => all.includes(k.path) && sha(join(ROOT, k.path)) === k.sha256).map((k) => [k.path, k])), files = all.filter((f) => !kept.has(f));
try {
  mkdirSync(join(D, "Of"));
  writeFileSync(join(D, "lean-toolchain"), `${toolchain}\n`);
  writeFileSync(join(D, "lakefile.toml"), 'name = "outside"\ndefaultTargets = ["Of"]\n[[lean_lib]]\nname = "Of"\nglobs = ["Of.+"]\n');
  files.forEach((f, i) => copyFileSync(join(ROOT, f), join(D, `Of/F${i}.lean`)));
  // False, "proven" by True.intro, with Lean's own check turned off.
  writeFileSync(join(D, "Of/Liar.lean"), "import Lean\nopen Lean\nset_option debug.skipKernelTC true\nrun_meta addDecl (.thmDecl { name := `liar, levelParams := [], type := mkConst ``False, value := mkConst ``True.intro })\n");
  writeFileSync(join(D, "Names.lean"), "import Lean\nopen Lean\ndef main (a : List String) : IO Unit := do\n  initSearchPath (← findSysroot) [\".lake/build/lib/lean\"]\n  let env ← importModules #[{module := a.head!.toName}] {}\n  for c in env.header.moduleData[(env.getModuleIdx? a.head!.toName).get!]!.constants do if c matches .thmInfo _ then IO.println c.name\n");
  const built = await run("lake", ["build"]); if (built.code) throw new Error(built.out + built.err);
  const check = async (module) => {
    const listed = await run("lean", ["--run", "Names.lean", `Of.${module}`]); if (listed.code) throw new Error(`${module}: its theorems could not be listed\n${listed.err}`);
    const names = listed.out.trim().split("\n").filter(Boolean); if (!names.length) return { theorems: 0, accepted: [], axioms: [] };
    // A few constants the kernels build numbers and letters from have to be in the export.
    const made = await run("lake", ["env", "leanexport", `Of.${module}`, "--", "Char.ofNat", "String.ofList", "Nat.gcd", "Nat.pow", "Nat.log2", "Nat.land", "Nat.shiftRight", "Nat.xor", ...names]); if (made.code) throw new Error(made.err);
    writeFileSync(join(D, `${module}.ndjson`), made.out);
    const { code, out, err } = await run("lake", ["check", "--from-export", `${module}.ndjson`, "--paranoid"]), log = out + err; rmSync(join(D, `${module}.ndjson`));
    return { theorems: names.length, code, accepted: KERNELS.filter((k) => log.includes(`${k} kernel accepts the solution`)), axioms: log.match(/^Uses axioms: (.*)$/m)?.[1].split(", ").sort() ?? [], log };
  };
  const liar = await check("Liar"); if (liar.code === 0 || liar.accepted.length || !KERNELS.every((k) => liar.log.includes(`${k} kernel rejected the solution`))) throw new Error(`a false proof was not refused by every kernel:\n${liar.log}`);
  console.log(`a false proof: refused by all ${KERNELS.length}`);
  const checked = []; let next = 0;
  await Promise.all(Array.from({ length: 2 }, async () => {
    while (next < files.length) {
      const i = next++, path = files[i], began = Date.now(), { theorems, code, accepted, axioms, log } = await check(`F${i}`);
      if (theorems && (code || accepted.length !== KERNELS.length || axioms.some((a) => !AXIOMS.includes(a)))) throw new Error(`${path} was not accepted:\n${log}`);
      console.log(theorems ? `${path}: ${theorems} theorems, accepted by ${accepted.length}, ${Math.round((Date.now() - began) / 1000)} s` : `${path}: no theorem in it`);
      checked[i] = { path, sha256: sha(join(D, `Of/F${i}.lean`)), theorems, axioms };
    }
  }));
  if (!only) writeFileSync(join(ROOT, "replays/outside.json"), `{\n  "lean": ${JSON.stringify(version)},\n  "note": "Written by scripts/lean-outside.mjs: every theorem in these files, those Lean derives itself included, was accepted by all of these kernels, and a false proof was refused by all of them.",\n  "kernels": ${JSON.stringify(KERNELS)},\n  "checked": [\n${all.map((f) => `    ${JSON.stringify(kept.get(f) ?? checked[files.indexOf(f)])}`).join(",\n")}\n  ]\n}\n`);
} finally { rmSync(D, { recursive: true, force: true }); }
