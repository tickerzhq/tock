import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { compile } from "../compiler/tock.mjs";
import { program } from "../../film/make.mjs";
import { FILMS, claims, last, program as launch, record as story } from "../../film/launch/program.mjs";
import { held } from "../nested/world.mjs";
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

test("the numbers film says only what the results say", () => {
  const wide = JSON.parse(readFileSync(new URL("../compiler/hand/wide/wide.json", import.meta.url), "utf8")), said = claims();
  assert.deepEqual([said.say("rust")[0], said.say("blood")[0], said.fewer], ["23%", "6%", "30%"]);
  assert.match(launch("numbers").text, /let TIMES = 19\n/);
  // a slower tock is a claim that no longer holds
  const slow = structuredClone(wide); slow.ranks.time.order.find((o) => o.lang === "tock").rank = 4;
  assert.throws(() => claims(slow), /3rd of 23/);
});

test("the evolution film tells the kept record", () => {
  const it = story();
  assert.deepEqual([it.SOLVED, it.SIZES, it.QUICKER], [[46, 48, 128, 128], [269, 152, 134, 123], 325]);
  // what the film says the signs mean is what the graders ran: question 5 of bench/wordless and question 9 of bench/nested
  assert.deepEqual(held[8], [["pick", "big", [["rep", 2, ["dbl"]]], ["neg"]]]);
  assert.equal(String.fromCodePoint(...it.SHORTONE.map((c) => c + 0x2800)), "⡠⠘⠯");
  assert.equal(it.LONGONE.length, it.LONGSAYS.length);
  // every program shown is the same one, and each version of it is no longer than the one before
  assert.ok(it.VERSIONS.every((v, i) => !i || v.length <= it.VERSIONS[i - 1].length));
});

for (const film of FILMS) test(`the ${film} film's program compiles, and its parts are in order`, () => {
  const { text } = launch(film), source = readFileSync(new URL(`../../film/launch/${film}.tock`, import.meta.url), "utf8");
  assert.match(compile(text), /PROGRAM/);
  const times = [...source.slice(0, source.indexOf("let LAST")).matchAll(/^let [A-Z0-9]+ = (\d+)$/gm)].map((m) => +m[1]);
  assert.ok(times.length > 5 && times.every((t, i) => !i || t > times[i - 1]) && times.at(-1) < last(film));
});
