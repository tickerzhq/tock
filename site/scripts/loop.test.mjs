import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import test from "node:test";

registerHooks({
  resolve: (s, c, next) => next(s.startsWith("@/") ? new URL("../src/" + s.slice(2), import.meta.url).href : s, c),
  load: (url, c, next) => next(url, url.endsWith(".json") ? { ...c, importAttributes: { type: "json" } } : c),
});
const { loop, readLoop } = await import("../src/lib/loop.ts");
const { plainOnServer } = await import("../src/lib/server-compile.ts");
const copy = JSON.parse(readFileSync(new URL("../src/data/loop.json", import.meta.url), "utf8"));
const feed = () => ({
  research: { count: 10, adoptions: 3, recent: [{ at: "2026-12-29T02:00:00.000Z", adopted: 0 }, { at: "2026-12-29T01:58:00.000Z", adopted: 2 }], example: { previous: "a longer one\n", source: "short\n" } },
});

test("the loop's feed is read as the page shows it", () => {
  assert.deepEqual(readLoop(feed()), { rounds: 10, kept: 3, at: "2026-12-29T02:00:00.000Z", recent: [false, true], best: { before: "a longer one\n", after: "short\n" } });
});

test("a feed that is not what we expect is refused", () => {
  const broken = [(r) => delete r.count, (r) => (r.adoptions = "3"), (r) => (r.recent = []), (r) => delete r.recent[1].adopted, (r) => (r.recent[0].at = "soon"), (r) => delete r.example, (r) => (r.example.source = "longer than the one before"), (r) => (r.example.previous = "x".repeat(400))];
  for (const f of broken) { const d = feed(); f(d.research); assert.equal(readLoop(d), null, String(f)); }
  for (const d of [null, {}, [], "x", { research: null }]) assert.equal(readLoop(d), null);
});

test("when the feed does not answer, the page shows the dated copy", async () => {
  const real = globalThis.fetch;
  try {
    for (const answer of [() => Promise.reject(new Error("down")), async () => new Response("no", { status: 503 }), async () => new Response("<html>"), async () => Response.json({})]) {
      globalThis.fetch = answer;
      assert.deepEqual(await loop(), copy);
    }
  } finally { globalThis.fetch = real; }
});

test("the copy's two programs answer the same on all 256 inputs", () => {
  // Both are one line of arithmetic in a wrapper, and tock's operators here are JavaScript's.
  assert.match(copy.best.before, /let x = x & MASK;\n    \(\(x & 3\) != 0\) as u8/);
  assert.match(copy.best.after, /\(x \| \(x >> 1\)\) & 1/);
  for (let x = 0; x < 256; x++) assert.equal(Number(((x & 31) & 3) !== 0), (x | (x >> 1)) & 1);
});

test("an early round is shown in today's words", () => {
  const old = feed();
  old.research.example.previous = "deadass MASK: u8 = 31;\npub fn predict(x: u8) -> u8 {\n    x & MASK\n}\n";
  assert.equal(readLoop(old).best.before, "pub const MASK: u8 = 31;\npub fn predict(x: u8) -> u8 {\n    x & MASK\n}\n");
  for (const s of [copy.best.before, copy.best.after]) assert.equal(plainOnServer(s), s);
});
