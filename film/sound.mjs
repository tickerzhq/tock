// The soundtrack, written in code: struck wood, no samples and no license. It reads the picture's clock (src/timing.js),
// so a sound lands on its frame. Writes out/sound.wav at -14 LUFS, the level phones and X play at.
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { lanes, scenes, steps, total } from "./src/timing.js";

const RATE = 48000, N = Math.round(total * RATE);
const left = new Float32Array(N), right = new Float32Array(N);
let seed = 89;
const noise = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 1073741824) - 1;

/** One struck block of wood: three modes that die fast, and the click of the stick. */
function tock(at, hz, gain = 0.5, pan = 0, ring = 1) {
  const from = Math.round(at * RATE), [l, r] = [Math.cos((pan + 1) * Math.PI / 4), Math.sin((pan + 1) * Math.PI / 4)];
  for (let i = 0; i < RATE * 0.5 && from + i < N; i++) {
    const t = i / RATE, w = 2 * Math.PI * hz * t;
    const v = gain * (Math.sin(w) * Math.exp(-t * 26 / ring) + 0.45 * Math.sin(w * 2.76) * Math.exp(-t * 48 / ring) + 0.2 * Math.sin(w * 5.4) * Math.exp(-t * 95) + 0.35 * noise() * Math.exp(-t * 700));
    left[from + i] += v * l; right[from + i] += v * r;
  }
}
/** A low drum for a cut. */
function thud(at, gain = 0.8) {
  const from = Math.round(at * RATE);
  for (let i = 0; i < RATE * 0.9 && from + i < N; i++) {
    const t = i / RATE, v = gain * Math.sin(2 * Math.PI * (48 * t + 5 * (1 - Math.exp(-t * 28)))) * Math.exp(-t * 6);
    left[from + i] += v; right[from + i] += v;
  }
}
// The bench is tuned to the logo: 89, 55, 34, 21 and 13, up eight times.
const BENCH = { DISK: 89 * 8, SOCKET: 55 * 8, PEG: 34 * 16, DEEP: 13 * 32 };

for (const { at } of Object.values(scenes)) thud(at + (at === 0 ? 0.02 : 0), at === 0 ? 0.5 : 0.75);
// Each number the opening passes is a light tap, rising with the number. Where it lands is a full strike.
steps.forEach((s, i) => { if (i) tock(s.at, BENCH[s.line] * (0.7 + s.numbers[s.line] / 90), s.land ? 0.75 : 0.16, s.line === "PEG" ? -0.2 : s.line === "DEEP" ? 0.25 : 0, s.land ? 1.7 : 0.6); });
const { name, race, loop, end } = scenes;
tock(name.at + 0.02, 440, 0.8, 0, 2.2); tock(name.at + 0.5, 660, 0.45, 0, 1.8);
// The race: a clock that ticks until the last lane is home, and a strike for each language that finishes.
const home = Math.max(...lanes.map((l) => l.finish));
for (let t = race.at + race.go; t < home; t += 0.17) tock(t, 1180, 0.1, 0.4, 0.5);
lanes.forEach((l, i) => tock(l.finish, 660 * 2 ** (-[0, 3, 5, 7, 12][i] / 12), l.id === "tock" ? 0.95 : 0.6, -0.4 + i * 0.2, 1.8));
for (let i = 0; i < 26; i++) tock(race.at + race.work + 0.35 + 1.2 * (1 - (1 - i / 26) ** 1.8), 420 + i * 22, 0.14 + i * 0.012, 0.3 * Math.sin(i), 0.7);
tock(race.at + race.done, 880, 0.95, 0, 2.4); tock(race.at + race.done + 0.12, 1320, 0.4, 0.2, 2);
tock(race.at + race.ahead, 330, 0.6, -0.2, 1.8);
tock(loop.at + loop.swap, 330, 0.7, -0.3, 1.6); tock(loop.at + loop.swap + 0.2, 495, 0.7, 0.3, 1.6);
for (let i = 0; i < 40; i++) tock(loop.at + loop.count + 1.6 * (1 - Math.sqrt(1 - i / 40)), 760 + 9 * i, 0.12, 0.4 * Math.sin(i * 1.7), 0.5);
tock(loop.at + loop.count + 1.6, 1100, 0.6, 0, 2);
tock(end.at + 0.02, 440, 0.9, 0, 2.4); tock(end.at + 0.6, 660, 0.6, 0.1, 2.2); tock(end.at + 1.1, 880, 0.35, -0.1, 2.2);

// A small room: a few short echoes on the other side.
for (const [ms, g] of [[31, 0.22], [53, 0.16], [97, 0.1], [173, 0.06]]) {
  const d = Math.round((ms / 1000) * RATE);
  for (let i = N - 1; i >= d; i--) { const l = left[i - d]; left[i] += g * right[i - d]; right[i] += g * l; }
}
const wav = Buffer.alloc(44 + N * 4);
wav.write("RIFF", 0); wav.writeUInt32LE(36 + N * 4, 4); wav.write("WAVEfmt ", 8); wav.writeUInt32LE(16, 16); wav.writeUInt16LE(1, 20); wav.writeUInt16LE(2, 22);
wav.writeUInt32LE(RATE, 24); wav.writeUInt32LE(RATE * 4, 28); wav.writeUInt16LE(4, 32); wav.writeUInt16LE(16, 34); wav.write("data", 36); wav.writeUInt32LE(N * 4, 40);
for (let i = 0; i < N; i++) { const s = (v) => Math.round(32000 * Math.tanh(v * 0.8)); wav.writeInt16LE(s(left[i]), 44 + i * 4); wav.writeInt16LE(s(right[i]), 46 + i * 4); }
const out = (f) => fileURLToPath(new URL(`out/${f}`, import.meta.url));
mkdirSync(out(""), { recursive: true });
writeFileSync(out("raw.wav"), wav);
execFileSync("ffmpeg", ["-y", "-v", "error", "-i", out("raw.wav"), "-af", "loudnorm=I=-14:TP=-1.5:LRA=11", "-ar", String(RATE), out("sound.wav")]);
console.log("out/sound.wav");
