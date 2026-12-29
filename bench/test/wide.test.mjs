import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { TASKS } from "../compiler/hand/tasks.mjs";
import { code, LANGUAGES } from "../compiler/hand/wide/langs.mjs";
import { CATEGORIES, ranks } from "../compiler/hand/wide/ranks.mjs";
import { FACTS, TOCK, tock } from "../compiler/hand/wide/safety.mjs";
import { given, plain, PLAIN, TYPED, value } from "../compiler/hand/wide/schema.mjs";
import { filled, report } from "../compiler/hand/wide/tables.mjs";
import { hidden, same, tokens } from "../solve/lib.mjs";

const at = (p) => fileURLToPath(new URL(`../compiler/hand/${p}`, import.meta.url)), json = (p) => JSON.parse(readFileSync(at(`wide/${p}`), "utf8")), page = readFileSync(at("wide/README.md"), "utf8");
const w = json("wide.json"), warm = json("warm.json"), safety = json("safety.json"), lean = json("lean.json"), fresh = json("../fresh/results.json"), ids = TASKS.map((t) => t.id), langs = Object.keys(LANGUAGES);

test("every language did every task, and every number is there", () => {
  assert.deepEqual(Object.keys(w.languages), langs); assert.deepEqual(Object.keys(w.tasks), ids);
  for (const id of ids) for (const l of langs) {
    const x = w.tasks[id][l]; for (const f of ["us", "low", "high", "start_ms", "memory_kb", "program_bytes", "tokens", "lines"]) assert.ok(x[f] > 0, `${id} ${l} ${f}`);
    assert.ok(x.low <= x.us && x.us <= x.high, `${id} ${l}`); assert.equal(x.build_ms !== undefined, "build" in LANGUAGES[l], `${id} ${l} build`); // asked by name: how Kotlin builds is read from its folder
  }
  for (const t of TASKS) assert.equal(w.method.inputs[t.id], hidden(t).length);
});
test("the places are the ones the numbers give", () => {
  assert.deepEqual(w.ranks, ranks(w));
  for (const [c, r] of Object.entries(w.ranks)) { assert.equal(r.tock, 1 + r.order.filter((o) => o.value < r.order.find((x) => x.lang === "tock").value).length, c); for (const id of ids) assert.equal(r.tock_first_on.includes(id), r.tasks[id].best.includes("tock"), `${c} ${id}`); }
  // A made-up run: the places follow the numbers, and equal numbers share a place.
  const small = { languages: { tock: { runtime_bytes: 0 }, a: { runtime_bytes: 5 }, b: { runtime_bytes: 0 } }, tasks: { t: { tock: 2, a: 1, b: 2 } } }; small.tasks.t = Object.fromEntries(Object.entries(small.tasks.t).map(([l, n]) => [l, { us: n, low: n, high: n, start_ms: n, memory_kb: n, ...(l === "b" ? {} : { build_ms: n }), program_bytes: n, tokens: n, lines: n }]));
  const r = ranks(small); assert.equal(r.time.tock, 2); assert.deepEqual(r.time.order.map((o) => o.rank), [1, 2, 2]); assert.equal(r.build.languages, 2); assert.equal(r.shipped.tock, 1); assert.deepEqual(r.shipped.tock_first_on, ["t"]); assert.deepEqual(r.time.tock_first_on, []);
});
test("the README says what the files say", () => {
  assert.equal(filled(page, report(w, warm, safety, lean, fresh)), page); for (const [c, r] of Object.entries(w.ranks)) assert.ok(page.includes(` ${r.tock} of ${r.languages}.**`), c); assert.equal(Object.keys(CATEGORIES).length, 8);
  assert.ok(!/[\u2013\u2014]/.test(page)); for (const l of langs) assert.ok(page.includes(`| ${w.languages[l].name} |`), l);
});
test("the lengths are those of the programs, without comments", () => {
  for (const id of ids) for (const l of langs) {
    const src = code(id, LANGUAGES[l].ext), more = src.includes('"table.h"') ? code("table", "h") : ""; assert.equal(w.tasks[id][l].tokens, tokens(src + more), `${id} ${l}`);
    assert.ok(!/^\s*(\/\/|--|\/\*|\(\*)|\/\*\s|^\s*#(?!\[|include|pragma|define|ifndef|endif|undef)/m.test(src), `${id} ${l} has a comment`);
  }
  assert.equal(readdirSync(at("programs")).length, ids.length * new Set(langs.map((l) => LANGUAGES[l].ext)).size + 1);
});
test("an input written as lines is the input, and an answer comes back from its lines", () => {
  for (const t of TASKS) for (const [x, want] of hidden(t)) for (const typed of [true, false]) { const ls = given(t.id, typed, x).map(String), i = { i: 0 }; value((typed ? TYPED : PLAIN)[t.id][0], ls, i); assert.equal(i.i, ls.length, t.id); }
  assert.ok(same(plain("bowling", true, value(TYPED.bowling[1], ["2", "7", "9"], { i: 0 })), [7, 9]));
});
test("tock does what the safety table says, program by program", () => {
  const dir = mkdtempSync(join(tmpdir(), "wide-")); try { for (const t of tock(dir)) assert.ok(t.right, `${t.program} ${JSON.stringify(t.input)}: ${t.got}`); } finally { rmSync(dir, { recursive: true, force: true }); }
  assert.deepEqual(safety.shown.map(({ program, input, want }) => ({ program, input, want })), TOCK.map(({ program, input, want }) => ({ program, input, want })));
  assert.deepEqual(Object.keys(safety.languages), langs.filter((l) => l !== "tock")); for (const [l, f] of Object.entries(FACTS)) for (const k of ["memory", "overflow", "before"]) { assert.deepEqual(safety.languages[l][k], f[k]); assert.match(f[k][1], /^https:\/\/|^blood guide /); }
  // What the makers say about a number that gets too large is what happened here.
  for (const [l, f] of Object.entries(safety.languages)) { const says = f.overflow[0]; assert.equal(f.plus_one === "the program stopped", says.startsWith("stops"), l); if (says.startsWith("cannot")) assert.equal(f.plus_one, "9223372036854775808", l); if (says.startsWith("starts again")) assert.match(f.plus_one, /^-\d+$/, l); }
});
