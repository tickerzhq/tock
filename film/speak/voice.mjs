#!/usr/bin/env node
// Puts the spoken lines one after another, each moved so that its chosen word lands on a beat, and measures how loud they are.
//   node film/speak/voice.mjs lines.json out/ weights.txt    lines.json has each line's sounds and words, out/ has what speak.tock said
// Writes ../launch/voice.json, which the film's mouth and cuts are read from, and ../out/voice.raw, the voice itself: 24,000 whole numbers a second.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const HERE = new URL("./", import.meta.url).pathname, [, , timing, said, sizes] = process.argv, BEAT = 500, RATE = 24, LOOK = 20;
const script = JSON.parse(readFileSync(join(HERE, "script.json"), "utf8")), lines = JSON.parse(readFileSync(timing, "utf8"));
let end = 0;
const placed = script.map(({ id, who, gap, on, notes, lyrics }, n) => {
  const line = lines[n]; if (line.id !== id) throw new Error(`${timing} is not made from this script: ${line.id} where ${id} should be`);
  // a song lands with its first note, anything else with the word the script names
  const note = line.song.findIndex((v, i) => i % 4 === 3 && v), sung = line.song.filter((_, i) => i % 4 === 0 && i < note - 3).reduce((x, y) => x + y, 0) * 25;
  const start = n ? end + script[n - 1].gap : line.at, word = line.song.length ? sung : on ? line.words[on - 1][1] - line.at : 0, at = on ? Math.ceil((start + word) / BEAT) * BEAT - word : start;
  end = at + line.ms;
  // when each note starts, and how high it is
  const tune = notes?.map(([high], k) => { const i = line.song.reduce((all, v, i) => (i % 4 === 3 && v ? [...all, i - 3] : all), [])[k]; return [at + line.song.filter((_, j) => j % 4 === 0 && j < i).reduce((x, y) => x + y, 0) * 25, high]; });
  return { id, who, at, end, ...(tune ? { song: tune, lyrics } : {}), words: line.words.map(([text, from, to]) => [text, from - line.at + at, to - line.at + at]) };
});
const voice = new Float64Array((end + 1000) * RATE);
for (const { id, at } of placed) {
  const file = readFileSync(join(said, `${id}.pcm`)), list = new BigInt64Array(file.buffer.slice(file.byteOffset, file.byteOffset + file.length));
  // every line equally loud, by the average strength of the parts that are not silence
  const x = Float64Array.from(list, (v) => Number(v) / 2 ** 24), loud = x.filter((v) => Math.abs(v) > 0.01), level = 0.11 / Math.sqrt(loud.reduce((a, v) => a + v * v, 0) / loud.length);
  x.forEach((v, i) => { voice[at * RATE + i] += v * level; });
}
const strength = Array.from({ length: Math.ceil(voice.length / RATE / LOOK) }, (_, k) => { const from = (k * LOOK - LOOK / 2) * RATE; let sum = 0; for (let i = 0; i < 2 * LOOK * RATE; i++) sum += (voice[from + i] ?? 0) ** 2; return Math.sqrt(sum / (2 * LOOK * RATE)); });
const top = [...strength].sort((a, b) => a - b)[Math.floor(strength.length * 0.985)], loud = strength.map((v) => { const n = Math.min(90, Math.round((90 * v) / top)); return String.fromCharCode(n < 51 ? n + 40 : n + 41); }).join("");
// The network's own numbers, without the tables that say whose voice it is or how a wave is put together.
const weights = readFileSync(sizes, "utf8").trim().split("\n").map((l) => l.split(" ")).filter(([name]) => !/^(voice\.|cos|sin|seam|back)/.test(name)).reduce((n, l) => n + Number(l[2]), 0);
writeFileSync(join(HERE, "../launch/voice.json"), `{"weights":${weights},"lines":[\n${placed.map((l) => JSON.stringify(l)).join(",\n")}\n],"loud":${JSON.stringify(loud)}}\n`);
mkdirSync(join(HERE, "../out"), { recursive: true });
writeFileSync(join(HERE, "../out/voice.raw"), Buffer.from(Int16Array.from(voice, (v) => Math.round(Math.max(-1, Math.min(1, v)) * 32000)).buffer));
console.log(`${placed.length} lines, ${(end / 1000).toFixed(1)} s`);
