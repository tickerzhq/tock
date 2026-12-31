import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { compile } from "../compiler/tock.mjs";
import { program } from "../../film/make.mjs";
import { record, round, saved } from "../../film/round.mjs";

const right = (xs) => xs.filter((x, i) => x === saved.test[i]).length;

test("the round in the film is the loop's own record, made again from its seed", () => {
  assert.deepEqual(record(saved.seed), saved.record);
  assert.deepEqual(JSON.parse(JSON.stringify(round(saved))), saved);
  assert.deepEqual(saved.learn.map((l) => right(l.map((x) => x[1]))), [0, 14, 40, 64]);
  assert.deepEqual(saved.taught.map(right), [0, 0, 0, 6, 64]);
});

test("the home page opens on the same round and the same thing", () => {
  const page = readFileSync(new URL("../../site/src/lib/teach.ts", import.meta.url), "utf8"), film = program();
  assert.match(page, new RegExp(`ROUND = ${saved.seed}, THING = ${film.shown};`));
  assert.ok(film.marks <= saved.count && film.marks > saved.count - 100);
});

test("the film's program compiles", () => assert.match(compile(program().text), /PROGRAM/));
