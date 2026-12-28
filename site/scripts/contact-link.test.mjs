import assert from "node:assert/strict";
import test from "node:test";
import { accept, archive, benchmark, codec, revision } from "./contact-link.mjs";

test("the frozen examples admit only one byte, or none for conflicting seed 66", () => {
  const rows = archive();
  assert.equal(rows.length, 128);
  for (const { seed, examples, map } of rows) {
    const accepted = [];
    for (let b = 0; b < 256; b++) if (accept(b, examples, revision)) accepted.push(b);
    assert.deepEqual(accepted, seed === 66 ? [] : [parseInt(map, 4)]);
  }
  const { examples, map } = rows[0], b = parseInt(map, 4);
  for (const x of [String(b), [b], b + .5, b + 256, NaN, null]) assert.equal(accept(x, examples, revision), false);
  assert.equal(accept(b, examples, revision + "0"), false);
  assert.equal(accept(b, examples.slice(1), revision), false);
  assert.equal(accept(b, examples.map(([x, y]) => [String(x), y]), revision), false);
  assert.equal(accept(b, [examples[0], examples[0], examples[2]], revision), false);
});

test("the two 12-bit channel models correct every supported corruption separately", () => {
  for (const [profile, mask, count] of [["single", 1, 12], ["burst", 7, 10]]) {
    const { words, read } = codec(12, profile);
    for (const [x, word] of words.entries()) {
      for (let i = 0; i < count; i++) assert.equal(read[word ^ (mask << i)], x);
    }
  }
});

test("replay the archived west and route counts and catch silent substitutions", () => {
  const { baseline, runs, calibrationBytes, repeats } = benchmark();
  assert.deepEqual(baseline, {
    routeHits: 4292686, routes: 4915200, westHits: 1503579, west: 1638400, ambiguous: [66],
  });
  assert.equal(calibrationBytes, 192);
  for (const [profile, { compact, fixed }] of Object.entries(runs)) {
    const { bits, packedBytes, ...actual } = compact;
    assert.equal(bits, { clean: 8, single: 12, burst: 12, iid: 16 }[profile]);
    assert.equal(packedBytes, 128 * repeats * bits / 8);
    assert.deepEqual({ ...actual, bits: 16, packedBytes: 128 * repeats * 2 }, fixed);
    assert.equal(actual.acceptedWrong, 0);
    if (profile === "iid") {
      assert.equal(actual.decoderWrong, 58);
      assert.equal(actual.wrongValidMap, 6);
      assert.equal(actual.decoderRefused, 280);
      assert.equal(actual.refused, 399);
      assert.equal(actual.routeHits, 263496482);
    } else {
      assert.equal(actual.refused, repeats);
      assert.equal(actual.routeHits, baseline.routeHits * repeats);
      assert.equal(actual.westHits, baseline.westHits * repeats);
    }
  }
});
