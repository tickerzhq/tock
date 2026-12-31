#!/usr/bin/env node
// A tock program's answer, with a proof that the program gave it. The input stays with you.
//   node proof/prove.mjs seal <input.json> <input.secret.json>          locks an input before its answer is known: publish the fingerprint it prints
//   node proof/prove.mjs prove <program.tock> <input.json> <out.json>   writes the proof, and beside it <out>.secret.json: keep that one
//   node proof/prove.mjs check <out.json> <program.tock>                checks the proof against the program itself, built again here
//   node proof/prove.mjs open <out.json> <input.secret.json>            shows that a secret file is an input the proof was made from
//   node proof/prove.mjs test [inputs]                                  runs the race's programs on the prover's machine against their answers
// `prove` takes more than one input, each with a fingerprint of its own, and the program gets them as a list. An input can be a
// sealed one: the same secret file gives the same fingerprint in every proof, so one part can stay the same in the open.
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
/** Every input through one program on the prover's machine: its fingerprint, and for each input its answer and how many steps it took. With `parts`, an input is a list of so many. */
export const run = (program, inputs, parts = 0) => within((dir) => {
  const [first, ...rest] = sh(host(), ["run", guest(program, join(dir, "guest")), String(parts || 1)], { input: (parts ? inputs.flat() : inputs).map((x) => `${JSON.stringify(x)}\n`).join("") }).trimEnd().split("\n");
  return { id: first.split(" ")[1], answers: rest.map((l) => (l === "stopped" ? { stopped: true } : { cycles: Number(l.split(" ")[0]), text: l.slice(l.indexOf(" ") + 1) })) };
});
const print = (s) => sha256(Buffer.from(s.salt, "hex"), s.input);
/** An input with the 32 random bytes that go in front of it: a sealed one as it is, and any other sealed now. */
const sealed = (x) => (typeof x?.salt === "string" && typeof x.input === "string" ? x : { salt: randomBytes(32).toString("hex"), input: JSON.stringify(x) });
const secret = (f, s) => writeFileSync(f, `${JSON.stringify(s)}\n`, { mode: 0o600 });
const check = (proof, id) => within((dir) => { writeFileSync(join(dir, "p"), Buffer.from(proof, "base64")); let said; try { said = sh(host(), ["check", join(dir, "p"), id], { stdio: ["ignore", "pipe", "ignore"] }).trimEnd(); } catch { console.error("The proof does not hold for this program."); process.exit(1); } const gap = said.indexOf(" "); return { inputs: said.slice(0, gap).split(","), answer: said.slice(gap + 1) }; });

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const [cmd, a, b, ...more] = process.argv.slice(2), json = (f) => JSON.parse(readFileSync(f, "utf8"));
  if (cmd === "seal" && b) { const s = sealed(json(a)); secret(b, s); console.log(print(s)); }
  else if (cmd === "prove" && more.length) within((dir) => {
    const program = readFileSync(a, "utf8"), out = more.pop(), given = [b, ...more].map(json), parts = given.map(sealed), at = (f) => join(dir, f);
    const files = parts.flatMap((p, i) => { writeFileSync(at(`salt${i}`), Buffer.from(p.salt, "hex")); writeFileSync(at(`in${i}`), p.input); return [at(`salt${i}`), at(`in${i}`)]; });
    const [id, ms] = sh(host(), ["prove", guest(program, at("guest")), at("out"), ...files]).trim().split(" "), proof = readFileSync(at("out")).toString("base64"), said = check(proof, id);
    writeFileSync(out, `${JSON.stringify({ program, id, source: source(program), ...said, proof }, null, 1)}\n`);
    parts.forEach((p, i) => { if (p !== given[i]) secret(out.replace(/(\.json)?$/, `${parts.length > 1 ? `.${i + 1}` : ""}.secret.json`), p); });
    console.log(`${said.answer}\nproved in ${(ms / 1000).toFixed(1)} s, ${Buffer.from(proof, "base64").length} bytes`);
  });
  else if (cmd === "check") {
    const p = json(a), id = within((dir) => sh(host(), ["run", guest(readFileSync(b, "utf8"), join(dir, "guest")), "1"], { input: "" }).trim().split(" ")[1]), said = check(p.proof, id);
    console.log(`The program says ${said.answer} for ${said.inputs.length > 1 ? "inputs whose fingerprints are" : "an input whose fingerprint is"} ${said.inputs.join(" and ")}.`);
  } else if (cmd === "open") {
    const p = json(a), said = check(p.proof, p.id), i = said.inputs.indexOf(print(json(b)));
    console.log(i < 0 ? "This is not the input." : said.inputs.length > 1 ? `This is input ${i + 1} of ${said.inputs.length}.` : "This is the input."); process.exitCode = i < 0 ? 1 : 0;
  } else if (cmd === "test") {
    const { TASKS } = await import("../bench/compiler/hand/tasks.mjs"), { hidden, same } = await import("../bench/solve/lib.mjs"), each = Number(a ?? 100); let all = 0;
    for (const t of TASKS) {
      const cases = hidden(t).slice(0, each), inputs = cases.map(([x]) => x), { answers } = run(readFileSync(join(HERE, `../bench/compiler/hand/programs/${t.id}.tock`), "utf8"), inputs);
      cases.forEach(([x, want], i) => { if (answers[i].stopped || !same(JSON.parse(answers[i].text), want)) throw Error(`${t.id}: ${JSON.stringify(x)} gave ${answers[i].text}`); });
      all += inputs.length; console.log(t.id, inputs.length, "right,", Math.round(answers.reduce((n, r) => n + r.cycles, 0) / answers.length), "steps each");
    }
    console.log(all, "answers, all right");
    // The index in day.tock over a made-up day of 215 assets, its weights in one part and the day in the other, against the same sum here.
    let seed = 7; const upTo = (n) => (seed = (seed * 48271) % 2147483647) % n, f = Math.floor, [w1, w2, cap] = [37, 21, 900];
    const day = Array.from({ length: 215 }, () => { const b = 1000 + upTo(9e6); return [b + upTo(b * 3), upTo(2000) - 1000, Array.from({ length: 30 }, () => b + upTo(b))]; });
    const want = day.map(([now, move, past]) => {
      const times = Math.min(cap, f((now * 100 * past.length) / (past.reduce((a, b) => a + b) + 1))), up = past.filter((v) => v < now).length;
      return f((f((w1 * times * 100) / cap) + f((w2 * up * 100) / past.length) + f(((100 - w1 - w2) * Math.min(cap, Math.abs(move)) * 100) / cap)) / 100);
    });
    const [got] = run(readFileSync(join(HERE, "day.tock"), "utf8"), [[[w1, w2, cap], day]], 2).answers;
    if (got.text !== JSON.stringify(want)) throw Error(`day.tock gave ${got.text ?? "nothing"}`);
    console.log("day.tock", want.length, "right,", got.cycles, "steps");
    // Each part is read by itself. One written to take in the next, or to hold two values, still fills only its own place.
    within((dir) => {
      const echo = guest("fn main(input) { return input }", join(dir, "guest"));
      const said = (...parts) => sh(host(), ["run", echo, String(parts.length)], { input: parts.map((p) => `${p}\n`).join(""), stdio: ["pipe", "pipe", "ignore"] }).split("\n")[1];
      const own = [["[1]", "[2]", "[[1],[2]]"], ["1", "2", "3", "[1,2,3]"]], tricks = [["1,9", "2"], ["1]", "2"], ["[1,", "2]"], ['"a', 'b"'], ["", "2"]];
      for (const t of own) { const want = t.pop(), got = said(...t); if (got.slice(got.indexOf(" ") + 1) !== want) throw Error(`${t} gave ${got}`); }
      for (const t of tricks) { const got = said(...t); if (got !== "stopped" && JSON.parse(got.slice(got.indexOf(" ") + 1))[1] !== 2) throw Error(`${t} gave ${got}`); }
      console.log(own.length, "inputs in parts, right, and", tricks.length, "parts that reach past their own place, none of them does");
    });
  } else { console.error("seal | prove | check | open | test"); process.exitCode = 1; }
}
