#!/usr/bin/env node
// The proof step: is a learner's program right on every list, not only on the 27 it was run on?
//   node bench/meaning/prove.mjs <name>     at most four model calls: one prover, Lean's errors sent back each round
//   node bench/meaning/prove.mjs check      no model: checks every saved proof again and prints the table
// The statements are ours. The prover writes only lemmas and proofs; each theorem is checked against our statement.
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ask, save } from "../wordless/run.mjs";
import { held } from "../wordless/world.mjs";
import { gradeAnswer, readInvention } from "./run.mjs";

const HERE = dirname(fileURLToPath(import.meta.url)), RUNS = join(HERE, "runs"), ROUNDS = 4;
const seedOf = (name) => [...name].reduce((a, c) => a * 31 + c.charCodeAt(0), 7) % 100000;

// What the asked behaviours mean, written by us, to match bench/wordless/world.mjs.
export const REFS = `def ref_inc (l : List Int) : List Int := l.map (· + 1)
def ref_dbl (l : List Int) : List Int := l.map (· * 2)
def ref_neg (l : List Int) : List Int := l.map (fun x => 0 - x)
def ref_sq (l : List Int) : List Int := l.map (fun x => x * x)
def ref_pos (l : List Int) : List Int := l.filter (fun x => decide (x > 0))
def ref_even (l : List Int) : List Int := l.filter (fun x => x % 2 == 0)
def ref_sort (l : List Int) : List Int := l.mergeSort (fun a b => decide (a ≤ b))
def ref_rev (l : List Int) : List Int := l.reverse
def ref_sum (l : List Int) : List Int := [l.foldl (· + ·) 0]
def ref_len (l : List Int) : List Int := [(l.length : Int)]
def ref_tail (l : List Int) : List Int := l.drop 1
${held.map((p, k) => `def refQ${k + 1} (l : List Int) : List Int := ${p.reduce((e, s) => `ref_${s} (${e})`, "l")}`).join("\n")}`;
const statement = (k, prog) => `∀ l : List Int, run ${JSON.stringify(prog)} l = refQ${k + 1} l`;


const BANNED = /#eval|run_cmd|run_elab|run_meta|\bIO\b|\bunsafe\b|implemented_by|@\[extern|initialize|\bmacro\b|\belab\b|\bsyntax\b|import|\bsorry\b|\badmit\b|axiom\s|opaque\s|@\[implemented|\bmain\b/;
export function checkLean(source, proofs, goals) {
  const dir = mkdtempSync(join(tmpdir(), "proof-")), file = join(dir, "P.lean");
  writeFileSync(join(dir, "lean-toolchain"), "leanprover/lean4:v4.33.1\n");
  const checks = goals.map((g, i) => `theorem check_${i} : ${g.statement} := ${g.name}\n#print axioms check_${i}`).join("\n");
  writeFileSync(file, `${source}\n\n${REFS}\n\n${proofs}\n\n${checks}\n`);
  const r = spawnSync("unshare", ["--user", "--map-root-user", "--net", "lean", file], { cwd: dir, encoding: "utf8", timeout: 600000, env: { PATH: process.env.PATH, HOME: process.env.HOME }, maxBuffer: 1 << 26 });
  rmSync(dir, { recursive: true, force: true });
  const text = `${r.stdout}\n${r.stderr}`, ok = goals.map((_, i) => {
    const m = text.match(new RegExp(`'check_${i}' depends on axioms: \\[([^\\]]*)\\]|'check_${i}' does not depend on any axioms`));
    return !!m && (m[1] ?? "").split(",").map((s) => s.trim()).filter(Boolean).every((a) => ["propext", "Classical.choice", "Quot.sound"].includes(a));
  });
  const errors = text.split("\n").filter((l) => /error/.test(l)).slice(0, 60).join("\n");
  return { ok, errors: errors || (r.error ? r.error.message : "") };
}

function goalsOf(name) {
  const dir = join(RUNS, name), inv = readInvention(readFileSync(join(dir, "invent.raw.md"), "utf8"), "lean");
  // learner 1's program where it solved the question, else learner 2's
  const answers = [1, 2].map((n) => { const raw = readFileSync(join(dir, `veiled-${n}.raw.md`), "utf8"); let l = []; try { l = JSON.parse(raw.match(/```(?:json)?\n([\s\S]*?)```/)?.[1] ?? raw); } catch { /* floor: unreadable */ } return { ok: gradeAnswer(inv, seedOf(name), "veiled", raw), list: l }; });
  const goals = [];
  held.forEach((_, k) => {
    const pick = answers.findIndex((a) => a.ok[k]);
    if (pick < 0) return;
    const raw = answers[pick].list[k];
    goals.push({ k, learner: pick + 1, veiled: raw });
  });
  return { inv, goals };
}

function prompt(inv, goals, last) {
  return `Here is a small language for programs over lists of whole numbers, defined in Lean 4 (version 4.33.1, core library only, no Mathlib, no imports):

\`\`\`lean
${inv.source}
\`\`\`

And these reference definitions:

\`\`\`lean
${REFS}
\`\`\`

Prove each of these theorems. Use exactly these names and statements.

\`\`\`lean
${goals.map((g) => `theorem ${g.name} : ${g.statement}`).join("\n")}
\`\`\`

Answer with one lean code block holding any lemmas you need and the ${goals.length} theorems with their proofs. Do not repeat the language or the reference definitions; they come before your block. No sorry, admit, axiom, #eval, macros or IO. If a theorem cannot be proved, leave it out.${last ? `\n\nYour last answer gave these errors from Lean. Fix them and answer again with the whole block.\n\n\`\`\`\n${last}\n\`\`\`` : ""}`;
}


if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [, , name] = process.argv;
  const { veil } = await import("../wordless/run.mjs");
  const build = (n) => {
    const { inv, goals } = goalsOf(n), v = veil(inv, seedOf(n));
    return { inv, goals: goals.map((g) => { const prog = v.show(g.veiled); return { ...g, prog, name: `q${g.k + 1}`, statement: statement(g.k, prog) }; }) };
  };
  if (name === "check") {
    const rows = [];
    for (const n of readdirSync(RUNS).sort()) {
      const dir = join(RUNS, n); if (!existsSync(join(dir, "prove-1.raw.md"))) continue;
      const { inv, goals } = build(n), last = readdirSync(dir).filter((f) => /^prove-\d\.raw\.md$/.test(f)).sort().at(-1);
      const block = readFileSync(join(dir, last), "utf8").match(/```lean\n([\s\S]*?)```/)?.[1] ?? "";
      const r = BANNED.test(block) ? { ok: goals.map(() => false) } : checkLean(inv.source, block, goals);
      rows.push({ name: n, rounds: +last.match(/\d/)[0], proved: r.ok.filter(Boolean).length, of: goals.length, ok: r.ok.map(Number).join("") });
    }
    console.table(rows);
  } else {
    if (!/^[a-z]+$/.test(name ?? "")) throw new Error("give an invention name");
    const dir = join(RUNS, name), { inv, goals } = build(name); let last = "";
    for (let round = 1; round <= ROUNDS; round++) {
      const f = `prove-${round}`;
      if (existsSync(join(dir, `${f}.raw.md`))) { console.log(`${f} exists; a saved answer is never asked again`); break; }
      const p = prompt(inv, goals, last), raw = await ask(p); save(dir, f, p, raw);
      const block = raw.match(/```lean\n([\s\S]*?)```/)?.[1] ?? "";
      const r = BANNED.test(block) ? { ok: goals.map(() => false), errors: "the answer uses a word that is refused (sorry, admit, axiom, #eval, macros, IO, import)" } : checkLean(inv.source, block, goals);
      console.log(`${name} round ${round}: ${r.ok.filter(Boolean).length} of ${goals.length} proved`);
      if (r.ok.every(Boolean)) break;
      last = r.errors || "some theorems did not check";
    }
  }
}
