import assert from "node:assert/strict";
import { test } from "node:test";
import vm from "node:vm";
import { INTERPRETER } from "../compiler/tock.mjs";
import { judge, PROGRAM } from "../judge/judge.mjs";

const interpret = (input) => {
  const context = vm.createContext({ p: PROGRAM, i: JSON.stringify(input) });
  vm.runInContext(INTERPRETER, context);
  return JSON.parse(vm.runInContext("JSON.stringify(run(p, JSON.parse(i)))", context));
};

test("a forecast worked out by hand", () => {
  // The answer is 100 and the series usually changes by 10. Low 90 costs 1, middle 110 costs 5, high 120 costs 2: 8 / 3 / 10.
  // The second says 100 three times and costs nothing.
  assert.deepEqual(interpret({ rows: [[100, 10000, 90, 110, 120, 100, 100, 100]] }), [266666, 0, 1000000]);
});

test("a miss costs at most ten usual changes", () => {
  assert.deepEqual(interpret({ rows: [[1000000, 1000, 0, 0, 0, 0, 0, 0]] }), [10000000, 10000000, 0]);
});

test("counts in the millions and billions are scored, not stopped", () => {
  // Three counts of 0 for an answer of a million cost 15 tenths of it: 1.5 / 3 of a usual change of a million.
  assert.equal(judge([[[1000000, 1000000000, 0, 0, 0, 1000000, 1000000, 1000000]]]).first, 500000);
  assert.equal(judge([[[3000000000, 7000000000000, 0, 0, 0, 0, 0, 0]]]).first, 214285);
});

test("the compiled judge agrees with the interpreter and with decimals, on random forecasts", () => {
  let seed = 7;
  const random = (n) => (seed = (seed * 48271) % 2147483647) % n;
  const row = () => {
    const three = () => [random(400), random(400), random(400)].sort((a, b) => a - b);
    return [random(400), 1000 + random(90000), ...three(), ...three()];
  };
  const series = Array.from({ length: 12 }, (_, i) => Array.from({ length: 3 + i * 4 }, row));
  const got = judge(series);
  const each = series.map((rows) => interpret({ rows }));
  assert.deepEqual([got.first, got.second, got.inside], interpret({ series: each }));
  const error = (r, at) => Math.min(10, [0.1, 0.5, 0.9].reduce((s, q, i) => s + Math.max(q * (r[0] - r[at + i]), (q - 1) * (r[0] - r[at + i])), 0) / 3 / (r[1] / 1000));
  const mean = (xs) => xs.reduce((a, b) => a + b, 0) / xs.length;
  for (const [value, at] of [[got.first, 2], [got.second, 5]]) assert.ok(Math.abs(value / 1e6 - mean(series.map((rows) => mean(rows.map((r) => error(r, at)))))) < 4e-6);
});
