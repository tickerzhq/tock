// Offline First Contact replay. Never simulate a world or contact the service.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { infer } from "../src/lib/translation.ts";
import { validCode } from "../src/lib/world-run.ts";
import spec from "../public/openapi.json" with { type: "json" };

const maps = spec.components.schemas.SignalMap.enum;
export const revision = "0a7666459439026ad3fc8315213e255d8f943155589b88269b9589e55cd1c707";
const range = n => Array.from({ length: n }, (_, i) => i);
const pair = p => Array.isArray(p) && p.length === 2 &&
  [p[0], p[1]].every(x => Number.isInteger(x) && x >= 0 && x < 4 && !Object.is(x, -0));

// Bind task order, demonstrations and the 24 score files as one immutable snapshot.
export function archive() {
  assert.equal(maps.length, 24);
  assert.ok(maps.every(m => typeof m === "string" && validCode(m)));
  const files = ["tasks", ...maps].map(m => readFileSync(new URL("../public/lab/contact/" + m + ".json", import.meta.url)));
  assert.equal(createHash("sha256").update(Buffer.concat(files)).digest("hex"), revision, "contact revision changed");
  const [tasks, ...scores] = files.map(f => JSON.parse(f));
  return tasks.map(({ seed, examples }, i) => {
    assert.equal(seed, i + 1);
    assert.ok(examples.length === 3 && examples.every(pair));
    const map = infer(examples);
    const row = scores[maps.indexOf(map)][i];
    assert.equal(row.seed, seed);
    assert.equal(row.map, map);
    return { seed, examples, map, route: row.route, heldOut: row.heldOut };
  });
}

function symbol(map) {
  return [...map].reduce((n, digit) => 4 * n + Number(digit), 0);
}
const labels = new Map(maps.map(map => [symbol(map), map]));

// The local reference is necessary. The decoder alone can return another valid
// permutation. Require exactly one consistent map before looking at any scores.
export function accept(candidate, examples, version) {
  if (version !== revision || !Number.isInteger(candidate) || Object.is(candidate, -0) ||
      !labels.has(candidate) || !Array.isArray(examples) || examples.length !== 3) return false;
  const map = labels.get(candidate);
  const seen = new Set();
  for (const p of examples) {
    if (!pair(p) || seen.has(p[0]) || Number(map[p[0]]) !== p[1]) return false;
    seen.add(p[0]);
  }
  return true;
}

// Shortened Hamming check columns in wire order. This order also gives ten
// distinct nonzero syndromes for the ten contiguous triples.
const columns = [9, 2, 7, 8, 5, 11, 6, 10, 3, 12, 4, 1];
function spread(x) {
  let parity = 0, word = 0;
  for (const [i, c] of columns.entries()) {
    if (!(c & (c - 1))) continue;
    if (x & 1) {
      parity ^= c;
      word |= 1 << i;
    }
    x >>= 1;
  }
  columns.forEach((c, i) => {
    if (!(c & (c - 1)) && (parity & c)) word |= 1 << i;
  });
  return word;
}

// Fixed 16-bit reference, the Gray image of the octacode over Z/4.
function octa(x) {
  const a = [[2,1,1,1], [3,2,1,3], [3,3,2,1], [3,1,3,2]];
  const u = a.map((_, i) => (x >> (2 * i)) & 3);
  const v = a.map((_, j) => u.reduce((s, n, i) => s + n * a[i][j], 0) & 3);
  return u.concat(v).reduce((w, n, i) => w | ([0,1,3,2][n] << (2 * i)), 0);
}

const encoders = { 8: x => x, 12: spread, 16: octa };
const widths = { clean: 8, single: 12, burst: 12, iid: 16 };
const weights = new Uint8Array(65536);
for (let i = 1; i < weights.length; i++) weights[i] = weights[i >> 1] + (i & 1);

// Matched channel model. IID has support at every mask. Use the earlier
// careful decoder's 25:1 wrong-to-refusal loss and a uniform byte prior.
export function codec(bits, profile) {
  assert.ok([8, 12, 16].includes(bits) && Object.hasOwn(widths, profile));
  const words = Uint16Array.from(range(256), encoders[bits]);
  const best = new Float64Array(1 << bits), mass = new Float64Array(1 << bits);
  const read = new Int16Array(1 << bits).fill(-1);
  for (let e = 0; e < read.length; e++) {
    let p = 0;
    if (profile === "iid") p = .05 ** weights[e] * .95 ** (bits - weights[e]);
    else if (!e) p = profile === "clean" ? 1 : .5;
    else if (profile === "single" && weights[e] === 1) p = .5 / bits;
    else if (profile === "burst" && e / (e & -e) === 7) p = .5 / (bits - 2);
    if (!p) continue;
    for (let x = 0; x < words.length; x++) {
      const y = words[x] ^ e;
      mass[y] += p;
      if (p > best[y]) {
        best[y] = p;
        read[y] = x;
      }
    }
  }
  for (let y = 0; y < read.length; y++) if (25 * (mass[y] - best[y]) > mass[y]) read[y] = -1;
  return { words, read };
}

// Fixed noise stream, separate from archived observations. Match masks across
// policies at the same width. Each repeat visits the 128 seeds in order.
function noise(profile, bits) {
  let state = 391;
  function draw() {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 2 ** 32;
  }
  return () => {
    if (profile === "iid") {
      let mask = 0;
      for (let j = 0; j < bits; j++) if (draw() < .05) mask |= 1 << j;
      return mask;
    }
    if (profile === "clean" || draw() < .5) return 0;
    return profile === "single" ? 1 << Math.floor(draw() * bits) : 7 << Math.floor(draw() * (bits - 2));
  };
}

function replay(rows, profile, bits, repeats) {
  const { words, read } = codec(bits, profile);
  const error = noise(profile, bits);
  const n = rows.length * repeats;
  const packet = new Uint8Array(Math.ceil(n * bits / 8));
  for (let i = 0; i < n; i++) {
    const word = words[symbol(rows[i % rows.length].map)] ^ error();
    for (let j = 0; j < bits; j++) {
      const k = i * bits + j;
      packet[k >> 3] |= ((word >> j) & 1) << (k & 7);
    }
  }
  const result = { bits, n, packedBytes: packet.byteLength, decoderRefused: 0,
    decoderWrong: 0, wrongValidMap: 0, refused: 0, acceptedWrong: 0, routeHits: 0, westHits: 0 };
  for (let i = 0; i < n; i++) {
    const row = rows[i % rows.length];
    const input = symbol(row.map);
    let received = 0;
    for (let j = 0; j < bits; j++) {
      const k = i * bits + j;
      received |= ((packet[k >> 3] >> (k & 7)) & 1) << j;
    }
    const output = read[received];
    if (output < 0) result.decoderRefused++;
    else if (output !== input) {
      result.decoderWrong++;
      if (labels.has(output)) result.wrongValidMap++;
    }
    if (!accept(output, row.examples, revision)) result.refused++;
    else if (labels.get(output) !== row.map) result.acceptedWrong++;
    else {
      result.routeHits += row.route.hits;
      result.westHits += row.heldOut.hits;
    }
  }
  assert.equal(result.acceptedWrong, 0);
  return result;
}

export function benchmark() {
  const rows = archive(), repeats = 64;
  const total = (field, key) => rows.reduce((s, r) => s + r[field][key], 0);
  const baseline = {
    routeHits: total("route", "hits"), routes: total("route", "total"),
    westHits: total("heldOut", "hits"), west: total("heldOut", "total"),
    ambiguous: rows.filter(r => !accept(symbol(r.map), r.examples, revision)).map(r => r.seed),
  };
  const runs = {};
  for (const [profile, bits] of Object.entries(widths)) {
    runs[profile] = { compact: replay(rows, profile, bits, repeats), fixed: replay(rows, profile, 16, repeats) };
  }
  return { revision, seeds: rows.length, calibrationBytes: rows.length * 3 * 4 / 8, repeats, baseline, runs };
}

if (import.meta.main) console.log(JSON.stringify(benchmark(), null, 2));
