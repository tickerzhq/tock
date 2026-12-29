import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { site } from "./tokens.mjs";
import { load, source } from "./voice.mjs";

const wasm = readFileSync(join(site, "public/voice.wasm")), kept = JSON.parse(readFileSync(join(site, "src/generated/voice.json"), "utf8"));

test("the voice on the home page is the program in run/voice.tock", () => {
  assert.equal(source(), kept.source, "run npm run voice");
  assert.equal(kept.wasm, `/voice.wasm?v=${createHash("sha256").update(wasm).digest("hex").slice(0, 16)}`);
});

test("its mouth opens, each speaker looks different, and each sign knocks", async () => {
  const speaks = await load(wasm), size = 48, solid = (p) => p.filter((_, i) => i % 4 === 3 && p[i] > 200).length;
  const [shut, open, other] = [speaks.picture(0, 0, size), speaks.picture(0, 4096, size), speaks.picture(1, 0, size)];
  assert.ok(solid(shut) > size * size * 0.25 && solid(shut) < size * size * 0.7);
  // the corners are empty, so the page shows through
  assert.equal(shut[3], 0);
  assert.notDeepEqual(shut, open);
  assert.notDeepEqual(shut, other);
  const [high, low] = [speaks.knock(false, 4800), speaks.knock(true, 4800)], crossings = (k) => k.filter((v, i) => i && v < 0 !== k[i - 1] < 0).length;
  for (const k of [high, low]) assert.ok(Math.abs(Math.max(...k.map(Math.abs)) - 0.6) < 0.001);
  assert.ok(crossings(low) < crossings(high));
});
