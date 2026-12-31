import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { compile } from "../compiler/tock.mjs";
import { program } from "../../film/make.mjs";
import { FILMS, claims, last, program as launch, record as story, told } from "../../film/launch/program.mjs";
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
  const wide = JSON.parse(readFileSync(new URL("../../film/launch/race.json", import.meta.url), "utf8")), said = claims();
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

const film = (name) => readFileSync(new URL(`../../film/${name}`, import.meta.url), "utf8");
test("the voice in the long film is the script, in order, and every named word lands on a beat", () => {
  const script = JSON.parse(film("speak/script.json")), { lines } = JSON.parse(film("launch/voice.json"));
  assert.deepEqual(lines.map((l) => [l.id, l.who, l.words.map((w) => w[0]).join(" ")]), script.map((l) => [l.id, l.who, l.text]));
  lines.forEach((l, i) => {
    assert.ok(l.at < l.end && (!i || l.at >= lines[i - 1].end), l.id);
    assert.ok(l.words.every(([, from, to], k) => from <= to && from >= l.at && to <= l.end && (!k || from >= l.words[k - 1][1])), l.id);
    if (script[i].on) assert.equal((l.song ? l.song[0][0] : l.words[script[i].on - 1][1]) % 500, 0, l.id);
  });
});

test("the song is the tune it was given: every note on time, every syllable with one", () => {
  const given = JSON.parse(film("speak/script.json")).find((l) => l.notes), sung = JSON.parse(film("launch/voice.json")).lines.find((l) => l.song);
  assert.equal(sung.lyrics.flat().length, sung.song.length);
  assert.equal(sung.lyrics.map((l) => l.join("")).join(" "), given.text);
  let at = sung.song[0][0];
  given.notes.forEach(([high, beats], i) => { assert.deepEqual(sung.song[i], [at, high]); at += beats * 250; });
});

test("the long film stops if its voice says a number the results do not", () => {
  const { text } = launch("talk");
  assert.ok(text.includes(`let WEIGHTS = ${JSON.parse(film("launch/voice.json")).weights}\n`));
  assert.match(compile(film("speak/speak.tock")), /PROGRAM/);
  const wide = JSON.parse(film("launch/race-talk.json")), all = JSON.parse(film("speak/script.json")).map((l) => l.text).join(" ");
  assert.throws(() => told(all, { weights: 82e6, loop: {}, exploit: {}, wide }), /eighty one million/);
  // the talk film says nothing ran faster, and C tied: it stops when either changes
  const loop = JSON.parse(film("launch/loop.json")), as = (lang, rank) => { const w = structuredClone(wide); w.ranks.time.order.find((o) => o.lang === lang).rank = rank; return w; };
  assert.equal(claims(wide, loop, "talk").say("rust")[0], "54%");
  assert.throws(() => claims(as("c", 2), loop, "talk"), /C tied/);
  assert.throws(() => claims(as("zig", 1), loop, "talk"), /nothing is faster/);
});

test("the talk film's program compiles, and its scenes follow the script", () => {
  const { text } = launch("talk"), ids = JSON.parse(film("speak/script.json")).map((l) => `S_${l.id.toUpperCase()}`), source = film("launch/talk.tock");
  assert.match(compile(text), /PROGRAM/);
  const parts = [...source.slice(source.indexOf("fn scenes("), source.indexOf("let C = [W[0]")).matchAll(/if t >= (S_[A-Z0-9]+)\[0\]/g)].map((m) => ids.indexOf(m[1]));
  assert.ok(parts.length > 8 && parts.every((p, i) => p >= 0 && (!i || p > parts[i - 1])));
  // nothing in the scenes names a line the script does not have
  for (const [name] of source.matchAll(/\bS_[A-Z0-9]+/g)) assert.ok(ids.includes(name), name);
});

for (const film of FILMS.filter((f) => f !== "talk")) test(`the ${film} film's program compiles, and its parts are in order`, () => {
  const { text } = launch(film), source = readFileSync(new URL(`../../film/launch/${film}.tock`, import.meta.url), "utf8");
  assert.match(compile(text), /PROGRAM/);
  const times = [...source.slice(0, source.indexOf("let LAST")).matchAll(/^let [A-Z0-9]+ = (\d+)$/gm)].map((m) => +m[1]);
  assert.ok(times.length > 5 && times.every((t, i) => !i || t > times[i - 1]) && times.at(-1) < last(film));
});
