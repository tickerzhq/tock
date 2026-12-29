#!/usr/bin/env node
// Compiles a tock program to a native one, and runs it. Needs rustc.
//   node bench/compiler/tock.mjs build <program> <out>       the program, compiled
//   node bench/compiler/tock.mjs run <program> <input.json>  compile, run once, print the answer
//   node bench/compiler/tock.mjs quick <program> <out>       with the runtime made ahead: several times sooner. On Linux for x86-64 `build` does the same. `run` uses it.
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import vm from "node:vm";
import { parserOf, rust } from "./compile.mjs";
const HERE = new URL("./", import.meta.url).pathname, raw = readFileSync(join(HERE, "../solve/runs/g1b/proposal.raw.md"), "utf8");
/** The interpreter whose language this compiles, as the model that wrote it left it. */
export const INTERPRETER = `${raw.match(/^```(?:js|javascript)\n([\s\S]*?)\n```/m)[1]}\n`;
export const compile = (program, how) => rust(parserOf(INTERPRETER, vm)(program), how);
const read = (f) => readFileSync(join(HERE, f), "utf8"), RUSTC = ["--edition=2024", "-O", "-Awarnings"];
/** On Linux for x86-64 a program is made without Rust's standard library: bare.rs has what it needs of the system. Elsewhere, or with TOCK_STD=1, it is made with it. */
export const BARE = process.platform === "linux" && process.arch === "x64" && !process.env.TOCK_STD;
/** Nothing is looked up or moved when the program starts, no tables for unwinding, and only what is used is kept. Up to four parts are made into machine code side by side. */
export const BARE_FLAGS = [...RUSTC, "--cfg", "bare", "-Cpanic=abort", "-Crelocation-model=static", "-Cforce-unwind-tables=no", "-Ccodegen-units=4", "-Clto=off", "-Cstrip=symbols", "-Clinker=ld", "-Clinker-flavor=ld", "-Clink-arg=--gc-sections", "-Clink-arg=-znoexecstack", `-Clink-arg=-T${join(HERE, "bare.ld")}`];
let at; /** rustc itself, and not rustup's stand-in for it, which looks for it anew each time. */
export const rustcPath = () => (at ??= join(execFileSync("rustc", ["--print", "sysroot"], { encoding: "utf8" }).trim(), "bin/rustc"));
const rustc = (cwd, ...a) => execFileSync(rustcPath(), a, { cwd, stdio: ["ignore", "ignore", "inherit"] });
const within = (name, work) => { const dir = mkdtempSync(join(tmpdir(), name)); try { return work(dir); } finally { rmSync(dir, { recursive: true, force: true }); } };
/** The runtime as a library, with `more` at its end. Built once for each version of it and of rustc, then kept. */
export function runtime(more = "", bare = BARE) {
  const flags = bare ? [...BARE_FLAGS.filter((f) => !/link|strip|codegen-units/.test(f)), "-Ccodegen-units=1"] : RUSTC, files = { "rt.rs": `${read("rt.rs")}\n${more}`, ...(bare ? { "bare.rs": read("bare.rs") } : {}) };
  const kept = join(process.env.XDG_CACHE_HOME ?? join(homedir(), ".cache"), "tock", createHash("sha256").update(JSON.stringify([files, flags])).update(execFileSync(rustcPath(), ["-vV"])).digest("hex").slice(0, 32)), lib = join(kept, "librt.rlib");
  if (!existsSync(lib)) {
    mkdirSync(kept, { recursive: true }); const dir = mkdtempSync(join(kept, "new-"));
    // Moved into place whole, so two builds at once never see half a library.
    try { for (const [f, s] of Object.entries(files)) writeFileSync(join(dir, f), s); rustc(dir, ...flags, "--crate-type", "rlib", "--crate-name", "rt", "rt.rs", "-o", "librt.rlib"); renameSync(join(dir, "librt.rlib"), lib); } finally { rmSync(dir, { recursive: true, force: true }); }
  }
  return lib;
}
export function build(program, out, bare = BARE) {
  if (bare) return quick(program, out);
  within("tock-", (dir) => { writeFileSync(join(dir, "prog.rs"), compile(program)); for (const f of ["rt.rs", "main.rs"]) copyFileSync(join(HERE, f), join(dir, f)); rustc(dir, ...RUSTC, "-o", resolve(out), "main.rs"); });
}
/** The part that reads inputs is made ahead with the runtime, so that only the program is left to compile. */
export function quick(program, out, bare = BARE) {
  const main = read("main.rs"), go = main.slice(main.indexOf("fn split")).replace("fn go() {", "fn go(p: &'static Program) {").replace("prog::PROGRAM", "p").replaceAll("rt::", "");
  const lib = runtime(bare ? read("main.bare.rs") : `pub fn start(p: &'static Program) { std::thread::Builder::new().stack_size(1 << 30).spawn(move || go(p)).unwrap().join().unwrap() }\n${go}`, bare);
  const own = bare ? `#![no_std]\n#![no_main]\nextern crate core as std;\nextern crate rt;\n#[path = "prog.rs"] mod prog;\n#[unsafe(no_mangle)] extern "C" fn tock_main() { rt::start(&prog::PROGRAM) }\n` : `extern crate rt;\n#[path = "prog.rs"] mod prog;\nfn main() { rt::start(&prog::PROGRAM) }\n`;
  within("tock-", (dir) => { writeFileSync(join(dir, "prog.rs"), compile(program)); writeFileSync(join(dir, "main.rs"), `#![allow(warnings)]\n${own}`); rustc(dir, ...(bare ? BARE_FLAGS : RUSTC), "--extern", `rt=${lib}`, "-o", resolve(out), "main.rs"); });
}
if (process.argv[1] === new URL(import.meta.url).pathname) {
  const [cmd, program, x] = process.argv.slice(2);
  if (cmd === "build") build(readFileSync(program, "utf8"), x);
  else if (cmd === "quick") quick(readFileSync(program, "utf8"), x);
  else if (cmd === "run") {
    const dir = mkdtempSync(join(tmpdir(), "tock-"));
    try { quick(readFileSync(program, "utf8"), join(dir, "prog")); writeFileSync(join(dir, "in.json"), JSON.stringify([JSON.parse(readFileSync(x, "utf8"))])); execFileSync("./prog", ["in.json", "0"], { cwd: dir }); const o = JSON.parse(readFileSync(join(dir, "out.json"), "utf8")); if (o.unsupported) throw new Error(`not compiled: ${o.unsupported}`); if ("ok" in o.rows[0]) console.log(JSON.stringify(o.rows[0].ok)); else { console.error("the program stopped"); process.exitCode = 1; } } finally { rmSync(dir, { recursive: true, force: true }); }
  } else throw new Error("build, quick or run");
}
