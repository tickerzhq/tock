#!/usr/bin/env node
// The four total Lean inventions again, now with learners of two companies that took no part: OpenAI's gpt-oss-20b and
// Alibaba's qwen3-coder-30b, on Amazon Bedrock (bench/meaning/bedrock.py, run by .github/workflows/meaning-bedrock.yml).
//   node bench/meaning/families.mjs prompts        writes families/prompts-<phase>.json for the phase in families/stage.json
//   node bench/meaning/families.mjs grade          grades every saved reply in families/replies/, writes families/results.json
// Prompts are written here and answers graded here, by the inventor's own Lean, exactly as run.mjs grades. The workflow only
// sends each prompt to its model and saves what comes back.
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { held, rng, shuffle } from "../wordless/world.mjs";
import { prompts as wordlessPrompts } from "../wordless/run.mjs";
import { foreignPrompt, gradeAnswer, readInvention } from "./run.mjs";

const HERE = dirname(fileURLToPath(import.meta.url)), DIR = join(HERE, "families"), RUNS = join(HERE, "runs");
const stage = () => JSON.parse(readFileSync(join(DIR, "stage.json"), "utf8"));
const seedOf = (name) => [...name].reduce((a, c) => a * 31 + c.charCodeAt(0), 7) % 100000;
const invention = (name) => readInvention(readFileSync(join(RUNS, name, "invent.raw.md"), "utf8"), "total");
const jsonOf = (raw) => { try { const l = JSON.parse(raw.match(/```(?:json)?\n([\s\S]*?)```/)?.[1] ?? raw); return Array.isArray(l) ? l : []; } catch { /* floor: unreadable */ return []; } };

// Phase 2: a learner that solved half or more of the scrambled arm is shown its own answer and asked how it paired the blocks.
const pairingPrompt = (base, answer) => `${base}\n\nYou answered:\n\n${answer}\n\nThe programs above may not be beside their own lists. Say which list block you took each program to really belong to. Answer with one json code block: an array with one number for each program block above, in order, giving the position (counting from 1) of the list block you paired it with.`;

// The true pairing behind the scrambled arm, rebuilt the way wordless/run.mjs prompts() shuffles: block j shows program j beside
// the lists of behaviour wrong[j], so program k's own lists stand in the block j with wrong[j] === k.
export function truePairing(name) {
  const inv = invention(name), id = inv.programs.map((_, k) => k);
  let seed = seedOf(name), wrong = shuffle(id, rng(seed + 1));
  while (wrong.some((x, k) => x === k)) wrong = shuffle(id, rng(++seed + 1000));
  return id.map((k) => wrong.indexOf(k) + 1);
}

function writePrompts() {
  const s = stage(), out = {};
  for (const name of s.inventions) {
    const inv = invention(name), p = { ...wordlessPrompts(inv, seedOf(name)), foreign: foreignPrompt(inv, seedOf(name)) };
    for (const family of s.families) for (const [arm, n] of Object.entries(s.arms)) for (let i = 1; i <= n; i++) {
      const key = `${name}/${family}-${arm}-${i}`;
      if (s.phase === 1) out[key] = { family, prompt: p[arm] };
      else if (arm === "scrambled") {
        const raw = join(DIR, "replies", `${key}.raw.md`);
        if (!existsSync(raw)) continue;
        const answer = readFileSync(raw, "utf8"), ok = gradeAnswer(inv, seedOf(name), arm, answer);
        if (ok.filter(Boolean).length * 2 >= ok.length) out[`${key}-pairing`] = { family, prompt: pairingPrompt(p[arm], answer) };
      }
    }
  }
  mkdirSync(DIR, { recursive: true });
  writeFileSync(join(DIR, `prompts-${s.phase}.json`), JSON.stringify(out, null, 1) + "\n");
  console.log(`${Object.keys(out).length} prompts for phase ${s.phase}`);
}

function grade() {
  const s = stage(), rows = [], pairings = [], dir = join(DIR, "replies");
  for (const name of s.inventions) {
    const inv = invention(name), seed = seedOf(name), truth = truePairing(name), files = existsSync(join(dir, name)) ? readdirSync(join(dir, name)).sort() : [];
    for (const f of files) {
      const m = f.match(/^(.+)-(veiled|scrambled|foreign)-(\d+)\.raw\.md$/);
      if (!m) continue;
      const ok = gradeAnswer(inv, seed, m[2], readFileSync(join(dir, name, f), "utf8"));
      rows.push({ name, family: m[1], arm: m[2], learner: +m[3], solved: ok.filter(Boolean).length, of: held.length, ok: ok.map(Number).join("") });
    }
    for (const f of files.filter((f) => f.endsWith("-pairing.raw.md"))) {
      const said = jsonOf(readFileSync(join(dir, name, f), "utf8"));
      pairings.push({ name, file: f, right: truth.filter((t, k) => Number(said[k]) === t).length, of: truth.length });
    }
  }
  const sum = (family, arm) => rows.filter((r) => r.family === family && r.arm === arm).reduce((t, r) => ({ solved: t.solved + r.solved, of: t.of + r.of, learners: t.learners + 1, solvers: t.solvers + (r.solved * 2 >= r.of ? 1 : 0) }), { solved: 0, of: 0, learners: 0, solvers: 0 });
  const summary = Object.fromEntries(s.families.map((f) => [f, Object.fromEntries(Object.keys(s.arms).map((a) => [a, sum(f, a)]))]));
  writeFileSync(join(DIR, "results.json"), JSON.stringify({ phase: s.phase, summary, pairings, rows }, null, 1) + "\n");
  console.log(JSON.stringify({ summary, pairings }));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const cmd = process.argv[2];
  if (cmd === "prompts") writePrompts();
  else if (cmd === "grade") grade();
  else throw new Error("say prompts or grade");
}
