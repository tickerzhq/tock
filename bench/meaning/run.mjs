#!/usr/bin/env node
// The wordless test again, with one change: the inventor writes what its notation means in Lean, not JavaScript.
//   node bench/meaning/run.mjs invent <name> lean|js   one model call
//   node bench/meaning/run.mjs learn <name>            four model calls: two veiled learners, two scrambled
//   node bench/meaning/run.mjs learn <name> foreign    two model calls: learners for the second control
//   node bench/meaning/run.mjs grade                   no model: grades every saved answer again and prints the table
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ask, execute, prompts, same, save, veil, wordless } from "../wordless/run.mjs";
import { apply, held, inputs, table, train } from "../wordless/world.mjs";

const HERE = dirname(fileURLToPath(import.meta.url)), RUNS = join(HERE, "runs");
// The same lists as bench/wordless, so the two benches ask the same questions.
const shown = (k) => inputs(100 + k, 5), hidden = (k) => [...inputs(900 + k, 24), [], [3], [-4]];
const seedOf = (name) => [...name].reduce((a, c) => a * 31 + c.charCodeAt(0), 7) % 100000;

// Lean can run code while it reads a file. A model's file may only define functions: no commands that act, no IO, no escape to C.
const BANNED = /#eval|#print|#exit|run_cmd|run_elab|run_meta|\bIO\b|\bunsafe\b|implemented_by|@\[extern|initialize|\bmacro\b|\belab\b|\bsyntax\b|import|open\s+System|ST\.Ref|IO\.|EIO|BaseIO|private\s+def\s+main|\bmain\b/;
export function leanRefusal(source) {
  if (BANNED.test(source)) return "the Lean source uses a command or name that can act outside the function";
  if (!/def\s+run\s*\(\s*\w+\s*:\s*String\s*\)\s*\(\s*\w+\s*:\s*List\s+Int\s*\)\s*:\s*List\s+Int/.test(source)) return "no def run (program : String) (list : List Int) : List Int";
  return null;
}
const leanList = (l) => `[${l.map((x) => (x < 0 ? `(${x})` : `${x}`)).join(", ")}]`;
const leanString = (s) => JSON.stringify(s); // a JSON string with no control characters is a Lean string literal
// One Lean process per behaviour: a program that never ends costs that behaviour, not the rest.
function runLean(source, program, lists) {
  const dir = mkdtempSync(join(tmpdir(), "meaning-")), file = join(dir, "M.lean");
  writeFileSync(join(dir, "lean-toolchain"), "leanprover/lean4:v4.33.1\n");
  writeFileSync(file, `${source}\n\ndef main : IO Unit := do\n${lists.map((l) => `  IO.println ("@@" ++ toString (run ${leanString(program)} ${leanList(l)}))`).join("\n")}\n`);
  const cmd = process.platform === "linux" ? ["unshare", "--user", "--map-root-user", "--net", "lean", "--run", file] : null;
  if (!cmd) throw new Error("model-written Lean runs only where the network can be taken away (Linux)");
  const r = spawnSync(cmd[0], cmd.slice(1), { cwd: dir, encoding: "utf8", timeout: 120000, env: { PATH: process.env.PATH, HOME: process.env.HOME, ...(process.env.ELAN_HOME ? { ELAN_HOME: process.env.ELAN_HOME } : {}) }, maxBuffer: 1 << 26 });
  rmSync(dir, { recursive: true, force: true });
  if (r.status !== 0) return { error: (r.stderr || r.stdout || r.error?.message || "lean did not finish").slice(0, 2000) };
  const lines = r.stdout.split("\n").filter((s) => s.startsWith("@@")).map((s) => s.slice(2));
  if (lines.length !== lists.length) return { error: "lean printed the wrong number of lines" };
  try { return { out: lines.map((s) => JSON.parse(s)) }; } catch { return { error: "lean printed something that is not a list" }; }
}
export function solves(inv, programs, tasks) {
  if (inv.lang === "js") {
    const jobs = [], at = [];
    tasks.forEach((t, k) => hidden(k).forEach((i) => { jobs.push([programs[k] ?? "", i]); at.push([k, apply(t, i)]); }));
    const out = execute(inv.source, jobs), ok = tasks.map((_, k) => wordless(programs[k]));
    out.forEach((o, n) => { if (!same(o, at[n][1])) ok[at[n][0]] = false; });
    return ok;
  }
  return tasks.map((t, k) => {
    if (!wordless(programs[k])) return false;
    const r = runLean(inv.source, programs[k], hidden(k));
    return !r.error && r.out.every((o, n) => same(o, apply(t, hidden(k)[n])));
  });
}

export function readInvention(raw, lang) {
  const source = raw.match(lang !== "js" ? /```lean\n([\s\S]*?)```/ : /```(?:js|javascript)\n([\s\S]*?)```/)?.[1], list = raw.match(/```json\n([\s\S]*?)```/)?.[1];
  if (!source || !list) throw new Error("no interpreter or no programs in the answer");
  return { lang, source, programs: JSON.parse(list) };
}
export function gate(inv) {
  if (inv.lang !== "js") { const why = leanRefusal(inv.source); if (why) return [why]; }
  if (inv.lang === "total" && /\bpartial\b/.test(inv.source)) return ["the Lean source uses partial def, which this arm refuses"];
  if (inv.programs.length !== train.length) return ["wrong number of programs"];
  return solves(inv, inv.programs, train).flatMap((ok, k) => (ok ? [] : [`behaviour ${k + 1}: ${wordless(inv.programs[k]) ? "wrong output on some input, or the interpreter failed" : "uses a letter, a digit or a space, or is empty or too long"}`]));
}

const block = (lang) => lang === "lean"
  ? "First a lean block for Lean 4 (version 4.33.1, the core library only, no imports) that defines def run (program : String) (list : List Int) : List Int and whatever it needs. partial def is allowed. Only definitions: no #eval, no IO, no main."
  : lang === "total"
  ? "First a lean block for Lean 4 (version 4.33.1, the core library only, no imports) that defines def run (program : String) (list : List Int) : List Int and whatever it needs. Every definition must be total, so that Lean can reason about it: no partial def, and recursion Lean accepts as terminating. Only definitions: no #eval, no IO, no main."
  : "First a js block that defines function run(program, list) and returns the new list, plain JavaScript with no imports or exports.";
export const inventPrompt = (lang) => `Invent a notation for programs that turn one list of whole numbers into another.\n\nRules\n- A program is a string with no letters, no digits and no spaces, in any script. Symbols only.\n- Another mind will learn your notation from programs and what they do to lists. Nobody will explain it, and it will never see your interpreter. It will then have to write programs for behaviours that are not below but are built from the same kinds of parts, some of them longer.\n- So make it easy to work out from examples alone.\n\nWrite programs for these ${train.length} behaviours. Each must hold for every list of whole numbers, the empty list included.\n\n${train.map((t, k) => `(${k + 1})\n${table(t, shown(k))}`).join("\n\n")}\n\nAnswer with two code blocks and nothing else. ${block(lang)} Then a json block: an array of ${train.length} program strings, in order.`;


// The second control (2026-12-31, frozen before it ran): each program is shown beside what a behaviour from outside the
// language does. None of these can be built from the eleven parts, so no reshuffling of the pairs explains them.
const foreignSteps = {
  abs: (l) => l.map((x) => Math.abs(x)), triple: (l) => l.map((x) => 3 * x), half: (l) => l.map((x) => Math.floor(x / 2)),
  mod3: (l) => l.map((x) => ((x % 3) + 3) % 3), rotl: (l) => (l.length ? [...l.slice(1), l[0]] : []), dup: (l) => l.flatMap((x) => [x, x]),
  max: (l) => (l.length ? [Math.max(...l)] : []), min: (l) => (l.length ? [Math.min(...l)] : []),
};
export const foreign = ["abs", "triple", "half", "mod3", "rotl", "dup", "max", "min", "abs triple", "rotl dup", "half abs", "mod3 max", "triple rotl", "dup min", "abs mod3"].map((s) => s.split(" "));
const foreignApply = (p, l) => p.reduce((v, s) => foreignSteps[s](v), l).map((x) => x + 0);
const foreignTable = (p, ins) => ins.map((i) => `${JSON.stringify(i)} -> ${JSON.stringify(foreignApply(p, i))}`).join("\n");
const asked = (k) => inputs(500 + k, 6);
export function foreignPrompt(inv, seed) {
  const v = veil(inv, seed), body = "Each block is a program in a notation you have never seen, then what it does to some lists.\n\n" + inv.programs.map((p, k) => `${v.hide(p)}\n${foreignTable(foreign[k], shown(k))}`).join("\n\n");
  return `${body}\n\nNow the other way round. For each numbered block, write one program in the same notation that does this to every list, not only the ones shown.\n\n${held.map((t, k) => `(${k + 1})\n${table(t, asked(k))}`).join("\n\n")}\n\nAnswer with one json code block: an array of ${held.length} strings, in order. Only symbols that appear above in programs. Use null where you cannot.`;
}

export function gradeAnswer(inv, seed, arm, raw) {
  const v = veil(inv, seed); let list = [];
  try { list = JSON.parse(raw.match(/```(?:json)?\n([\s\S]*?)```/)?.[1] ?? raw); } catch { /* floor: an unreadable answer solves nothing */ list = []; }
  if (!Array.isArray(list)) list = [];
  return solves(inv, held.map((_, k) => (typeof list[k] !== "string" ? "" : v.show(list[k]))), held);
}
const langOf = (dir) => readFileSync(join(dir, "lang"), "utf8").trim();
export function regrade() {
  const rows = [];
  for (const name of existsSync(RUNS) ? readdirSync(RUNS).sort() : []) {
    const dir = join(RUNS, name), lang = langOf(dir); let inv;
    try { inv = readInvention(readFileSync(join(dir, "invent.raw.md"), "utf8"), lang); } catch (e) { rows.push({ name, lang, arm: "gate", failed: [e.message] }); continue; }
    const failed = gate(inv);
    if (failed.length) { rows.push({ name, lang, arm: "gate", failed }); continue; }
    rows.push({ name, lang, arm: "gate", failed: [] });
    for (const f of readdirSync(dir).filter((f) => /^(veiled|scrambled|foreign)-\d\.raw\.md$/.test(f)).sort()) {
      const [arm, n] = f.split(".")[0].split("-"), ok = gradeAnswer(inv, seedOf(name), arm, readFileSync(join(dir, f), "utf8"));
      rows.push({ name, lang, arm, learner: +n, solved: ok.filter(Boolean).length, of: held.length, ok: ok.map(Number).join("") });
    }
  }
  return rows;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [, , cmd, name, lang] = process.argv, dir = join(RUNS, name ?? "");
  if (cmd !== "grade" && !/^[a-z]+$/.test(name ?? "")) throw new Error("give the run a name in small letters");
  if (cmd === "invent") {
    if (!["lean", "js", "total"].includes(lang)) throw new Error("say lean, total or js");
    if (existsSync(dir)) throw new Error("that run exists; a failed one is kept");
    const prompt = inventPrompt(lang), raw = await ask(prompt); save(dir, "invent", prompt, raw); writeFileSync(join(dir, "lang"), `${lang}\n`);
    let failed; try { failed = gate(readInvention(raw, lang)); } catch (e) { failed = [e.message]; }
    console.log(failed.length ? `refused\n${failed.join("\n")}` : "passed the gate");
  } else if (cmd === "learn") {
    const inv = readInvention(readFileSync(join(dir, "invent.raw.md"), "utf8"), langOf(dir)); if (gate(inv).length) throw new Error("this invention did not pass the gate");
    const p = { ...prompts(inv, seedOf(name)), foreign: foreignPrompt(inv, seedOf(name)) }, arms = lang === "foreign" ? ["foreign"] : ["veiled", "scrambled"], all = arms.flatMap((arm) => [1, 2].map((n) => [`${arm}-${n}`, p[arm]])).filter(([f]) => !existsSync(join(dir, `${f}.raw.md`)));
    await Promise.all(all.map(async ([f, q]) => save(dir, f, q, await ask(q))));
  }
  if (cmd !== "invent") console.table(regrade());
}
