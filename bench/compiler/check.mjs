#!/usr/bin/env node
// The compiled program must do what the interpreter does: the same answer, or a stop where it stops.
//   node bench/compiler/check.mjs cases [from] [to]   programs written to be hard (cases.mjs)
//   node bench/compiler/check.mjs models [from] [to]  programs models wrote in the thinking test and in bench/gpu's run, on every hidden input
// Everything runs in bubblewrap. Exits 1 on any difference. On Linux for x86-64 the programs are made without Rust's standard library, as tock.mjs makes them; TOCK_STD=1 checks the ones made with it.
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { spawn, spawnSync } from "node:child_process";
import { gunzipSync } from "node:zlib";
import { availableParallelism, tmpdir } from "node:os";
import { join } from "node:path";
import vm from "node:vm";
import { SOLVE } from "../gpu/lib.mjs";
import { program } from "../loop/langs.mjs";
import { taskOf } from "../loop/kit.mjs";
import cases from "./cases.mjs";
import { parserOf } from "./compile.mjs";
import { BARE, BARE_FLAGS, INTERPRETER, compile, runtime, rustcPath } from "./tock.mjs";
const BATCH = 150, HERE = new URL("./", import.meta.url).pathname, { execute, hidden, same } = await import(join(SOLVE, "lib.mjs"));

/** Every program of the redesigned language in the saved answers that parses, once: [name, program, inputs]. */
export function models() {
  const read = (f) => gunzipSync(readFileSync(f)).toString().trim().split("\n").map((l) => JSON.parse(l)), all = new Map(), parse = parserOf(INTERPRETER, vm);
  const add = (r) => { const p = program(r); if (!p?.trim() || all.has(r.task + p)) return; try { parse(p); } catch { return; } all.set(r.task + p, [r.task, p]); };
  read(join(HERE, "../loop/runs/think/answers.jsonl.gz")).filter((r) => r.arm === "g1b").forEach(add);
  const gpu = join(HERE, "../gpu/runs/bedrock-full"); for (const f of readdirSync(gpu).filter((f) => f.endsWith(".gz")).sort()) for (const r of read(join(gpu, f)).slice(1)) { const [arm, task] = r.prompt.split("/"); if (arm === "g1b") add({ ...r, task }); }
  return [...all.values()];
}
/**
 * JSON in ASCII alone. The frozen jail of bench/solve joins its input chunk by chunk as text, so a character of several bytes that falls on the border of two
 * chunks is lost. It happened once in CI, and looked like a difference.
 */
const ascii = (x) => JSON.stringify(x).replace(/[\u007f-\uffff]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, "0")}`);
/**
 * Compiles many programs into one, runs each on its inputs, and holds the results against the interpreter's. Each input is run from every copy of the program
 * (see `One` in rt.rs), since a wrong guess about one input would else hide the copy that guesses from all that follow it. All must say the same.
 */
export function check(list) {
  const dir = mkdtempSync(join(tmpdir(), "check-")), jobs = [], out = { programs: list.length, same: 0, stops: 0, different: [] };
  try {
    // The interpreter gives up on a program after three slow inputs, so it gets two at a time.
    for (const [, p, xs] of list) for (let i = 0; i < xs.length; i += 2) jobs.push({ source: INTERPRETER, call: "run(JSON.parse(__p),JSON.parse(JSON.parse(__i)))", program: ascii(p), inputs: xs.slice(i, i + 2).map(ascii) });
    const want = []; for (let i = 0; i < jobs.length; i += 500) want.push(...execute(jobs.slice(i, i + 500)).flat());
    list.forEach(([, p, xs], i) => { writeFileSync(join(dir, `p${i}.rs`), compile(p).replace("crate::rt", "rt")); writeFileSync(join(dir, `i${i}.json`), JSON.stringify(xs)); });
    const split = readFileSync(join(HERE, "main.rs"), "utf8").match(/fn split[\s\S]*?\n}\n/)[0];
    writeFileSync(join(dir, "main.rs"), `#![allow(warnings)]\n${list.map((_, i) => `mod p${i};`).join("\n")}\nfn main() { std::thread::Builder::new().stack_size(1 << 30).spawn(go).unwrap().join().unwrap() }\n${split}fn go() { unsafe { let ps: &[&rt::Program] = &[${list.map((_, i) => `&p${i}::PROGRAM`).join(", ")}]; for (i, p) in ps.iter().enumerate() { let f = std::fs::read(format!("i{i}.json")).unwrap(); let order = p.order(); for r in split(&f) { let order = match &order { Ok(o) => o, Err(u) => { println!("{i} U {u}"); continue } }; let most = order.iter().map(|m| m.ways.len()).max().unwrap(); let mut said: Vec<String> = vec![]; for way in 0..most { for m in order { m.at.store(way.min(m.ways.len() - 1), std::sync::atomic::Ordering::Relaxed) } rt::reset(); rt::FAR = false; said.push(match rt::Program::run(order, rt::from_json(r), r) { Ok(v) => format!("O {}", String::from_utf8(rt::to_json(v)).unwrap()), Err(None) => "E".into(), Err(Some(u)) => format!("U {u}") }) } if said.iter().all(|s| *s == said[0]) { println!("{i} {}", said[0]) } else { println!("{i} D {}", said.join(" | ")) } } } } }\n`);
    if (BARE) writeFileSync(join(dir, "main.rs"), `#![allow(warnings)]\n#![no_std]\n#![no_main]\nextern crate core as std;\nextern crate rt;\nuse rt::{V, One, sys::{self, Vec}};\n${list.map((_, i) => `mod p${i};`).join("\n")}\n${readFileSync(join(HERE, "main.bare.rs"), "utf8").match(/fn split[\s\S]*?\n}\n/)[0]}static PS: &[&rt::Program] = &[${list.map((_, i) => `&p${i}::PROGRAM`).join(", ")}];
/// One line for each result: the number of the program, and what it said.
fn say(out: &mut Vec<u8>, i: usize, what: &[u8]) { out.extend_from_slice(&rt::to_json(V::Num(i as i64))); out.push(b' '); out.extend_from_slice(what); out.push(b'\\n') }
#[unsafe(no_mangle)] extern "C" fn tock_main() { unsafe { let mut out = Vec::new(); for (i, p) in PS.iter().enumerate() {
  let mut name = Vec::new(); name.push(b'i'); name.extend_from_slice(&rt::to_json(V::Num(i as i64))); name.extend_from_slice(b".json"); let f = std::mem::ManuallyDrop::new(sys::read(&name)); let f: &'static [u8] = std::slice::from_raw_parts(f.as_ptr(), f.len());
  let order = p.order(); for r in split(f).iter() { let order = match &order { Ok(o) => o, Err(u) => { let mut s = Vec::new(); s.extend_from_slice(b"U "); s.extend_from_slice(u.as_bytes()); say(&mut out, i, &s); continue } };
    let most = order.iter().map(|m| m.ways.len()).max().unwrap_or(0); let mut first: Vec<u8> = Vec::new(); let mut all_same = true;
    for way in 0..most { for m in order.iter() { m.at.store(way.min(m.ways.len() - 1), std::sync::atomic::Ordering::Relaxed) } rt::reset(); rt::FAR = false; let mut s = Vec::new(); match rt::Program::run(order, rt::from_json(r), r) { Ok(v) => { s.extend_from_slice(b"O "); s.extend_from_slice(&rt::to_json(v)) } Err(None) => s.extend_from_slice(b"E stopped"), Err(Some(u)) => { s.extend_from_slice(b"U "); s.extend_from_slice(u.as_bytes()) } } if way == 0 { first = s } else if *s != *first { all_same = false } }
    say(&mut out, i, if all_same { &first } else { b"D the copies differ" }) } } sys::print(&out) } }\n`);
    const rustc = (...a) => { const r = spawnSync("rustc", ["--edition=2024", "-O", "-Awarnings", ...a], { cwd: dir, encoding: "utf8" }); if (r.status) throw new Error(r.stderr.slice(0, 2000)); };
    if (BARE) { const r = spawnSync(rustcPath(), [...BARE_FLAGS, "--extern", `rt=${runtime()}`, "main.rs", "-o", "prog"], { cwd: dir, encoding: "utf8" }); if (r.status) throw new Error(r.stderr.slice(0, 2000)); }
    else { rustc("--crate-type", "rlib", "--crate-name", "rt", join(HERE, "rt.rs"), "-o", "librt.rlib"); rustc("-Ccodegen-units=16", "--extern", "rt=librt.rlib", "main.rs", "-o", "prog"); }
    const r = spawnSync("bwrap", ["--unshare-all", "--die-with-parent", "--clearenv", ...["/usr", "/bin", "/lib", "/lib64"].flatMap((p) => ["--ro-bind-try", p, p]), "--ro-bind", dir, "/d", "--chdir", "/d", "./prog"], { encoding: "utf8", maxBuffer: 1 << 30, timeout: 600000 });
    if (r.status !== 0) throw new Error(`the compiled programs did not finish: ${r.status ?? r.signal} ${r.stderr.slice(0, 500)}`);
    const got = list.map(() => []); for (const l of r.stdout.trim().split("\n")) { const [i, k] = l.split(" ", 2); got[i].push([k, l.slice(i.length + 3)]); }
    let at = 0; list.forEach(([name, , xs], i) => xs.forEach((x, j) => { const w = want[at++], g = got[i][j] ?? ["missing"], ok = "ok" in w; if (ok ? g[0] === "O" && same(w.ok, JSON.parse(g[1])) : g[0] === "E") { out.same++; if (!ok) out.stops++; } else out.different.push({ name, input: x, interpreter: w, compiled: g.join(" ").slice(0, 200) }); }));
    return out;
  } finally { rmSync(dir, { recursive: true, force: true }); }
}
/** The cases, 150 programs at a time, a process for each core: every batch is compiled and run by itself anyway. */
async function parts(n) {
  const sum = { programs: 0, same: 0, stops: 0, different: 0 }, starts = Array.from({ length: Math.ceil(n / BATCH) }, (_, i) => i * BATCH);
  const one = (from) => new Promise((ok, no) => { const p = spawn(process.execPath, [new URL(import.meta.url).pathname, "cases", from, from + BATCH], { stdio: ["ignore", "pipe", "inherit"] }); let out = ""; p.stdout.on("data", (x) => (out += x)); p.on("close", () => {
    const m = out.match(/^(\d+) programs: (\d+) results the same, (\d+) of them stops, (\d+) different$/m); if (!m) return no(new Error(`the cases from ${from} were not all checked\n${out}`));
    process.stdout.write(out.slice(0, m.index)); Object.keys(sum).forEach((k, i) => (sum[k] += +m[i + 1])); ok(); }); });
  await Promise.all(Array.from({ length: availableParallelism() }, async () => { while (starts.length) await one(starts.shift()); }));
  if (sum.programs !== n) throw new Error(`${sum.programs} of ${n} cases were checked`);
  return sum;
}
if (process.argv[1] === new URL(import.meta.url).pathname) {
  const [cmd, from, to] = process.argv.slice(2), list = cmd === "cases" ? cases.slice(+(from ?? 0), to && +to) : models().slice(+(from ?? 0), to && +to).map(([t, p]) => [t, p, hidden(taskOf(t)).map((h) => h[0])]);
  let sum = { programs: 0, same: 0, stops: 0, different: 0 };
  if (cmd === "cases" && from === undefined) sum = await parts(list.length);
  else for (let i = 0; i < list.length; i += BATCH) { const r = check(list.slice(i, i + BATCH)); sum.programs += r.programs; sum.same += r.same; sum.stops += r.stops; sum.different += r.different.length; for (const d of r.different.slice(0, 5)) console.log(JSON.stringify(d).slice(0, 500)); }
  console.log(`${sum.programs} programs: ${sum.same} results the same, ${sum.stops} of them stops, ${sum.different} different`); process.exitCode = sum.different ? 1 : 0;
}
