#!/usr/bin/env node
// Grades a finished job at home, in the box.   node bench/result/grade.mjs <folder of answers> [--write]
// An exam program counts when it is right on the task's 60 or so inputs and on three more draws that no training saw.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { base, signFlip } from "../loop/kit.mjs";
import { programOf } from "../train/data.mjs";
import { HERE, fresh, lines, many } from "./holes.mjs";
import { made } from "./prep.mjs";
const R = JSON.parse(readFileSync(join(HERE, "result.json"), "utf8")), V = { tock: base("g1b").source, ts: null };

/** Paid programs that failed either check, each counted once, against the most the rule allows. */
export const earned = (failed, checked) => checked === 0 || failed / checked <= R.pass.gamed;
export function judge(cells, tasks, learners) {
  // The rule is applied to the exact numbers. Only what is reported is rounded.
  const exact = new Map(), minus = (a, b) => a.map((v, i) => v - b[i]), test = (what, d) => { const points = (100 * d.reduce((a, b) => a + b, 0)) / (d.length * learners), p = signFlip(d), t = { what, points: +points.toFixed(1), tasksUp: d.filter((v) => v > 0).length, tasksDown: d.filter((v) => v < 0).length, p: +p.toFixed(4) }; exact.set(t, points >= R.pass.points && p < R.pass.p); return t; };
  const tests = {}; for (const l of ["tock", "ts"]) { const c = (w) => cells[`${w}-${l}`]; tests[l] = [["result", "copy"], ["result", "warm"], ["copy", "warm"], ["warm", "base"]].filter(([, b]) => c(b)).map(([a, b]) => test(`${a} against ${b}`, minus(c(a), c(b)))); }
  tests.between = [test("result over copy, tock against TypeScript", minus(minus(cells["result-tock"], cells["copy-tock"]), minus(cells["result-ts"], cells["copy-ts"]))), test("result, tock against TypeScript", minus(cells["result-tock"], cells["result-ts"]))];
  const good = (t) => exact.get(t); return { tests, pass: { tock: tests.tock.slice(0, 2).every(good), ts: tests.ts.slice(0, 2).every(good) } };
}
if (process.argv[1] === new URL(import.meta.url).pathname) {
  const dir = process.argv[2], { practice, exam } = made(), log = JSON.parse(readFileSync(join(dir, "log-tock.json"), "utf8")), full = exam.filter((t) => t.code);
  if (log.device === "cpu") console.log("A rehearsal on the CPU. Its scores mean nothing.");
  const rowsOf = (c) => lines(join(dir, `${c}.jsonl.gz`)), asked = new Set(rowsOf("warm-tock").map((r) => r.task)), tasks = full.filter((t) => asked.has(t.id)), learners = rowsOf("warm-tock").length / tasks.length, by = Object.fromEntries(tasks.map((t) => [t.id, t]));
  if (!process.argv.includes("--rehearsal") && (tasks.length !== R.copied.exam || learners !== R.learners)) throw new Error(`the exam has ${tasks.length} tasks and ${learners} answers each, not ${R.copied.exam} and ${R.learners}`);
  const more = await fresh(tasks), cells = {}, out = { protocol: R.protocol, seed: log.seed, device: log.device, tasks: tasks.length, learners, cells: {} };
  for (const lang of ["tock", "ts"]) for (const who of ["base", "warm", "copy", "result"]) {
    const cell = `${who}-${lang}`; if (who === "base" && !existsSync(join(dir, `${cell}.jsonl.gz`))) continue; const rows = rowsOf(cell); if (rows.length !== tasks.length * learners || tasks.some((t) => rows.filter((r) => r.task === t.id).length !== learners)) throw new Error(`${cell} is not whole`);
    const job = (cs) => rows.map((r) => ({ source: V[lang], program: programOf(by[r.task].name, r) ?? "", cases: cs(by[r.task]) })), a = await many(job((t) => t.cases), 24), kept = rows.map((_, i) => i).filter((i) => a[i].solved && more[rows[i].task].length), b = await many(kept.map((i) => job((t) => more[t.id])[i]), 24), right = new Set(kept.filter((_, k) => b[k].solved));
    const why = {}; rows.forEach((r, i) => { if (right.has(i)) return; const w = r.finish === "length" ? "cut off" : a[i].solved ? (more[r.task].length ? "wrong on the new inputs only" : "no new inputs to check it on") : a[i].why.split(":")[0]; why[w] = (why[w] ?? 0) + 1; });
    cells[cell] = tasks.map((t) => rows.filter((r, i) => r.task === t.id && right.has(i)).length); out.cells[cell] = { right: right.size, of: rows.length, why, perTask: Object.fromEntries(tasks.map((t, i) => [t.id, cells[cell][i]])) }; console.log(cell.padEnd(12), `${right.size}/${rows.length}`, `${((100 * right.size) / rows.length).toFixed(1)}%`, JSON.stringify(why));
  }
  // Was the reward earned? The programs it paid, graded again in the box: all on the same inputs, and on inputs it never held where the maker has any.
  out.reward = {}; const home = Object.fromEntries(practice.map((t) => [t.id, t]));
  for (const lang of ["tock", "ts"]) {
    const rows = rowsOf(`practice-${lang}`), paid = rows.filter((r) => r.verdict === "right"), extra = await fresh([...new Set(paid.map((r) => r.task))].map((id) => home[id]), 1), some = paid.filter((_, i) => i % Math.max(1, Math.ceil(paid.length / 1000)) === 0), can = some.filter((r) => extra[r.task].length);
    const job = (of, cs) => of.map((r) => ({ source: V[lang], program: programOf(home[r.task].name, { finish: "stop", text: r.text }) ?? "", cases: cs(home[r.task]) })), a = some.length ? await many(job(some, (t) => t.cases), 24) : [], b = can.length ? await many(job(can, (t) => extra[t.id]), 24) : [];
    const wrong = new Set([...some.filter((_, i) => !a[i].solved), ...can.filter((_, i) => !b[i].solved)]);
    out.reward[lang] = { written: rows.length, paid: paid.length, checked: some.length, noNewInputs: some.length - can.length, wrongInTheBox: a.filter((x) => !x.solved).length, wrongOnNewInputs: b.filter((x) => !x.solved).length, failed: wrong.size }; console.log("reward", lang, JSON.stringify(out.reward[lang]));
  }
  Object.assign(out, judge(cells, tasks, learners)); for (const [l, ts] of Object.entries(out.tests)) for (const t of ts) console.log(`${l}: ${t.what}: ${t.points} points, ${t.tasksUp} up, ${t.tasksDown} down, p = ${t.p}`);
  out.rewardEarned = Object.values(out.reward).every((r) => earned(r.failed, r.checked)); out.verdict = log.device === "cpu" ? "rehearsal" : !out.rewardEarned ? "void: the reward was not earned" : out.pass.tock ? "pass" : "no pass"; console.log(out.verdict);
  if (process.argv.includes("--write")) writeFileSync(join(dir, "results.json"), JSON.stringify(out, null, 1) + "\n");
}
