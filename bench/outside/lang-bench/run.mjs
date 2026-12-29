#!/usr/bin/env node
// tock on lang-bench (github.com/zifter/lang-bench), by that suite's own rules and with its own harness.
//   node bench/outside/lang-bench/run.mjs            everything below, in order
//   node bench/outside/lang-bench/run.mjs setup      a copy of the suite at the pinned commit in build/, with tock added to it
//   node bench/outside/lang-bench/run.mjs check      every program against the suite's public and hidden cases
//   node bench/outside/lang-bench/run.mjs bench      its timed runs, then results.json
//   node bench/outside/lang-bench/run.mjs results    results.json again, from the last timed runs
//   node bench/outside/lang-bench/run.mjs readme     the tables of README.md, from results.json
// SUITE: where to clone from (GitHub). LANG_BENCH_BLOOD: Blood's folder (put in build/blood by the suite's installer if not set).
// RUNS and WARMUP: rounds (20 and 10, the suite's own). NOTE: a line about the machine, kept with the results.
import { copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { compile } from "../../compiler/tock.mjs";
import { filled, COMMIT, LANGS, TASKS } from "./tables.mjs";
const HERE = new URL("./", import.meta.url).pathname, COMPILER = join(HERE, "../../compiler"), BUILD = join(HERE, "build"), SUITE = join(BUILD, "suite"), RESULTS = join(HERE, "results.json"), README = join(HERE, "README.md");
const RUSTC = ["--edition=2024", "-O", "-Awarnings"];
const env = { ...process.env, LANG_BENCH_BLOOD: process.env.LANG_BENCH_BLOOD ?? join(BUILD, "blood") };
const run = (cmd, args, o = {}) => execFileSync(cmd, args, { cwd: SUITE, env, stdio: "inherit", maxBuffer: 1 << 28, ...o });
const say = (cmd, args) => run(cmd, args, { stdio: ["ignore", "pipe", "inherit"], encoding: "utf8" }).trim();
/** The compiler that made the programs: a hash of its parts, since a commit says nothing about files changed after it. */
const compiler = () => { const h = createHash("sha256"); for (const f of ["compile.mjs", "types.mjs", "rt.rs", "tock.mjs"]) h.update(readFileSync(join(COMPILER, f))); return h.digest("hex").slice(0, 12); };

/** What the suite's harness calls: main.tock through the compiler, then its Rust, the runtime and the main through rustc. */
function build(source, out, ...flags) {
  const src = resolve(source, ".."), dir = mkdtempSync(join(tmpdir(), "tock-"));
  try {
    writeFileSync(join(dir, "prog.rs"), compile(readFileSync(source, "utf8"), { steps: 2 ** 40 })); copyFileSync(join(COMPILER, "rt.rs"), join(dir, "rt.rs")); for (const f of ["main.rs", "front.rs"]) copyFileSync(join(src, f), join(dir, f));
    execFileSync("rustc", [...RUSTC, ...flags, "-o", resolve(out), "main.rs"], { cwd: dir, stdio: "inherit" });
  } finally { rmSync(dir, { recursive: true, force: true }); }
}
function setup() {
  if (!existsSync(join(SUITE, ".git"))) { mkdirSync(BUILD, { recursive: true }); execFileSync("git", ["clone", "-q", process.env.SUITE ?? "https://github.com/zifter/lang-bench", SUITE], { stdio: "inherit" }); }
  run("git", ["checkout", "-q", "-f", COMMIT]);
  // The one change to the suite: a language more, as its CONTRIBUTING.md says to add one.
  const at = join(SUITE, "langs.json"), langs = JSON.parse(readFileSync(at, "utf8"));
  langs.tock = { name: "tock", source: "main.tock", comments: "c", build: ["node", join(HERE, "run.mjs"), "build", "{srcfile}", "{out}", "{isa_rust}"], run: ["{out}"], version: ["node", join(HERE, "run.mjs"), "version"] };
  writeFileSync(at, `${JSON.stringify(langs, null, 2)}\n`);
  for (const t of TASKS) { const to = join(SUITE, readdirSync(SUITE).find((d) => d.slice(3) === t), "tock/solution"); rmSync(to, { recursive: true, force: true }); cpSync(join(HERE, t), to, { recursive: true }); copyFileSync(join(HERE, "front.rs"), join(to, "front.rs")); }
  if (!process.env.LANG_BENCH_BLOOD && !existsSync(join(env.LANG_BENCH_BLOOD, "blood"))) run("bash", ["tools/install-blood.sh", env.LANG_BENCH_BLOOD]);
}
/** The suite's check: every public case, and hidden ones made with seed 1, as its run-bench.sh does. */
function check() {
  const checks = {};
  for (const t of TASKS) for (const l of LANGS) {
    const r = spawnSync("python3", ["tools/harness.py", "check", t, l, "--hidden", "1"], { cwd: SUITE, env, encoding: "utf8" }), last = r.stdout.trim().split("\n").at(-1); console.log(`${t} ${l} ${last}`);
    if (r.status !== 0) throw new Error(`${t} ${l} is not right:\n${r.stdout}${r.stderr}`); (checks[t] ??= {})[l] = last.match(/\d+\/\d+/)[0];
  }
  writeFileSync(join(BUILD, "checks.json"), JSON.stringify(checks));
}
/** The runs of the suite's harness that this script asked for, oldest first. */
const made = () => (existsSync(join(SUITE, "results")) ? readdirSync(join(SUITE, "results")) : []).filter((d) => d.endsWith("-tock")).sort();
/** The harness writes nothing if one run fails, so tock's one size that cannot run is left out of its jobs, and tried by itself. */
function bench() {
  for (const d of made()) rmSync(join(SUITE, "results", d), { recursive: true });
  const others = LANGS.filter((l) => l !== "tock").join(), parts = [[TASKS.filter((t) => t !== "binary-trees").join(), LANGS.join(), "S,M,L"], ["binary-trees", LANGS.join(), "S,M"], ["binary-trees", others, "L"]];
  for (const [algo, impl, sizes] of parts) run("python3", ["tools/harness.py", "bench", "--algo", algo, "--impl", impl, "--sizes", sizes, "--runs", process.env.RUNS ?? "20", "--warmup", process.env.WARMUP ?? "10", "--seed", "20261220", "--label", "tock"]);
  results();
}
/** What the harness wrote, in one file. Its names carry the number of the task, as in 01-sieve. */
function results() {
  const all = made().map((d) => JSON.parse(readFileSync(join(SUITE, "results", d, "results.json"), "utf8"))), plain = (t) => t.slice(3); if (all.length !== 3) throw new Error("three runs of the harness were expected: run bench");
  const big = join(BUILD, "big"), input = join(SUITE, ".cache/fixtures/03-binary-trees/L.in"); build(join(SUITE, "03-binary-trees/tock/solution/main.tock"), big, "-Ctarget-cpu=x86-64-v3");
  const r = spawnSync("/usr/bin/time", ["-f", "maxrss_kb=%M", big, input], { encoding: "utf8" }); if (r.status === 0) throw new Error("tock now runs binary-trees at L: give it to the harness");
  const [a] = all, tasks = {};
  for (const x of all) for (const [t, ls] of Object.entries(x.summary)) for (const [l, ss] of Object.entries(ls)) for (const [s, v] of Object.entries(ss)) {
    const o = x.observations.filter((o) => o.algo === t && o.impl === l && o.size === s), n = (f) => Math.round(f * 1000) / 1000;
    ((tasks[plain(t)] ??= {})[s] ??= {})[l] = { median_ms: n(v.median_ms), q1_ms: n(v.q1_ms), q3_ms: n(v.q3_ms), min_ms: n(v.min_ms), max_ms: n(v.max_ms), wall_median_ms: n(v.wall_median_ms), cpu_median_ms: n(v.cpu_median_ms), rss_max_mib: n(v.rss_max_mib), time_ns: o.map((x) => x.time_ns) };
  }
  tasks["binary-trees"].L.tock = { stopped: r.stderr.trim().split("\n")[0], exit: r.status, rss_max_mib: Math.round(Number(r.stderr.match(/maxrss_kb=(\d+)/)[1]) / 1024) };
  const lines = JSON.parse(say("python3", ["-c", `import sys, json; sys.argv = ["x"]; sys.path.insert(0, "tools"); import harness as h; print(json.dumps({a: {l: h.loc(a, l)["algorithm"] for l in ${JSON.stringify(LANGS)}} for a in ${JSON.stringify(TASKS)}}))`]));
  const out = { suite: { url: "https://github.com/zifter/lang-bench", commit: COMMIT }, date: `${a.date.slice(0, 4)}-${a.date.slice(4, 6)}-${a.date.slice(6)}`, note: process.env.NOTE ?? "", machine: a.machine, toolchains: a.toolchains,
    pins: { cpp: "23.1.8", rust: "1.100.1", go: "1.27.5", blood: "0.0.25" }, flags: Object.fromEntries(LANGS.map((l) => [l, a.builds[`01-sieve/${l}`].build_cmd.replaceAll(`${HERE}run.mjs`, "run.mjs")])), rustc: RUSTC.join(" "), isa: a.isa, config: { runs: a.config.runs, warmup: a.config.warmup_rounds, seed: a.config.seed, sizes: Object.fromEntries(all.flatMap((x) => Object.entries(x.config.sizes)).map(([t, v]) => [plain(t), v])) }, steal_ticks: all.map((x) => x.steal_ticks),
    checks: JSON.parse(readFileSync(join(BUILD, "checks.json"), "utf8")), lines, tasks };
  // One line a program and size, so that a new run reads as a small diff.
  writeFileSync(RESULTS, `${JSON.stringify(out, null, 1).replace(/"time_ns": \[\n([\s\S]*?)\]/g, (_, n) => `"time_ns": [${n.replace(/\s+/g, "")}]`)}\n`);
}
const readme = () => writeFileSync(README, filled(readFileSync(README, "utf8"), JSON.parse(readFileSync(RESULTS, "utf8"))));

const [cmd, ...rest] = process.argv.slice(2);
if (cmd === "build") build(...rest);
else if (cmd === "version") console.log(`tock g1b, compiler ${compiler()}, through ${execFileSync("rustc", ["-V"], { encoding: "utf8" }).trim()}`);
else { const steps = { setup, check, bench, readme }; if (cmd === "results") results(); else if (cmd && !steps[cmd]) throw new Error("setup, check, bench, results or readme"); else for (const s of cmd ? [cmd] : Object.keys(steps)) steps[s](); }
