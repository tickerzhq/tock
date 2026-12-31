#!/usr/bin/env node
// Two versions of tock's compiler and C, in turns, on the 14 tasks one folder up and on the ten programs here. For work on the compiler: hand/wide is the run whose numbers are given out.
//   BEFORE=<folder with another compile.mjs, types.mjs and rt.rs> node bench/compiler/hand/fresh/time.mjs time [hand|fresh|task..]    best of ROUNDS (15) rounds of REPS (300) passes, in turns
//   BEFORE=... node bench/compiler/hand/fresh/time.mjs count [hand|fresh|task..]                                                         instructions an input, counted by valgrind: the same on a busy machine
// Every answer is held to the task's own, or for the programs here to the interpreter's, before anything is measured. JSON=<file> writes the numbers down too. Everything is built in WORK.
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { loadavg } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vm from "node:vm";
import { execute, hidden, same } from "../../../solve/lib.mjs";
import { INTERPRETER } from "../../tock.mjs";
import { TASKS as HAND } from "../tasks.mjs";
import GLUE from "../wide/glue.mjs";
import { given, lines, plain, TYPED, value } from "../wide/schema.mjs";
import { TASKS as FRESH, inputs } from "./tasks.mjs";
const HERE = new URL("./", import.meta.url).pathname, NOW = join(HERE, "../.."), WORK = resolve(process.env.WORK ?? join(HERE, "../../../../target/fresh")), ROUNDS = +(process.env.ROUNDS ?? 15), REPS = +(process.env.REPS ?? 300), GCC = process.env.GCC ?? (existsSync("/opt/langs/gcc/bin/gcc") ? "/opt/langs/gcc/bin/gcc" : "gcc");
const [cmd, ...only] = process.argv.slice(2), read = (...p) => readFileSync(join(...p), "utf8"), wants = (t, set) => !only.length || only.includes(set) || only.includes(t.id);
const jobs = [
  ...HAND.filter((t) => wants(t, "hand")).map((t) => { const h = hidden(t); return { id: t.id, set: "hand", dir: join(HERE, "../programs"), form: TYPED[t.id], xs: h.map((x) => x[0]), want: h.map((x) => x[1]), lines: (x) => given(t.id, true, x), plain: (o) => plain(t.id, true, o) }; }),
  ...FRESH.filter((t) => wants(t, "fresh")).map((t) => ({ id: t.id, set: "fresh", dir: join(HERE, "programs"), form: t.form, xs: inputs(t), want: null, lines: (x) => lines(t.form[0], (t.typed ?? ((x) => x))(x)), plain: t.plain ?? ((o) => o) })),
];
const sh = (d, c, ...a) => { const r = spawnSync(c, a, { cwd: d, encoding: "utf8", maxBuffer: 1 << 28 }); if (r.status !== 0) throw new Error(`${c} ${a.join(" ")} in ${d}: ${r.error?.message ?? ""} ${r.stdout}${r.stderr}`.slice(0, 4000)); return r; };
const ways = [...(process.env.BEFORE ? [["before", resolve(process.env.BEFORE)]] : []), ["tock", NOW], ["c", null]], compilers = new Map();
for (const [w, at] of ways) if (at) compilers.set(w, await import(pathToFileURL(join(at, "compile.mjs"))));
/** Builds a program unless the same one is there, and holds it to what it should answer. */
function make(j, [way, at]) {
  const d = join(WORK, `${j.id}-${way}`); mkdirSync(d, { recursive: true }); let files, build;
  if (at) { const c = compilers.get(way), warm = "a[3].parse::<usize>().unwrap()"; files = { "prog.rs": c.rust(c.parserOf(INTERPRETER, vm)(read(j.dir, `${j.id}.tock`))), "rt.rs": read(at, "rt.rs"), "main.rs": (existsSync(join(at, "main.tock.rs")) ? read(at, "main.tock.rs") : read(HERE, "../harness/main.tock.rs")).replace(/reps \/ 5\b/, warm), "in.txt": JSON.stringify(j.xs) }; build = ["rustc", "--edition=2024", "-O", "-g", "-Awarnings", "-o", "prog", "main.rs"]; }
  else { const own = read(j.dir, `${j.id}.c`); files = { "prog.c": own, "main.c": (/\brelease\(/.test(own) ? "#define RELEASE release\n" : "#define RELEASE(o)\n") + read(HERE, "../wide/harness/main.c").replace("/*GLUE*/", () => GLUE.c(j.form)), "table.h": read(HERE, "../programs/table.h"), "in.txt": [j.xs.length, ...j.xs.flatMap(j.lines), ""].join("\n") }; build = [GCC, "-std=gnu23", "-O3", "-o", "prog", "main.c"]; }
  const key = createHash("sha256").update(JSON.stringify([files, build])).digest("hex"), was = join(d, "key"); if (existsSync(was) && readFileSync(was, "utf8") === key) return d;
  for (const [f, s] of Object.entries(files)) writeFileSync(join(d, f), s); sh(d, ...build); sh(d, "./prog", "in.txt", "1", "1");
  const rows = at ? JSON.parse(read(d, "out.json")).rows : (() => { const ls = read(d, "rows.txt").split("\n").slice(0, -1), i = { i: 0 }; return value({ list: j.form[1] }, ls, i).map(j.plain); })();
  j.want ??= execute([0, 1, 2, 3, 4, 5, 6, 7].map((k) => ({ source: INTERPRETER, call: "run(JSON.parse(__p),JSON.parse(JSON.parse(__i)))", program: JSON.stringify(read(j.dir, `${j.id}.tock`)), inputs: j.xs.filter((_, i) => i >> 3 === k).map((x) => JSON.stringify(x)) })).filter((x) => x.inputs.length)).flat().map((r) => r.ok);
  const wrong = j.xs.findIndex((_, i) => !same(rows[i], j.want[i])); if (wrong >= 0) throw new Error(`${j.id} ${way} is wrong on ${JSON.stringify(j.xs[wrong])}: ${JSON.stringify(rows[wrong])}, not ${JSON.stringify(j.want[wrong])}`);
  writeFileSync(was, key); return d;
}
const names = ways.map((w) => w[0]), at = jobs.map((j) => { const ds = ways.map((w) => make(j, w)); process.stderr.write(`${j.id} `); return ds; }), out = {}; process.stderr.write("built, every answer right\n");
if (cmd === "time") {
  const best = jobs.map(() => names.map(() => Infinity)), l = loadavg()[0];
  // Three languages in turns, each time starting with another one, so that what slows the machine for a while slows all of them.
  for (let r = 0; r < ROUNDS; r++) jobs.forEach((j, i) => names.forEach((_, k0) => { const k = (k0 + r) % names.length, d = at[i][k]; sh(d, "./prog", "in.txt", String(REPS), String(Math.floor(REPS / 5))); const ns = ways[k][1] ? JSON.parse(read(d, "out.json")).ns : +read(d, "ns.txt"); best[i][k] = Math.min(best[i][k], ns / REPS / j.xs.length); }));
  jobs.forEach((j, i) => { out[j.id] = Object.fromEntries(names.map((n, k) => [n, best[i][k]])); }); console.log(`best of ${ROUNDS} rounds of ${REPS} passes, nanoseconds an input; load ${l.toFixed(2)} before, ${loadavg()[0].toFixed(2)} after`);
} else if (cmd === "count") {
  // What starting and reading take is the same in both runs, and drops out.
  const ir = (d, n) => +sh(d, "valgrind", "--tool=none", "--version").status || +sh(d, "valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null", "--main-stacksize=8388608", "--max-stackframe=2000000000", "./prog", "in.txt", String(n), "0").stderr.match(/Collected : (\d+)/)[1];
  jobs.forEach((j, i) => { out[j.id] = Object.fromEntries(names.map((n, k) => [n, (ir(at[i][k], 12) - ir(at[i][k], 2)) / 10 / j.xs.length])); }); console.log("instructions an input, reading it included");
} else if (cmd !== "check") throw new Error("time, count or check");
for (const set of cmd === "check" ? [] : ["hand", "fresh"]) {
  const js = jobs.filter((j) => j.set === set), gm = (f) => Math.exp(js.reduce((s, j) => s + Math.log(f(out[j.id])), 0) / js.length); if (!js.length) continue;
  const row = (id, o) => console.log(id.padEnd(12), ...names.map((n) => o[n].toFixed(1).padStart(9)), ...names.filter((n) => n !== "c").map((n) => (o[n] / o.c).toFixed(3).padStart(12)));
  console.log(set.padEnd(12), ...names.map((n) => n.padStart(9)), ...names.filter((n) => n !== "c").map((n) => `${n}/c`.padStart(12))); js.forEach((j) => row(j.id, out[j.id])); row("geomean", Object.fromEntries(names.map((n) => [n, gm((o) => o[n])])));
}
if (process.env.JSON) writeFileSync(process.env.JSON, JSON.stringify(out, null, 1) + "\n");
// `time fresh` with nothing to compare against is the run whose numbers are given out: what the site and hand/wide say of programs the compiler was not worked on with.
if (cmd === "time" && only.join() === "fresh" && !process.env.BEFORE) writeFileSync(join(HERE, "results.json"), JSON.stringify({ date: new Date().toISOString().slice(0, 10), what: `nanoseconds an input, best of ${ROUNDS} rounds of ${REPS} passes, tock and C in turns`, load: +loadavg()[0].toFixed(2), tasks: out }, null, 1) + "\n");
