// The numbers and drawings the film shows, written to src/data.json. Nothing in src/Film.jsx types a number.
//   node data.mjs          from the files in this repo and loop.json
//   node data.mjs --live   reads the loop's record from labs.tickerz.com into loop.json first (one request)
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { answer, PROGRAM } from "../site/scripts/mark.mjs";

const at = (f) => new URL(f, import.meta.url);
const json = (f) => JSON.parse(readFileSync(at(f), "utf8"));
const source = readFileSync(PROGRAM, "utf8");

// Every number the opening passes through is a run of the logo's program with that number in it.
const NAMES = ["DISK", "SOCKET", "PEG", "DEEP"];
const drawn = {};
export function draw(numbers) {
  const key = NAMES.map((n) => numbers[n]).join(" ");
  if (!drawn[key]) {
    let text = source;
    for (const n of NAMES) { const next = text.replace(new RegExp(`^let ${n} = \\d+$`, "m"), `let ${n} = ${numbers[n]}`); assert.match(next, new RegExp(`^let ${n} = ${numbers[n]}$`, "m")); text = next; }
    const { side, cuts } = answer(text, {});
    drawn[key] = { side, ...cuts.mark };
  }
  return key;
}
const home = Object.fromEntries(NAMES.map((n) => [n, Number(source.match(new RegExp(`^let ${n} = (\\d+)$`, "m"))[1])]));

/** The edits: which number, and where it goes. One step a drawing. */
const EDITS = [["PEG", 20], ["PEG", 44], ["PEG", 34], ["DEEP", 34], ["DEEP", 2], ["DEEP", 13], ["SOCKET", 66], ["SOCKET", 48], ["SOCKET", 55]];
const now = { ...home };
const steps = [{ line: null, key: draw(now), numbers: { ...now } }];
for (const [name, to] of EDITS) while (now[name] !== to) {
  now[name] += Math.sign(to - now[name]);
  steps.push({ line: name, key: draw(now), numbers: { ...now }, land: now[name] === to });
}
assert.equal(steps.at(-1).key, steps[0].key, "the opening ends on the real logo");

const { side, cuts } = answer(source, {});
const race = json("../site/src/generated/race.json");
const before = json("../bench/compiler/hand/before.json");

if (process.argv.includes("--live")) {
  const d = await (await fetch("https://labs.tickerz.com/api/runs", { headers: { "user-agent": "tickerz-agent/film" } })).json();
  const { previous, source: next } = d.research.example;
  const at48 = d.research.recent.map((r) => Date.parse(r.at)).sort((a, b) => a - b);
  const gaps = at48.slice(1).map((t, i) => (t - at48[i]) / 60000).sort((a, b) => a - b);
  writeFileSync(at("loop.json"), `${JSON.stringify({ read: new Date().toISOString(), rounds: d.research.count, kept: d.research.adoptions, minutes: Number(gaps[gaps.length >> 1].toFixed(2)), previous, next }, null, 2)}\n`);
}
const loop = json("loop.json");
assert.equal(Math.round(loop.minutes), 2, "the film says a round every two minutes");
// The film says the short program gives the same answers. All 256 inputs say so too.
const body = (src) => src.match(/\{([\s\S]*)\}/)[1].trim();
const run = (src, x) => {
  const consts = [...src.matchAll(/(\w+): u8 = (\d+);/g)].map((m) => `const ${m[1]} = ${m[2]};`).join("");
  const lines = body(src).split("\n").map((l) => l.trim().replace(/^let x = /, "x = ").replace(/\) as u8$/, ") ? 1 : 0"));
  return Function("x", `${consts} ${lines.slice(0, -1).join(" ")} return ${lines.at(-1)};`)(x) & 255;
};
for (let x = 0; x < 256; x++) assert.equal(run(loop.next, x), run(loop.previous, x), `the two programs differ on ${x}`);

const old = before.languages["tock-before"];
writeFileSync(at("src/data.json"), `${JSON.stringify({ home, steps, drawn, side, mark: cuts.mark, race, before: { geomean_us: old.geomean_us }, loop })}\n`);
console.log(`data: ${steps.length} runs of the logo, ${race.tasks.length} tasks, ${loop.rounds} rounds`);
