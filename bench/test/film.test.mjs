import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { compile } from "../compiler/tock.mjs";
import { program } from "../../film/make.mjs";
import { claims, program as launch } from "../../film/launch/program.mjs";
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

test("the launch film says only what the results say", () => {
  const wide = JSON.parse(readFileSync(new URL("../compiler/hand/wide/wide.json", import.meta.url), "utf8")), said = claims();
  assert.deepEqual([said.say("rust")[0], said.say("blood")[0], said.fewer], ["23%", "6%", "30%"]);
  assert.deepEqual(launch().quick.map((q) => q.slice(0, 3).join(" ")), ["14% FASTER THAN C++", "45% FASTER THAN KOTLIN", "1.5× AS FAST AS JAVA", "2.1× AS FAST AS GO", "3.7× AS FAST AS SWIFT", "16× AS FAST AS RUBY", "19× AS FAST AS PYTHON"]);
  // a slower tock is a claim that no longer holds
  const slow = structuredClone(wide); slow.ranks.time.order.find((o) => o.lang === "tock").rank = 4;
  assert.throws(() => claims(slow), /3rd of 23/);
});

test("the launch film's program compiles", () => assert.match(compile(launch().text), /PROGRAM/));
