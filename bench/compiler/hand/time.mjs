#!/usr/bin/env node
// The same algorithm written by hand in each language, on every hidden input of the 14 tasks (README.md here).
//   node bench/compiler/hand/time.mjs check                every program against every hidden input
//   node bench/compiler/hand/time.mjs time <runs> [note]   that check, then the timing `runs` separate times, written to results.json with the tables
//   node bench/compiler/hand/time.mjs table                the tables of results.json
// REPS and ROUNDS change the length of a run. BEFORE=<folder with compile.mjs and rt.rs> times that compiler beside this one, as "tock-before", and writes before.json too, with both.
// Before each timing it waits for a load under 1, WAIT seconds at most (600), and writes down the load it had.
// CPU=v3 lets every language use the instructions Blood uses unasked (x86-64-v3), and writes v3.json. `table before.json` prints another file.
// Blood is read from $BLOOD, or `blood` on the path. Every program runs alone, in turns with the others, and the best round of each counts.
import { cpSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { stripTypeScriptTypes } from "node:module";
import { cpus, loadavg, tmpdir, totalmem } from "node:os";
import { basename, join, resolve } from "node:path";
import vm from "node:vm";
import { hidden, same } from "../../solve/lib.mjs";
import { INTERPRETER } from "../tock.mjs";
import { FORMS, KEEP, TASKS } from "./tasks.mjs";
const HERE = new URL("./", import.meta.url).pathname, REPS = +(process.env.REPS ?? 1000), ROUNDS = +(process.env.ROUNDS ?? 5), BLOOD = process.env.BLOOD ?? "blood";
const [cmd = "table", runs = "3", note] = process.argv.slice(2), BEFORE = process.env.BEFORE && resolve(process.env.BEFORE), V3 = process.env.CPU === "v3", OUT = join(HERE, V3 ? "v3.json" : "results.json"), LANGS = ["tock", "rust", "blood", "go", "typescript", ...(BEFORE ? ["tock-before"] : [])];
const work = mkdtempSync(join(tmpdir(), "hand-")), text = (f) => readFileSync(join(HERE, f), "utf8"), sleep = (ms) => new Promise((ok) => setTimeout(ok, ms));
process.on("exit", () => rmSync(work, { recursive: true, force: true }));

/** serde, built once by cargo: only Rust's reading and writing of JSON needs it, and neither is timed. */
function crates() {
  const cwd = join(HERE, "harness/rust"), libs = join(work, "crates"); mkdirSync(libs);
  const out = execFileSync("cargo", ["build", "--release", "--locked", "--message-format=json"], { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"], maxBuffer: 1 << 26 });
  for (const f of out.split("\n").filter(Boolean).flatMap((l) => JSON.parse(l).filenames ?? [])) if (/\.(rlib|rmeta|so|dylib)$/.test(f)) copyFileSync(f, join(libs, basename(f)));
  const find = (n) => join(libs, execFileSync("ls", [libs], { encoding: "utf8" }).split("\n").find((f) => new RegExp(`^lib${n}-.*\\.rlib$`).test(f)));
  return ["-L", libs, "--extern", `serde=${find("serde")}`, "--extern", `serde_json=${find("serde_json")}`];
}
let cratesArgs;
if (V3) process.env.GOAMD64 = "v3";
const rustc = ["rustc", "--edition=2024", "-O", "-Awarnings", ...(V3 ? ["-Ctarget-cpu=x86-64-v3"] : [])], own = /\b(?!Vec\b|Option\b|Map\b)([A-Z]\w+)/g;
const tock = (from) => async (id, d) => {
  const { parserOf, rust } = await import(join(from, "compile.mjs")); // The program is turned into Rust inside the clock of the build, by the same call `tock build` makes.
  const t = performance.now(); writeFileSync(join(d, "prog.rs"), rust(parserOf(INTERPRETER, vm)(text(`programs/${id}.tock`)))); const ms = performance.now() - t;
  copyFileSync(join(from, "rt.rs"), join(d, "rt.rs")); cpSync(join(HERE, "harness/main.tock.rs"), join(d, "main.rs")); return { ms, build: [...rustc, "-o", "prog", "main.rs"] };
};
const L = {
  tock: tock(join(HERE, "..")), "tock-before": tock(BEFORE),
  rust: async (id, d) => { cpSync(join(HERE, `programs/${id}.rs`), join(d, "prog.rs")); cpSync(join(HERE, "harness/main.rs"), join(d, "main.rs")); cratesArgs ??= crates(); return { build: [...rustc, ...cratesArgs, "-o", "prog", "main.rs"] }; },
  go: async (id, d) => { writeFileSync(join(d, "prog.go"), text(`programs/${id}.go.txt`)); writeFileSync(join(d, "main.go"), text("harness/main.go.txt")); return { build: ["go", "build", "-o", "prog", "main.go", "prog.go"] }; },
  blood: async (id, d) => {
    const src = text(`programs/${id}.blood`), [, given, answer] = src.match(/pub fn solve\(\w+: (.+?)\) -> (.+) \{/).map((t) => t.replace(own, "prog.$1"));
    const keep = KEEP[id].map((k) => `let _ = o${k && `.${k}`}.black_box()`).join("\n    ");
    writeFileSync(join(d, "prog.blood"), src); writeFileSync(join(d, "main.blood"), text("harness/main.blood").replaceAll(/(?<!\/\/.*)\b(GIVEN|ANSWER|KEEP)\b/g, (w) => ({ GIVEN: given, ANSWER: answer, KEEP: keep })[w]));
    writeFileSync(join(d, "package.blood"), 'Package {\n    name: "prog"\n    version: "0.1.0"\n    entry: "main.main"\n}\n'); return { build: [BLOOD, "build", "-o", "prog"] };
  },
  typescript: async (id, d) => { writeFileSync(join(d, "prog.mjs"), stripTypeScriptTypes(text(`programs/${id}.ts`))); cpSync(join(HERE, "harness/main.mjs"), join(d, "main.mjs")); return { run: [process.execPath, "--no-warnings", "main.mjs"] }; },
};
/** Builds every program, one at a time, and holds it to every hidden input. */
async function make() {
  const all = [];
  for (const t of TASKS) for (const lang of LANGS) {
    const d = join(work, `${t.id}-${lang}`), f = FORMS[t.id], h = hidden(t), typed = ["rust", "go", "blood"].includes(lang); mkdirSync(d);
    const { build, run = ["./prog"], ms = 0 } = await L[lang](t.id, d); writeFileSync(join(d, "in.json"), JSON.stringify(h.map((x) => (typed && f.typed ? f.typed(x[0]) : x[0]))));
    const p = { task: t.id, lang, d, run, reps: REPS }; all.push(p);
    if (build) {
      const s = performance.now(), r = spawnSync(build[0], build.slice(1), { cwd: d, encoding: "utf8" }); p.build = ms + performance.now() - s;
      if (r.status !== 0) throw new Error(`${t.id} in ${lang} does not build: ${r.error?.message ?? ""} ${r.stdout}${r.stderr}`.slice(0, 3000));
      p.bytes = statSync(join(d, "prog")).size; execFileSync("strip", ["-o", "small", "prog"], { cwd: d }); p.stripped = statSync(join(d, "small")).size;
    }
    const o = once(p, 1), wrong = o.rows.length === h.length ? h.findIndex(([, want], i) => !same(typed && f.plain ? f.plain(o.rows[i]) : o.rows[i], want)) : 0; p.inputs = h.length;
    if (wrong >= 0) throw new Error(`${t.id} in ${lang} is wrong on ${JSON.stringify(h[wrong][0])}: ${JSON.stringify(o.rows[wrong])}, not ${JSON.stringify(h[wrong][1])}`);
  }
  return all;
}
function once(p, reps) { rmSync(join(p.d, "out.json"), { force: true }); const r = spawnSync(p.run[0], [...p.run.slice(1), "in.json", String(reps)], { cwd: p.d, encoding: "utf8", timeout: 60000 }); if (!existsSync(join(p.d, "out.json"))) throw new Error(`${p.task} in ${p.lang} gave no answer: ${r.status ?? r.signal} ${r.stderr}`); return JSON.parse(readFileSync(join(p.d, "out.json"), "utf8")); }
/** One timing of everything: microseconds an input, the best of the rounds. */
function timing(all) { const us = {}; for (let r = 0; r < ROUNDS; r++) for (const p of all) { const x = once(p, REPS).ns / 1000 / REPS / p.inputs; (us[p.task] ??= {})[p.lang] = Math.min(us[p.task][p.lang] ?? Infinity, x); } return us; }

/** The compiler is named by its files, since a commit is not made yet when they are timed. types.mjs came on 2026-12-29. */
const mark = (dir) => { const fs = ["compile.mjs", "types.mjs", "rt.rs"].filter((f) => existsSync(join(dir, f))), h = createHash("sha256"); for (const f of fs) h.update(readFileSync(join(dir, f))); return `sha256 of ${fs.join(", ")}: ${h.digest("hex").slice(0, 12)}`; };
const geo = (xs) => Math.exp(xs.reduce((s, x) => s + Math.log(x), 0) / xs.length), mid = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1], n3 = (x) => +x.toFixed(4);
export function summary(all, times, LANGS) {
  const ids = TASKS.map((t) => t.id), tasks = Object.fromEntries(ids.map((id) => [id, Object.fromEntries(LANGS.map((l) => { const xs = times.map((t) => t[id][l]); return [l, { us: n3(mid(xs)), low: n3(Math.min(...xs)), high: n3(Math.max(...xs)) }]; }))]));
  const languages = Object.fromEntries(LANGS.map((l) => {
    const each = times.map((t) => geo(ids.map((id) => t[id][l]))), ps = all.filter((p) => p.lang === l), of = (k) => (ps[0][k] === undefined ? null : Math.round(mid(ps.map((p) => p[k]))));
    return [l, { geomean_us: n3(geo(ids.map((id) => tasks[id][l].us))), geomean_us_each_run: each.map(n3), times_tock: n3(geo(ids.map((id) => tasks[id][l].us / tasks[id].tock.us))), fastest_on: ids.filter((id) => LANGS.every((m) => tasks[id][l].us <= tasks[id][m].us)), slower_than_tock_on: ids.filter((id) => tasks[id][l].us > tasks[id].tock.us).length, build_ms: of("build"), binary_bytes: of("bytes"), stripped_bytes: of("stripped") }];
  }));
  return { languages, tasks };
}
function show(r) {
  const row = (c) => console.log(`| ${c.join(" | ")} |`), ls = Object.keys(r.languages);
  row(["Language", "Microseconds an input, geometric mean", "Each run", "Time against tock", "Fastest on", "Build, ms", "Binary, KB", "Stripped, KB"]); row(Array(8).fill("---"));
  for (const [l, x] of Object.entries(r.languages)) row([l, x.geomean_us.toFixed(3), x.geomean_us_each_run.map((y) => y.toFixed(3)).join(", "), x.times_tock.toFixed(2), x.fastest_on.length, x.build_ms ?? "none", x.binary_bytes ? Math.round(x.binary_bytes / 1024) : "none", x.stripped_bytes ? Math.round(x.stripped_bytes / 1024) : "none"]);
  console.log(); row(["Task", ...ls]); row(Array(ls.length + 1).fill("---")); for (const [t, x] of Object.entries(r.tasks)) row([t, ...ls.map((l) => `${x[l].us.toFixed(3)} (${x[l].low.toFixed(3)} to ${x[l].high.toFixed(3)})`)]);
}
if (cmd === "table") show(JSON.parse(text(process.argv[3] ?? "results.json")));
else {
  const all = await make(); console.log(`${all.length} programs, ${all.reduce((n, p) => n + p.inputs, 0)} answers, all right`);
  if (cmd === "time") {
    const v = (c, ...a) => execFileSync(c, a, { encoding: "utf8" }).trim().split("\n")[0], times = [], load = [], started = new Date().toISOString();
    for (let r = 0; r < +runs; r++) { for (let w = 0; loadavg()[0] >= 1 && w < +(process.env.WAIT ?? 600); w += 5) await sleep(5000); const before = loadavg()[0], s = performance.now(); times.push(timing(all)); load.push({ before: n3(before), after: n3(loadavg()[0]), seconds: Math.round((performance.now() - s) / 1000) }); console.log(`run ${r + 1}: ${JSON.stringify(load.at(-1))}`); }
    const r = { date: started.slice(0, 10), started, what: "One algorithm for each task, written by hand by one author (an AI) in every language. tock is the experimental language of bench/, compiled through Rust, not the .tock language.", ...(note ? { note } : {}),
      machine: { cpu: cpus()[0].model, cores: cpus().length, memory_gb: Math.round(totalmem() / 2 ** 30), os: v("uname", "-sr"), shared: true }, load,
      versions: { tock: mark(join(HERE, "..")),  rust: v("rustc", "-V"), blood: v(BLOOD, "--version"), go: v("go", "version"), typescript: `node ${process.version}, types stripped` },
      flags: { tock: rustc.join(" "), rust: rustc.join(" "), blood: "blood build", go: V3 ? "GOAMD64=v3 go build" : "go build", typescript: "none" },
      method: { inputs_per_task: hidden(TASKS[0]).length, repeats: REPS, untimed_repeats: Math.floor(REPS / 5), rounds: ROUNDS, runs: +runs, kept: "best round of each run, median of the runs; low and high are the runs" }, ...summary(all, times, LANGS.filter((l) => l !== "tock-before")) };
    if (BEFORE) { const b = { ...r, versions: { ...r.versions, "tock-before": mark(BEFORE) }, ...summary(all, times, LANGS) }; writeFileSync(join(HERE, "before.json"), JSON.stringify(b, null, 1) + "\n"); show(b); console.log(); }
    writeFileSync(OUT, JSON.stringify(r, null, 1) + "\n"); show(r);
  }
}
