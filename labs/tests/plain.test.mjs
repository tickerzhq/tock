import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {plain} from "../app/plain.ts";
import {initSync,plain as rewrite} from "../../site/src/wasm/tock_wasm.js";
import {runTrial} from "../../site/src/lib/evolution.ts";

initSync({module:readFileSync(new URL("../../site/public/tock.wasm",import.meta.url))});
const compiler=source=>JSON.parse(rewrite(source)).plain;
const old="deadass MASK: u8 = 31;\npub fn predict(x: u8) -> u8 {\n    let x = x & MASK;\n    ((x & 3) != 0) as u8\n}\n";
const tables="deadass SEND: [usize; 8] = [0, 1];\ndeadass READ: [u8; 2] = [0, 1];\n"+old;

test("a program from the record reads as the compiler rewrites it",()=>{
  for(const source of [old,tables]){
    assert.equal(plain(source),compiler(source));
    assert.doesNotMatch(plain(source),/deadass/);
  }
});

test("the loop writes today's words, so a new round needs no rewrite",()=>{
  const design={law:102,goal:27,symbols:2,treatment:"E",predict:"tie",ops:"&|^"};
  const {candidates}=runTrial(design,14976270,[],()=>true);
  assert.ok(candidates.length>0);
  for(const {previous,source} of candidates)for(const program of [previous,source]){
    assert.equal(compiler(program),program);
    assert.equal(plain(program),program);
  }
});
