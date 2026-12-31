// The mark that talks on the home page: run/voice.tock with the film's own kit in front of it, compiled by tock to WebAssembly.
// Writes public/voice.wasm, one still of each speaker for a page that has not loaded it yet, and src/generated/voice.json,
// which names what they were made from. scripts/voice.test.mjs fails when any of them is stale. Needs rustc with
// wasm32-unknown-unknown and is run by hand (npm run voice): what it writes is committed, so a build needs no Rust.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { compile } from "../../bench/compiler/tock.mjs";
import { program as film } from "../../film/launch/program.mjs";
import { site } from "./tokens.mjs";

const { voice } = await import("../src/lib/voice.ts");
export const STILL = 512, WHO = ["first", "stranger"];
const read = (file) => readFileSync(join(site, file), "utf8"), hash = (x) => createHash("sha256").update(x).digest("hex").slice(0, 16);

/** The whole program: the constants the kit needs, the kit with one more question it can be asked, and the voice. */
export function program() {
  const constants = film("numbers").text, line = (name) => constants.match(new RegExp(`^let ${name} = .*$`, "m"))[0];
  const kit = read("../film/launch/kit.tock"), first = '  if input["room"] != null';
  if (kit.split(first).length !== 2) throw new Error("the film's kit no longer begins its answers where the voice expects");
  // no letters: the page writes its own
  return [...["COL", "CURVE", "TEST", "SHOWN"].map(line), 'let INK = ""', "let INKAT = [0]", "let WIDE = [[0]]", "let SPACE = [0]", 'let KERN = ""',
    kit.replace(first, `  if input["row"] != null { return row(input["row"]) }\n${first}`), read("run/voice.tock")].join("\n");
}
/** What the committed files were made from. */
export const source = () => hash(compile(program()) + read("../bench/compiler/rt.rs") + read("run/voice.rs"));

export async function load(bytes) {
  return voice((await WebAssembly.instantiate(bytes, {})).instance.exports);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const made = mkdtempSync(join(tmpdir(), "voice-"));
  writeFileSync(join(made, "prog.rs"), compile(program()));
  copyFileSync(join(site, "../bench/compiler/rt.rs"), join(made, "rt.rs"));
  copyFileSync(join(site, "run/voice.rs"), join(made, "lib.rs"));
  execFileSync("rustc", ["--edition=2024", "-Copt-level=3", "-Cpanic=abort", "-Ccodegen-units=1", "-Clto=fat", "-Cstrip=symbols", "--crate-type=cdylib", "--target=wasm32-unknown-unknown", "-o", "voice.wasm", "lib.rs"], { cwd: made, stdio: "inherit" });
  const wasm = readFileSync(join(made, "voice.wasm"));
  rmSync(made, { recursive: true });
  writeFileSync(join(site, "public/voice.wasm"), wasm);
  const speaks = await load(wasm);
  for (const [who, name] of WHO.entries()) {
    const raw = Buffer.from(speaks.picture(who, 0, STILL).buffer);
    await sharp(raw, { raw: { width: STILL, height: STILL, channels: 4 } }).webp({ quality: 82, alphaQuality: 90 }).toFile(join(site, `public/voice/${name}.webp`));
  }
  writeFileSync(join(site, "src/generated/voice.json"), `${JSON.stringify({ source: source(), wasm: `/voice.wasm?v=${hash(wasm)}` }, null, 2)}\n`);
  console.log(`voice: public/voice.wasm, ${wasm.length} bytes, and ${WHO.length} stills`);
}
