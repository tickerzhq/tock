#!/usr/bin/env node
// The round of the live loop that the film shows, made again from its seed with the loop's own code (labs/engine):
// what each partner says and hears as it practises, and what a stranger makes of it after 0 to 4 examples.
//   node film/round.mjs          checks that round.json is what the code makes, and that it matches the loop's record
//   node film/round.mjs --write  writes round.json again
import { readFileSync, writeFileSync } from "node:fs";
import { train, encode, decode, TEST, TRAIN } from "../labs/engine/signals.ts";
import { neural } from "../labs/engine/neural.ts";
import { shuffledTraining, learnTranslation, selectMessages } from "../labs/engine/translate.ts";
const FILE = new URL("round.json", import.meta.url);
export const saved = JSON.parse(readFileSync(FILE, "utf8"));

export function round({ seed, at, count, record }) {
  const say = (net) => TEST.map((x) => [encode(net.sender, x), decode(net.receiver, encode(net.sender, x))]);
  const learn = [0, 1, 2, 3].map((practice) => say(train(2 * seed, practice)));
  const a = train(2 * seed), b = train(2 * seed + 1), pool = shuffledTraining(TRAIN, seed);
  // An example is one thing said both ways. The four are picked from the first pair's signals alone.
  const examples = selectMessages(pool.map((x) => encode(a.sender, x)), 4).map((i) => pool[i]);
  const taught = Array.from({ length: 5 }, (_, n) => {
    const turn = n ? learnTranslation(examples.slice(0, n).map((x) => [encode(a.sender, x), encode(b.sender, x)])) : (x) => x;
    return TEST.map((x) => decode(b.receiver, turn(encode(a.sender, x))));
  });
  return { seed, at, count, record, test: TEST, learn, examples, taught };
}
export const record = (seed) => neural(seed);

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const made = round(saved), text = JSON.stringify(made) + "\n", right = (xs) => xs.filter((x, i) => x === made.test[i]).length;
  if (JSON.stringify(record(saved.seed)) !== JSON.stringify(saved.record)) throw new Error("the round does not match the loop's record");
  if (process.argv.includes("--write")) writeFileSync(FILE, text);
  else if (text !== readFileSync(FILE, "utf8")) throw new Error("round.json is not what the code makes");
  console.log(`partners by practice: ${made.learn.map((l) => right(l.map((x) => x[1]))).join(" ")}. A stranger by examples: ${made.taught.map(right).join(" ")}.`);
}
