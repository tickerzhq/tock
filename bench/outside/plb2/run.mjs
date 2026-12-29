#!/usr/bin/env node
// tock on plb2 (github.com/attractivechaos/plb2): the suite's own programs, unchanged and with its own flags, and tock beside them.
//   node bench/outside/plb2/run.mjs            builds, checks and times them, writes results.json and the tables of README.md
//   node bench/outside/plb2/run.mjs readme     the tables only, from results.json
// The suite is cloned into build/ at a pinned commit. SUITE: where to clone from (GitHub).
// Compilers are looked for in /opt/langs (or $LANGS) first, then on the PATH. A language whose compiler is missing is left out and named.
// RUNS: timed runs of each program (10). ONLY: languages, as in "c,rust,tock". NOTE: a line about the machine, kept with the results.
import { closeSync, copyFileSync, cpSync, existsSync, mkdirSync, openSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpus, release, totalmem } from "node:os";
import { join } from "node:path";
import { compile } from "../../compiler/tock.mjs";
import { COMMIT, filled, TASKS } from "./tables.mjs";
const HERE = new URL("./", import.meta.url).pathname, COMPILER = join(HERE, "../../compiler"), BUILD = join(HERE, "build"), SUITE = join(BUILD, "suite"), OUT = join(BUILD, "out"), RESULTS = join(HERE, "results.json"), README = join(HERE, "README.md");
const AT = process.env.LANGS ?? "/opt/langs", tool = (path, name) => { if (path && existsSync(join(AT, path))) return join(AT, path); const r = spawnSync("sh", ["-c", `command -v ${name}`], { encoding: "utf8" }); return r.status === 0 ? r.stdout.trim() : undefined; };
const RUSTC = ["--edition=2024", "-O", "-Awarnings"];
/** From results.json and the pages: no path of this machine. */
const clean = (s) => s.replaceAll(SUITE, "$SUITE").replaceAll(OUT, "$OUT").replaceAll(HERE, "").replaceAll(`${AT}/`, "").replace(/(^|\s)\/\S*\/bin\//g, "$1");

/** The programs of the suite in one language: src is its folder and ending there. `make` gives the command, with the flags of its Makefile. */
const LANGUAGES = {
  c: { name: "C, gcc", src: ["c", "c"], tool: tool("gcc/bin/gcc", "gcc"), version: ["--version"], make: (g, s, o) => [g, "-O3", "-fwrapv", "-flto", "-o", o, s] },
  clang: { name: "C, clang", src: ["c", "c"], tool: tool("clang/bin/clang", "clang"), version: ["--version"], make: (g, s, o) => [g, "-O3", "-fwrapv", "-flto", "-o", o, s] },
  rust: { name: "Rust", src: ["rust", "rs"], tool: tool("", "rustc"), version: ["-V"], make: (g, s, o) => [g, "-C", "debuginfo=0", "-C", "opt-level=3", "-o", o, s] },
  zig: { name: "Zig", src: ["zig", "zig"], tool: tool("zig/zig", "zig"), version: ["version"], make: (g, s, o) => [g, "build-exe", "-O", "ReleaseFast", `-femit-bin=${o}`, s] },
  go: { name: "Go", src: ["go", "go"], tool: tool("", "go"), version: ["version"], make: (g, s, o) => [g, "build", "-o", o, s] },
  nim: { name: "Nim", src: ["nim", "nim"], tool: tool("nim/bin/nim", "nim"), version: ["--version"], make: (g, s, o) => [g, "c", "-d:release", "-d:lto", "--bound_checks:off", "--overflow_checks:off", "-d:nimEmulateOverflowChecks", `--nimcache:${o}.cache`, `-o:${o}`, s] },
  ocaml: { name: "OCaml", src: ["ocaml", "ml"], tool: tool("ocaml/bin/ocamlopt", "ocamlopt"), version: ["-version"], copy: true, make: (g, s, o) => [g, "-unsafe", "-o", o, s] },
  swift: { name: "Swift", src: ["swift", "swift"], tool: tool("swift/usr/bin/swiftc", "swiftc"), version: ["--version"], make: (g, s, o) => [g, "-Ounchecked", "-o", o, s] },
  mojo: { name: "Mojo", src: ["mojo", "mojo"], tool: tool("mojo/bin/mojo", "mojo"), version: ["--version"], make: (g, s, o) => [g, "build", "-o", o, s] },
  java: { name: "Java", src: ["java", "java"], tool: tool("jdk/bin/java", "java"), version: ["-version"], make: (g, s, o) => [`${g}c`, "-d", `${o}.classes`, s], run: (g, s, o, t) => [g, "-cp", `${o}.classes`, t] },
  julia: { name: "Julia", src: ["julia", "jl"], tool: tool("julia/bin/julia", "julia"), version: ["--version"], run: (g, s) => [g, s] },
  node: { name: "JavaScript on Node", src: ["javascript", "js"], tool: process.execPath, version: ["--version"], run: (g, s) => [g, s] },
  bun: { name: "JavaScript on Bun", src: ["javascript", "js"], tool: tool("bun/bin/bun", "bun"), version: ["--version"], run: (g, s) => [g, s] },
  luajit: { name: "LuaJIT", src: ["lua", "lua"], tool: tool("luajit/bin/luajit", "luajit"), version: ["-v"], run: (g, s) => [g, s] },
  tock: { name: "tock", tool: tool("", "rustc"), version: ["-V"] },
};
const env = { ...process.env, JAVA_TOOL_OPTIONS: undefined, _JAVA_OPTIONS: undefined, PATH: `${join(AT, "gcc/bin")}:${process.env.PATH}` };
const go = (cmd, o = {}) => { const r = spawnSync(cmd[0], cmd.slice(1), { env, encoding: "utf8", maxBuffer: 1 << 26, ...o }); if (r.status !== 0) throw new Error(`${cmd.join(" ")}\n${r.stdout ?? ""}${r.stderr ?? r.error}`); return r; };

function suite() {
  if (!existsSync(join(SUITE, ".git"))) { mkdirSync(BUILD, { recursive: true }); go(["git", "clone", "-q", process.env.SUITE ?? "https://github.com/attractivechaos/plb2", SUITE]); }
  go(["git", "-C", SUITE, "checkout", "-q", "-f", COMMIT]);
}
/** The command that runs a program, once it is built. */
function put(l, t) {
  const g = LANGUAGES[l], out = join(OUT, `${t}.${l}`);
  if (l === "tock") {
    const d = `${out}.src`; mkdirSync(d, { recursive: true }); writeFileSync(join(d, "prog.rs"), compile(readFileSync(join(HERE, `${t}.tock`), "utf8"), { steps: 2 ** 40 })); copyFileSync(join(COMPILER, "rt.rs"), join(d, "rt.rs")); copyFileSync(join(HERE, "main.rs"), join(d, "main.rs"));
    const cmd = [g.tool, ...RUSTC, "-o", out, "main.rs"]; go(cmd, { cwd: d }); g.flags = clean(cmd.join(" ")).replace("$OUT/", "").replace(`${t}.${l}`, "PROGRAM"); return [out];
  }
  let src = join(SUITE, "src", g.src[0], `${t}.${g.src[1]}`); if (!existsSync(src)) return;
  if (g.copy) { const d = `${out}.src`; mkdirSync(d, { recursive: true }); cpSync(src, join(d, `${t}.${g.src[1]}`)); src = join(d, `${t}.${g.src[1]}`); } // its compiler writes next to the source
  if (g.make) { const cmd = g.make(g.tool, src, out); go(cmd, { cwd: OUT }); g.flags = clean(cmd.filter((x) => x !== src).join(" ")).replace("$OUT/", "").replaceAll(`${t}.${l}`, "PROGRAM"); } else g.flags = "none";
  return g.run ? g.run(g.tool, src, out, t) : [out];
}
/** The line of a compiler that says what is wrong. */
const why = (e) => { const lines = clean(e.message).split("\n").slice(1); return (lines.find((x) => /error/i.test(x)) ?? lines[0] ?? "").trim().slice(0, 300); };
const SEEN = join(OUT, "answer");
/** One run of a whole process: its time on the wall, its most memory, and what it printed. The output goes to a file. */
function once(cmd) {
  const fd = openSync(SEEN, "w"), t = process.hrtime.bigint(), r = spawnSync("/usr/bin/time", ["-f", "maxrss_kb=%M user=%U", ...cmd], { env, encoding: "utf8", stdio: ["ignore", fd, "pipe"] }), ns = Number(process.hrtime.bigint() - t); closeSync(fd);
  if (r.status !== 0) throw new Error(`${cmd.join(" ")}: ${r.status} ${r.stderr}`);
  return { ms: ns / 1e6, mib: Number(r.stderr.match(/maxrss_kb=(\d+)/)[1]) / 1024, sha: createHash("sha256").update(readFileSync(SEEN)).digest("hex") };
}
const middle = (xs, q) => { const s = [...xs].sort((a, b) => a - b), i = (s.length - 1) * q, lo = Math.floor(i); return s[lo] + (s[Math.min(lo + 1, s.length - 1)] - s[lo]) * (i - lo); };
function bench() {
  suite(); rmSync(OUT, { recursive: true, force: true }); mkdirSync(OUT, { recursive: true });
  const only = process.env.ONLY?.split(","), runs = Number(process.env.RUNS ?? 10), wanted = Object.keys(LANGUAGES).filter((l) => !only || only.includes(l)), missing = wanted.filter((l) => !LANGUAGES[l].tool), langs = wanted.filter((l) => LANGUAGES[l].tool), jobs = [], failed = {}; if (langs[0] !== "c") throw new Error("the suite's C is needed: its output is the right one");
  for (const l of langs) for (const t of TASKS) { try { const cmd = put(l, t); if (cmd) jobs.push({ l, t, cmd, all: [] }); } catch (e) { (failed[l] ??= {})[t] = why(e); console.log(`${l} ${t} was not built: ${e.message.slice(0, 600)}`); } }
  // One untimed run each. The right answer is what the suite's C prints. tock has to print it too; a program of the suite that does not is timed all the same, and named.
  const right = {}, other = {}; for (const j of jobs) { const r = once(j.cmd); j.sha = r.sha; right[j.t] ??= r.sha; const same = r.sha === right[j.t]; if (!same && j.l === "tock") throw new Error(`tock ${j.t} prints something else than the C`); if (!same) (other[j.l] ??= []).push(j.t); console.log(`${j.t} ${j.l} ${Math.round(r.ms)} ms, ${same ? "the same output" : "ANOTHER OUTPUT than the C"}`); }
  // The programs take turns, each round started at another one, so that a busy minute falls on all of them.
  for (let n = 0; n < runs; n++) { for (let i = 0; i < jobs.length; i++) { const j = jobs[(i + n * 7) % jobs.length], r = once(j.cmd); if (r.sha !== j.sha) throw new Error(`${j.l} ${j.t} changed its answer`); j.all.push(r); } console.log(`round ${n + 1} of ${runs}`); }
  const n = (x) => Math.round(x * 10) / 10, tasks = Object.fromEntries(TASKS.map((t) => [t, {}]));
  for (const j of jobs) { const ms = j.all.map((r) => r.ms); tasks[j.t][j.l] = { median_ms: n(middle(ms, 0.5)), q1_ms: n(middle(ms, 0.25)), q3_ms: n(middle(ms, 0.75)), min_ms: n(Math.min(...ms)), max_ms: n(Math.max(...ms)), memory_mib: n(Math.max(...j.all.map((r) => r.mib))), ms: ms.map(n) }; }
  const h = createHash("sha256"); for (const f of ["compile.mjs", "types.mjs", "rt.rs", "tock.mjs"]) h.update(readFileSync(join(COMPILER, f)));
  const version = (l) => { const g = LANGUAGES[l], r = go([g.tool, ...g.version]); return (r.stdout || r.stderr).trim().split("\n")[0]; };
  const languages = Object.fromEntries(langs.map((l) => [l, { name: LANGUAGES[l].name, version: l === "tock" ? `g1b, compiler ${h.digest("hex").slice(0, 12)}, through ${version(l)}` : version(l), flags: LANGUAGES[l].flags ?? "none" }]));
  const out = { suite: { url: "https://github.com/attractivechaos/plb2", commit: COMMIT }, date: new Date().toISOString().slice(0, 10), note: process.env.NOTE ?? "", machine: { cpu: cpus()[0].model, vcpus: cpus().length, memory_gib: Math.round(totalmem() / 2 ** 30), kernel: release() }, runs, right, other, missing: missing.map((l) => LANGUAGES[l].name), failed, languages, tasks };
  writeFileSync(RESULTS, `${JSON.stringify(out, null, 1).replace(/"ms": \[\n([\s\S]*?)\]/g, (_, n) => `"ms": [${n.replace(/\s+/g, "")}]`)}\n`);
}
const readme = () => writeFileSync(README, filled(readFileSync(README, "utf8"), JSON.parse(readFileSync(RESULTS, "utf8"))));
if (process.argv[2] === "readme") readme(); else if (process.argv[2]) throw new Error("nothing, or readme"); else { bench(); readme(); }
