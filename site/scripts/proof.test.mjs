// The proof on /built holds, for the program in the repo as tock compiles it today, and no changed copy of it does.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { source } from "../../proof/prove.mjs";
import { answerAt, checker } from "../src/lib/proof.ts";
import { facts } from "./proof.mjs";
import { site } from "./tokens.mjs";

const read = (f) => readFileSync(join(site, f)), proof = JSON.parse(read("public/proof/auction.json"));
const check = checker((await WebAssembly.instantiate(read("public/proof/check.wasm"), {})).instance.exports);

test("the page names the files it loads", () => assert.deepEqual(JSON.parse(read("src/generated/proof.json")), facts()));
test("the proof is of the auction in the repo, compiled as it is today", () => {
  assert.equal(proof.program, readFileSync(join(site, "../bench/compiler/hand/programs/auction.tock"), "utf8"));
  assert.equal(proof.source, source(proof.program), "make it again: scripts/proof.mjs says how");
});
test("it holds, and says what the page says", () => assert.deepEqual(check(proof), { inputs: proof.inputs, answer: proof.answer }));
test("it holds for no other program", () => {
  for (let i = 0; i < 64; i += 7) assert.equal(check({ ...proof, id: proof.id.slice(0, i) + ((parseInt(proof.id[i], 16) + 1) % 16).toString(16) + proof.id.slice(i + 1) }), null);
  assert.equal(check({ ...proof, id: "" }), null);
});
test("another answer, or one bit changed anywhere, is refused", () => {
  const at = answerAt(Buffer.from(proof.proof, "base64"), proof.answer), size = Buffer.from(proof.proof, "base64").length;
  assert.ok(at > 0);
  for (let i = 0; i < proof.answer.length; i++) assert.equal(check(proof, (b) => { b[at + i] ^= 1; }), null);
  for (let i = 0; i < 150; i++) assert.equal(check(proof, (b) => { b[Math.floor(((i + 0.5) * size) / 150)] ^= 1 << i % 8; }), null, `byte ${i}`);
});
test("what is not a proof is refused", () => {
  assert.equal(check({ ...proof, proof: "" }), null);
  assert.equal(check({ ...proof, proof: Buffer.alloc(5000, 7).toString("base64") }), null);
  assert.equal(check({ ...proof, proof: proof.proof.slice(0, 1000) }), null);
});
