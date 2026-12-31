// The proof on /built: proof/check compiled to WebAssembly, and src/generated/proof.json, which names both files and the program.
// `npm run proof` builds the checker and is run by hand: what it writes is committed, so a build of the site needs no Rust.
// The proof itself is made with `node proof/prove.mjs prove bench/compiler/hand/programs/auction.tock <bids.json> site/public/proof/auction.json`.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { site } from "./tokens.mjs";

const at = (f) => join(site, "public/proof", f), hash = (f) => createHash("sha256").update(readFileSync(at(f))).digest("hex").slice(0, 16);
export const facts = () => { const p = JSON.parse(readFileSync(at("auction.json"), "utf8")); return { id: p.id, bytes: Buffer.from(p.proof, "base64").length, proof: hash("auction.json"), check: hash("check.wasm") }; };

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const crate = join(site, "../proof/check"), home = process.env.CARGO_HOME ?? join(process.env.HOME, ".cargo");
  execFileSync("cargo", ["build", "--quiet", "--locked", "--release", "--target", "wasm32-unknown-unknown"], { cwd: crate, stdio: "inherit", env: { ...process.env, RUSTFLAGS: `--remap-path-prefix=${home}=/cargo` } });
  mkdirSync(at("."), { recursive: true });
  copyFileSync(join(crate, "target/wasm32-unknown-unknown/release/check.wasm"), at("check.wasm"));
  writeFileSync(join(site, "src/generated/proof.json"), `${JSON.stringify(facts(), null, 2)}\n`);
}
