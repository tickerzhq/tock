// The numbers and drawings the film shows, written to src/data.json. Nothing in src/Film.jsx types a number.
//   node data.mjs          from the files in this repo and loop.json
//   node data.mjs --live   reads the loop's record from labs.tickerz.com into loop.json first (one request)
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { draw, redraws } from "../site/scripts/mark.mjs";
import { initSync, plain } from "../site/src/wasm/tock_wasm.js";

const at = (f) => new URL(f, import.meta.url);
const json = (f) => JSON.parse(readFileSync(at(f), "utf8"));
const { drawn, steps } = redraws();
const { side, cuts } = draw();
const race = json("../site/src/generated/race.json");
const before = json("../bench/compiler/hand/before.json");

if (process.argv.includes("--live")) {
  const d = await (await fetch("https://labs.tickerz.com/api/runs", { headers: { "user-agent": "tickerz-agent/film" } })).json();
  const { previous, source: next } = d.research.example;
  const at48 = d.research.recent.map((r) => Date.parse(r.at)).sort((a, b) => a - b);
  const gaps = at48.slice(1).map((t, i) => (t - at48[i]) / 60000).sort((a, b) => a - b);
  writeFileSync(at("loop.json"), `${JSON.stringify({ read: new Date().toISOString(), rounds: d.research.count, kept: d.research.adoptions, minutes: Number(gaps[gaps.length >> 1].toFixed(2)), previous, next }, null, 2)}\n`);
}
// The loop's record keeps each program as it was written. The film shows them in the language's words, through the compiler's own rewrite.
initSync({ module: readFileSync(at("../site/public/tock.wasm")) });
const words = (src) => {
  const r = JSON.parse(plain(src));
  assert.ok(r.ok, r.error);
  return r.plain;
};
const loop = json("loop.json");
Object.assign(loop, { previous: words(loop.previous), next: words(loop.next) });
writeFileSync(at("loop.json"), `${JSON.stringify(loop, null, 2)}\n`);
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
writeFileSync(at("src/data.json"), `${JSON.stringify({ steps, drawn, side, mark: cuts.mark, race, before: { geomean_us: old.geomean_us }, loop })}\n`);
console.log(`data: ${steps.length} runs of the logo, ${race.tasks.length} tasks, ${loop.rounds} rounds`);
