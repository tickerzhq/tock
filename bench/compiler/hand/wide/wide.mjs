#!/usr/bin/env node
// The same algorithm written by hand in every language here, on every hidden input of the 14 tasks, measured in more ways than time (README.md here).
//   node bench/compiler/hand/wide/wide.mjs all             everything below in one go, then wide.json. Stopped half way, it goes on where it was
//   node bench/compiler/hand/wide/wide.mjs check [lang..]  builds every program and holds it to every hidden input
//   node bench/compiler/hand/wide/wide.mjs warm            the languages that make machine code while they run, with more and more untimed repeats: warm.json
//   node bench/compiler/hand/wide/wide.mjs lean            C, C++, Zig and Rust again with the flags that make them start fastest and take least, beside tock: lean.json
//   node bench/compiler/hand/wide/wide.mjs readme          the numbers in README.md, made again from wide.json, warm.json and safety.json. `all` ends with this too
// ROUNDS and RUNS change the length of a run. FRESH=1 forgets what was built and measured before. Built programs are kept in target/wide and used again while
// their source, harness, tools and flags are the same, so after a change to tock's compiler only tock is built again. The timing starts over when any program changed.
import { existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpus, loadavg, totalmem } from "node:os";
import { join, resolve } from "node:path";
import { hidden, same, tokens } from "../../../solve/lib.mjs";
import { TASKS } from "../tasks.mjs";
import { given, plain, PLAIN, TYPED, value } from "./schema.mjs";
import { code, LANGUAGES } from "./langs.mjs";
import { ranks } from "./ranks.mjs";
import { filled, report } from "./tables.mjs";
const HERE = new URL("./", import.meta.url).pathname, WORK = resolve(process.env.WIDE ?? join(HERE, "../../../../target/wide")), ROUNDS = +(process.env.ROUNDS ?? 1), RUNS = +(process.env.RUNS ?? 3), WAIT = +(process.env.WAIT ?? 120), STARTS = +(process.env.STARTS ?? 10);
const REPS = 1000, WARM = 200, JIT_WARM = +(process.env.JIT_WARM ?? 20000);
const [cmd = "", ...only] = process.argv.slice(2), IDS = TASKS.map((t) => t.id), sleep = (ms) => new Promise((ok) => setTimeout(ok, ms));
const LANGS = Object.keys(LANGUAGES).filter((l) => !only.length || only.includes(l)), sha = (...xs) => createHash("sha256").update(xs.join("\0")).digest("hex").slice(0, 16);
const load = (f, or) => (existsSync(f) ? JSON.parse(readFileSync(f, "utf8")) : or), save = (f, v) => writeFileSync(f, JSON.stringify(v, null, 1) + "\n");
const typed = (L) => ["zig", "rs", "go.txt", "blood", "c", "cpp", "swift", "nim", "ml", "hs", "mojo", "java", "kt", "cs", "jl"].includes(L.ext), env = (L) => ({ ...process.env, ...L.env });
const n4 = (x) => +x.toFixed(4), mid = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1];
const versions = {};
/** Waits for a quiet machine, WAIT seconds at most, and says how quiet it was. */
async function quiet() { for (let w = 0; loadavg()[0] >= 1 && w < WAIT; w += 5) await sleep(5000); return n4(loadavg()[0]); }

/** How long a program is to write: counted from the source every time, never kept with the build. */
function length(p) { const id = p.task, ext = LANGUAGES[p.lang].ext; const src = code(id, ext), more = /"table\.h"/.test(src) ? code("table", "h") : ""; p.tokens = tokens(src + more); p.lines = (src + more).split("\n").filter((l) => l.trim()).length; if (more) p.without = tokens(src); return p; }
/** Builds one program unless the same one is there, and holds it to every hidden input. */
async function make(t, lang) {
  const L = LANGUAGES[lang], d = join(WORK, "build", `${t.id}-${lang}`), was = join(d, "made.json"), tmp = `${d}.new`, h = hidden(t);
  versions[lang] ??= L.version() ?? `compile.mjs, types.mjs, rt.rs, bare.rs and bare.ld with sha256 ${sha(...["compile.mjs", "types.mjs", "rt.rs", "bare.rs", "bare.ld"].map((f) => readFileSync(join(HERE, "../..", f), "utf8"))).slice(0, 12)}`;
  rmSync(tmp, { recursive: true, force: true }); mkdirSync(tmp, { recursive: true });
  const ms = (await L.put(t.id, tmp)) ?? 0, made = execFileSync("sh", ["-c", "find . -type f | sort | xargs cat"], { cwd: tmp, encoding: "utf8" }).replace(/^\/\/ \/.* \d+$/m, "");
  const key = sha(versions[lang], made, JSON.stringify([L.build ?? null, L.run]), JSON.stringify(h)), old = load(was);
  if (old?.key === key) { rmSync(tmp, { recursive: true, force: true }); return length(old); }
  rmSync(d, { recursive: true, force: true }); execFileSync("mv", [tmp, d]);
  const p = { key, task: t.id, lang, inputs: h.length };
  if (L.build) { const s = performance.now(); for (const [c, ...a] of L.build) { const r = spawnSync(c, a, { cwd: d, encoding: "utf8", env: env(L) }); if (r.status !== 0) throw new Error(`${t.id} in ${L.name} does not build (${d}): ${r.error?.message ?? ""} ${r.stdout}${r.stderr}`.slice(0, 6000)); } p.build_ms = Math.round(ms + performance.now() - s); }
  const input = (rows) => (L.json ? JSON.stringify(rows) : [rows.length, ...rows.flatMap((x) => given(t.id, typed(L), x)), ""].join("\n"));
  writeFileSync(join(d, "in.txt"), input(h.map((x) => x[0]))); writeFileSync(join(d, "one.txt"), input([h[0][0]]));
  const { rows } = once(p, "in.txt", 1, 1), wrong = rows.length === h.length ? h.findIndex(([, want], i) => !same(rows[i], want)) : 0;
  if (wrong >= 0) throw new Error(`${t.id} in ${L.name} is wrong on ${JSON.stringify(h[wrong][0])}: ${JSON.stringify(rows[wrong])}, not ${JSON.stringify(h[wrong][1])}`);
  Object.assign(p, L.ship(d, WORK)); length(p);
  save(was, p); return p;
}
/** Runs a program on a file of inputs: the nanoseconds it counted, and the answers when they are asked for. */
function once(p, file, reps, warm, rows = true) {
  const L = LANGUAGES[p.lang], d = join(WORK, "build", `${p.task}-${p.lang}`), outs = ["rows.txt", "ns.txt", "out.json"].map((f) => join(d, f)); for (const f of outs) rmSync(f, { force: true });
  const r = spawnSync(L.run[0], [...L.run.slice(1), file, String(reps), String(warm)], { cwd: d, encoding: "utf8", timeout: 120000, env: env(L) });
  if (!existsSync(outs[L.json ? 2 : 1])) throw new Error(`${p.task} in ${L.name} gave no answer (${d}): ${r.error?.message ?? r.status ?? r.signal} ${r.stdout}${r.stderr}`.slice(0, 4000));
  if (L.json) return JSON.parse(readFileSync(outs[2], "utf8"));
  const ns = +readFileSync(outs[1], "utf8"); if (!rows) return { ns };
  const ls = readFileSync(outs[0], "utf8").split("\n").slice(0, -1), at = { i: 0 }, out = value({ list: (typed(L) ? TYPED : PLAIN)[p.task][1] }, ls, at); if (at.i !== ls.length) throw new Error(`${p.task} in ${L.name} wrote ${ls.length - at.i} lines too many`);
  return { ns, rows: out.map((v) => plain(p.task, typed(L), v)) };
}
async function makeAll() {
  const all = [], bad = []; mkdirSync(WORK, { recursive: true });
  for (const lang of LANGS) for (const t of TASKS) { try { all.push(await make(t, lang)); } catch (e) { if (cmd !== "check") throw e; bad.push(e.message); console.log(`\n${e.message}`); } }
  console.log(`${all.length} programs, ${all.reduce((n, p) => n + p.inputs, 0)} answers, all right${bad.length ? `, and ${bad.length} programs that are not` : ""}`); return all;
}
const reps = (p) => LANGUAGES[p.lang].reps ?? REPS, warms = (p) => LANGUAGES[p.lang].kind !== "native";
/** Untimed passes. A language that makes machine code while it runs, or that tunes its interpreter as Python does, gets JIT_WARM of them, or a tenth of that if it is one of the slow ones: `warm` shows what each number of them gives. The others get a fifth of the timed ones. */
const warm = (p) => (warms(p) ? JIT_WARM / (reps(p) < REPS ? 10 : 1) : reps(p) / 5);
const micros = (p, w) => once(p, "in.txt", reps(p), w, false).ns / 1000 / reps(p) / p.inputs;

async function measure(all) {
  const file = join(WORK, "state.json"), key = sha(...all.map((p) => p.key), ROUNDS, RUNS, STARTS, JIT_WARM), before = load(file), s = before?.key === key ? before : { key, started: new Date().toISOString(), times: [], load: [], process: null };
  const T = (p) => `${p.task} ${p.lang}`;
  while (s.times.length < RUNS) {
    const l = await quiet(), begin = performance.now(), us = {};
    for (let r = 0; r < ROUNDS; r++) for (const id of IDS) for (const p of all.filter((p) => p.task === id)) us[T(p)] = Math.min(us[T(p)] ?? Infinity, micros(p, warm(p)));
    s.times.push(us); s.load.push({ what: "time", before: l, after: n4(loadavg()[0]), seconds: Math.round((performance.now() - begin) / 1000) }); save(file, s); console.log(JSON.stringify(s.load.at(-1)));
  }
  const tool = sha(readFileSync(join(HERE, "spawn.c"), "utf8")); // a new way to measure starts and memory leaves the times as they are
  if (!s.process || s.tool !== tool) {
    s.tool = tool; s.load = s.load.filter((l) => l.what === "time"); const spawn = join(WORK, "spawn"), l = await quiet(), begin = performance.now(), got = {}; execFileSync("gcc", ["-O2", "-static", "-o", spawn, join(HERE, "spawn.c")]);
    for (const p of all) { // One answer from one input, in a process of its own. The first run is not counted: it brings the program into the memory of the machine.
      const L = LANGUAGES[p.lang], r = spawnSync(spawn, [String(STARTS + 1), ...L.run, "one.txt", "0", "0"], { cwd: join(WORK, "build", `${p.task}-${p.lang}`), encoding: "utf8", env: env(L) }); if (r.status !== 0) throw new Error(`${T(p)} does not start: ${r.stderr}`);
      const rows = r.stdout.trim().split("\n").map((x) => x.split(" ").map(Number)).slice(1); got[T(p)] = { start_ms: n4(mid(rows.map((x) => x[0])) / 1e6), memory_kb: mid(rows.map((x) => x[1])) };
    }
    s.process = got; s.load.push({ what: "start and memory", before: l, after: n4(loadavg()[0]), seconds: Math.round((performance.now() - begin) / 1000) }); save(file, s); console.log(JSON.stringify(s.load.at(-1)));
  }
  const tasks = Object.fromEntries(IDS.map((id) => [id, Object.fromEntries(all.filter((p) => p.task === id).map((p) => { const xs = s.times.map((t) => t[T(p)]); return [p.lang, { us: n4(mid(xs)), low: n4(Math.min(...xs)), high: n4(Math.max(...xs)), ...s.process[T(p)], ...(p.build_ms ? { build_ms: p.build_ms } : {}), program_bytes: p.program, tokens: p.tokens, lines: p.lines }]; }))]));
  const v = (c, ...a) => execFileSync(c, a, { encoding: "utf8" }).trim();
  const r = { date: s.started.slice(0, 10), started: s.started, what: "One algorithm for each of 14 tasks, written by hand by one author (an AI) in every language. tock is the experimental language of bench/, compiled through Rust, not the .tock language.",
    machine: { cpu: cpus()[0].model, cores: cpus().length, memory_gb: Math.round(totalmem() / 2 ** 30), os: v("uname", "-sr"), shared: true }, load: s.load,
    method: { inputs: Object.fromEntries(TASKS.map((t) => [t.id, hidden(t).length])), repeats: REPS, untimed_repeats: WARM, untimed_repeats_jit: JIT_WARM, untimed_repeats_jit_slow: JIT_WARM / 10, repeats_of_slow_languages: Object.fromEntries(LANGS.filter((l) => LANGUAGES[l].reps).map((l) => [l, LANGUAGES[l].reps])), rounds: ROUNDS, runs: RUNS, starts: STARTS, kept: "time: best round of each run, median of the runs, low and high are the runs. start and memory: median of the starts. build: one build each, median of the tasks" },
    languages: Object.fromEntries(LANGS.map((l) => { const L = LANGUAGES[l], ps = all.filter((p) => p.lang === l); return [l, { name: L.name, version: versions[l], flags: L.flags, kind: L.kind, runtime_bytes: Math.round(mid(ps.map((p) => p.runtime ?? 0))), needs: ps[0].needs ?? [], ...(ps.some((p) => p.without) ? { tokens_without_table: ps.reduce((n, p) => n + (p.without ?? p.tokens), 0) } : {}) }]; })), tasks };
  r.ranks = ranks(r); save(join(HERE, "wide.json"), r); readme();
}
/** More and more untimed repeats, best of three each: does the number still fall? Languages not asked for keep what they had. */
async function study(all) {
  const steps = [200, 1000, 2000, 5000, 20000], out = { date: new Date().toISOString().slice(0, 10), what: "Microseconds an input, geometric mean of the 14 tasks, best of three, after so many untimed passes over all inputs", load: await quiet(), passes: steps, languages: { ...load(join(HERE, "warm.json"))?.languages } };
  for (const l of LANGS.filter((l) => ["jit", "bytecode"].includes(LANGUAGES[l].kind))) { const ps = all.filter((p) => p.lang === l); out.languages[l] = steps.map((w) => (reps(ps[0]) < REPS && w > 5000 ? null : n4(Math.exp(ps.reduce((s, p) => s + Math.log(Math.min(...[1, 2, 3].map(() => micros(p, w)))), 0) / ps.length)))); console.log(l, out.languages[l].join(" ")); save(join(WORK, "warm.json"), out); }
  save(join(HERE, "warm.json"), out);
}
/** The languages with no runtime of their own, built as small and as free of the system's libraries as their usual tools make them. The answers are held to the first build's. */
const LEAN = {
  c: { flags: "gcc -std=gnu23 -O2 -static -s", build: [["/opt/langs/gcc/bin/gcc", "-std=gnu23", "-O2", "-static", "-s", "-o", "lean", "main.c"]] },
  cpp: { flags: "g++ -std=c++23 -O2 -static -s", build: [["/opt/langs/gcc/bin/g++", "-std=c++23", "-O2", "-static", "-s", "-o", "lean", "main.cpp"]] },
  zig: { flags: "zig build-exe -O ReleaseSmall -fstrip -fsingle-threaded", build: [["/opt/langs/zig/zig", "build-exe", "-O", "ReleaseSmall", "-fstrip", "-fsingle-threaded", "-femit-bin=lean", "main.zig"]] },
  rust: { flags: "rustc -Copt-level=s -Cpanic=abort -Clto=fat -Ccodegen-units=1 -Ctarget-feature=+crt-static -Cstrip=symbols", build: [["rustc", "--edition=2024", "-Awarnings", "-Copt-level=s", "-Cpanic=abort", "-Clto=fat", "-Ccodegen-units=1", "-Ctarget-feature=+crt-static", "-Cstrip=symbols", "-o", "lean", "main.rs"]] },
  tock: { flags: "as above", build: [] },
};
async function lean() {
  const spawn = join(WORK, "spawn"), out = { date: new Date().toISOString().slice(0, 10), what: `Start and memory: median of ${STARTS} starts, then the median of the 14 tasks. Time: best of three, geometric mean of the tasks.`, languages: {} }, jobs = [];
  execFileSync("gcc", ["-O2", "-static", "-o", spawn, join(HERE, "spawn.c")]);
  for (const [l, L] of Object.entries(LEAN)) for (const id of IDS) {
    const d = join(WORK, "build", `${id}-${l}`), run = l === "tock" ? LANGUAGES.tock.run : ["./lean"]; if (!existsSync(d)) throw new Error(`${id} in ${l} is not built: run check first`);
    for (const [c, ...a] of L.build) { const r = spawnSync(c, a, { cwd: d, encoding: "utf8", env: env(LANGUAGES[l]) }); if (r.status !== 0) throw new Error(`${id} in ${l}: ${r.stderr}`.slice(0, 3000)); }
    const go = (cmd, file, reps, warm) => { const r = spawnSync(cmd, [file, String(reps), String(warm)], { cwd: d, encoding: "utf8" }); if (r.status !== 0) throw new Error(`${id} in ${l} stopped: ${r.stderr}`); return l === "tock" ? 0 : +readFileSync(join(d, "ns.txt"), "utf8"); };
    if (l !== "tock") { go("./prog", "in.txt", 1, 1); const want = readFileSync(join(d, "rows.txt"), "utf8"); go("./lean", "in.txt", 1, 1); if (readFileSync(join(d, "rows.txt"), "utf8") !== want) throw new Error(`${id} in ${l} answers differently`); }
    jobs.push({ id, l, d, run, go });
  }
  out.load = await quiet();
  const got = jobs.map(({ id, l, d, run, go }) => {
    const r = spawnSync(spawn, [String(STARTS + 1), ...run, "one.txt", "0", "0"], { cwd: d, encoding: "utf8" }); if (r.status !== 0) throw new Error(`${id} in ${l} does not start: ${r.stderr}`);
    const rows = r.stdout.trim().split("\n").map((x) => x.split(" ").map(Number)).slice(1), p = { task: id, lang: l, inputs: hidden(TASKS.find((t) => t.id === id)).length };
    const us = Math.min(...[1, 2, 3].map(() => (l === "tock" ? micros(p, REPS / 5) : go("./lean", "in.txt", REPS, REPS / 5) / 1000 / REPS / p.inputs)));
    return { l, start: mid(rows.map((x) => x[0])) / 1e6, memory: mid(rows.map((x) => x[1])), us, bytes: statSync(join(d, run[0])).size };
  });
  for (const l of Object.keys(LEAN)) { const xs = got.filter((x) => x.l === l); out.languages[l] = { flags: LEAN[l].flags, start_ms: n4(mid(xs.map((x) => x.start))), memory_kb: Math.round(mid(xs.map((x) => x.memory))), program_bytes: Math.round(mid(xs.map((x) => x.bytes))), us: n4(Math.exp(xs.reduce((s, x) => s + Math.log(x.us), 0) / xs.length)) }; }
  save(join(HERE, "lean.json"), out); console.log(JSON.stringify(out, null, 1)); readme();
}
function readme() { const f = join(HERE, "README.md"), at = (p) => load(join(HERE, p)); writeFileSync(f, filled(readFileSync(f, "utf8"), report(at("wide.json"), at("warm.json"), at("safety.json"), at("lean.json"), at("../fresh/results.json")))); console.log("README.md is up to date"); }
if (cmd === "readme") readme();
else if (cmd === "lean") await lean();
else if (!["all", "check", "warm"].includes(cmd)) throw new Error("all, check, warm, lean or readme");
else {
  if (process.env.FRESH) rmSync(WORK, { recursive: true, force: true });
  const all = await makeAll(); if (cmd === "all") await measure(all); if (cmd === "warm") await study(all);
}
