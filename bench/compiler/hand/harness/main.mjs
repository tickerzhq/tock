// Runs one program on many inputs: main <inputs.json> <repeats>, writes out.json. Making the inputs is not timed. A fifth of the repeats run first, untimed.
import { readFileSync, writeFileSync } from "node:fs";
import { solve } from "./prog.mjs";
const text = readFileSync(process.argv[2], "utf8"), reps = Number(process.argv[3]), warm = Math.floor(reps / 5), rows = JSON.parse(text).map((x) => solve(x));
let ns = 0n;
export let sink;
for (let k = 0; k < reps + warm; k++) {
  const xs = JSON.parse(text), t = process.hrtime.bigint();
  for (const x of xs) sink = solve(x);
  if (k >= warm) ns += process.hrtime.bigint() - t;
}
writeFileSync("out.json", JSON.stringify({ ns: Number(ns), rows }));
