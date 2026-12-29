// The order of the languages in every category, worked out from wide.json and nothing else.
//   node bench/compiler/hand/wide/ranks.mjs   prints them and what no language beats tock in
import { readFileSync } from "node:fs";
const geo = (xs) => Math.exp(xs.reduce((s, x) => s + Math.log(x), 0) / xs.length), mid = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1], r4 = (x) => +x.toPrecision(4);
/** Smaller is better in all of them. tock_even_on: tasks it is first on, but the low of another language is not above its high. `of` gives one number for a language, or null when the category does not apply to it. */
export const CATEGORIES = {
  time: { what: "microseconds an input, geometric mean of the tasks", field: "us", mean: geo },
  start: { what: "milliseconds for a process that answers one input, geometric mean", field: "start_ms", mean: geo },
  memory: { what: "peak resident memory of that process in KB, geometric mean", field: "memory_kb", mean: geo },
  build: { what: "milliseconds to build one program from clean, median", field: "build_ms", mean: mid },
  program: { what: "bytes of the program itself, median: stripped, without a runtime it needs", field: "program_bytes", mean: mid },
  shipped: { what: "bytes of the program and of the runtime it needs, median", field: "program_bytes", mean: mid, plus: "runtime_bytes" },
  tokens: { what: "o200k tokens of the source, sum of the tasks", field: "tokens", mean: (xs) => xs.reduce((a, b) => a + b, 0) },
  lines: { what: "lines of the source, sum of the tasks", field: "lines", mean: (xs) => xs.reduce((a, b) => a + b, 0) },
};
const order = (rows) => { rows.sort((a, b) => a.value - b.value); for (const r of rows) r.rank = 1 + rows.filter((x) => x.value < r.value).length; return rows; };
export function ranks(w) {
  const langs = Object.keys(w.languages), ids = Object.keys(w.tasks), out = {};
  for (const [c, { what, field, mean, plus }] of Object.entries(CATEGORIES)) {
    const has = langs.filter((l) => ids.every((id) => w.tasks[id][l][field] !== undefined));
    const all = order(has.map((l) => ({ lang: l, value: r4(mean(ids.map((id) => w.tasks[id][l][field])) + (plus ? w.languages[l][plus] : 0)) })));
    const even = (id) => field === "us" && langs.some((l) => l !== "tock" && w.tasks[id][l].low <= w.tasks[id].tock.high);
    const tasks = Object.fromEntries(ids.map((id) => { const rows = order(has.map((l) => ({ lang: l, value: w.tasks[id][l][field] + (plus ? w.languages[l][plus] : 0) }))); return [id, { rank: rows.find((r) => r.lang === "tock").rank, best: rows.filter((r) => r.rank === 1).map((r) => r.lang) }]; }));
    out[c] = { what, languages: all.length, order: all, tock: all.find((r) => r.lang === "tock").rank, tock_first_on: ids.filter((id) => tasks[id].rank === 1), tock_even_on: ids.filter((id) => tasks[id].rank === 1 && even(id)), tasks };
  }
  return out;
}
if (process.argv[1] === new URL(import.meta.url).pathname) {
  const w = JSON.parse(readFileSync(new URL("wide.json", import.meta.url), "utf8")), r = ranks(w);
  for (const [c, x] of Object.entries(r)) { console.log(`\n${c}: ${x.what}\n  tock is ${x.tock} of ${x.languages}; no language beats it on ${x.tock_first_on.length} of ${Object.keys(x.tasks).length} tasks${x.tock_first_on.length ? ` (${x.tock_first_on.join(", ")})` : ""}`); for (const o of x.order) console.log(`  ${String(o.rank).padStart(2)} ${w.languages[o.lang].name.padEnd(20)} ${o.value}`); }
}
