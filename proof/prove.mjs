#!/usr/bin/env node
// A tock program's answer, with a proof that the program gave it. The input stays with you.
//   node proof/prove.mjs prove <program.tock> <input.json> <out.json>   writes the proof, and beside it <out>.secret.json: keep that one
//   node proof/prove.mjs check <out.json> <program.tock>                checks the proof against the program itself, built again here
//   node proof/prove.mjs open <out.json> <out>.secret.json              shows that a secret file is the input the proof was made from
//   node proof/prove.mjs test [inputs]                                  runs the race's programs on the prover's machine against their answers
// Needs Rust with the nightly below and its rust-src. Proving takes about a minute and 1.5 GB of memory.
import { createHash, randomBytes } from "node:crypto";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { compile } from "../bench/compiler/tock.mjs";
const HERE = new URL("./", import.meta.url).pathname, TARGET = "riscv32im-risc0-zkvm-elf";
/** The compiler a program's fingerprint depends on. Another version of it gives another fingerprint for the same program. */
export const NIGHTLY = "nightly-2026-12-28", COMMIT = "69d1f356ef897d81becf3a29c0cfa47f9e467a63";
const sh = (cmd, args, opts = {}) => execFileSync(cmd, args, { encoding: "utf8", maxBuffer: 2 ** 28, stdio: ["pipe", "pipe", "inherit"], ...opts });
const sha256 = (...parts) => parts.reduce((h, p) => h.update(p), createHash("sha256")).digest("hex");

/** The program for the prover's machine. No path of this machine is left in it, so it is the same file wherever it is made. */
export function guest(program, out) {
  const chain = process.env.TOCK_NIGHTLY ?? NIGHTLY, dir = join(HERE, "guest"), root = sh("rustc", [`+${chain}`, "--print", "sysroot"]).trim();
  if (!sh("rustc", [`+${chain}`, "-vV"]).includes(COMMIT)) throw Error(`${chain} is not the compiler of ${NIGHTLY}`);
  writeFileSync(join(dir, "src/prog.rs"), compile(program, { guess: false }));
  const flags = [`--remap-path-prefix=${process.env.CARGO_HOME ?? join(homedir(), ".cargo")}=/cargo`, `--remap-path-prefix=${root}=/rust`, `--remap-path-prefix=${join(HERE, "..")}=/tock`,
    "-Cpasses=lower-atomic", "-Clink-arg=-Ttext=0x00200800", "-Clink-arg=--fatal-warnings", "-Cpanic=abort", '--cfg=getrandom_backend="custom"'];
  sh("cargo", [`+${chain}`, "build", "--quiet", "--locked", "--release", "--target", TARGET, "-Zbuild-std=std,panic_abort", "-Zbuild-std-features=compiler-builtins-mem"],
    { cwd: dir, env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") } });
  copyFileSync(join(dir, "target", TARGET, "release/tockguest"), out);
  return out;
}
/** What a program's fingerprint is made from, besides the Rust compiler. When this changes, a proof made before no longer names the same program. */
export const source = (program) => sha256(compile(program, { guess: false }), ...["../bench/compiler/rt.rs", "guest/src/main.rs", "guest/Cargo.toml", "guest/Cargo.lock"].map((f) => readFileSync(join(HERE, f))), COMMIT);
let made;
/** The program that proves and checks. Built once. */
export const host = () => (made ??= (sh("cargo", ["build", "--quiet", "--locked", "--release"], { cwd: join(HERE, "host") }), join(HERE, "host/target/release/tockproof")));
const within = (work) => { const dir = mkdtempSync(join(tmpdir(), "tock-proof-")); try { return work(dir); } finally { rmSync(dir, { recursive: true, force: true }); } };
/** Every input through one program on the prover's machine: its fingerprint, and for each input its answer and how many steps it took. */
export const run = (program, inputs) => within((dir) => {
  const [first, ...rest] = sh(host(), ["run", guest(program, join(dir, "guest"))], { input: inputs.map((x) => `${JSON.stringify(x)}\n`).join("") }).trimEnd().split("\n");
  return { id: first.split(" ")[1], answers: rest.map((l) => (l === "stopped" ? { stopped: true } : { cycles: Number(l.split(" ")[0]), text: l.slice(l.indexOf(" ") + 1) })) };
});
const check = (proof, id) => within((dir) => { writeFileSync(join(dir, "p"), Buffer.from(proof, "base64")); let said; try { said = sh(host(), ["check", join(dir, "p"), id], { stdio: ["ignore", "pipe", "ignore"] }).trimEnd(); } catch { console.error("The proof does not hold for this program."); process.exit(1); } return { input: said.slice(0, 64), answer: said.slice(65) }; });

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const [cmd, a, b, c] = process.argv.slice(2), json = (f) => JSON.parse(readFileSync(f, "utf8"));
  if (cmd === "prove") within((dir) => {
    const program = readFileSync(a, "utf8"), input = JSON.stringify(json(b)), salt = randomBytes(32), at = (f) => join(dir, f);
    writeFileSync(at("in"), input); writeFileSync(at("salt"), salt);
    const [id, ms] = sh(host(), ["prove", guest(program, at("guest")), at("in"), at("salt"), at("out")]).trim().split(" "), proof = readFileSync(at("out")).toString("base64"), said = check(proof, id);
    writeFileSync(c, `${JSON.stringify({ program, id, source: source(program), ...said, proof }, null, 1)}\n`);
    writeFileSync(c.replace(/(\.json)?$/, ".secret.json"), `${JSON.stringify({ salt: salt.toString("hex"), input })}\n`, { mode: 0o600 });
    console.log(`${said.answer}\nproved in ${(ms / 1000).toFixed(1)} s, ${Buffer.from(proof, "base64").length} bytes`);
  });
  else if (cmd === "check") {
    const p = json(a), id = within((dir) => sh(host(), ["run", guest(readFileSync(b, "utf8"), join(dir, "guest"))], { input: "" }).trim().split(" ")[1]), said = check(p.proof, id);
    console.log(`The program says ${said.answer} for an input whose fingerprint is ${said.input}.`);
  } else if (cmd === "open") {
    const p = json(a), s = json(b), said = check(p.proof, p.id), same = sha256(Buffer.from(s.salt, "hex"), s.input) === said.input;
    console.log(same ? "This is the input." : "This is not the input."); process.exitCode = same ? 0 : 1;
  } else if (cmd === "test") {
    const { TASKS } = await import("../bench/compiler/hand/tasks.mjs"), { hidden, same } = await import("../bench/solve/lib.mjs"), each = Number(a ?? 100); let all = 0;
    for (const t of TASKS) {
      const cases = hidden(t).slice(0, each), inputs = cases.map(([x]) => x), { answers } = run(readFileSync(join(HERE, `../bench/compiler/hand/programs/${t.id}.tock`), "utf8"), inputs);
      cases.forEach(([x, want], i) => { if (answers[i].stopped || !same(JSON.parse(answers[i].text), want)) throw Error(`${t.id}: ${JSON.stringify(x)} gave ${answers[i].text}`); });
      all += inputs.length; console.log(t.id, inputs.length, "right,", Math.round(answers.reduce((n, r) => n + r.cycles, 0) / answers.length), "steps each");
    }
    console.log(all, "answers, all right");
  } else { console.error("prove | check | open | test"); process.exitCode = 1; }
}
