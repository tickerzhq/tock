import {test} from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync, existsSync} from "node:fs";
import {results} from "../app/results.ts";
import {page} from "../app/content/pages.ts";
import * as distance from "../app/content/distance.ts";

// public/distance/*.json are lean/proven/Distance/*.json, byte for byte, as written by recount.py, differential.py,
// refusals.py, exact.py, witness_differential.py and witness_refusals.py. To refresh, copy the six files again and
// update these lines.
const SHA256 = {
  records: "21ecc591e5f50daf527a38585bc8c90be127cd2f919ee48f2db5980ee8fb315a",
  differential: "59a11ae06877baa5f3ff30e28f9619bcc1171b6ac26e5e429599a05ee86727f1",
  refusals: "b468482f383be13317ccf9f971eba43a22f037c52775aff90e2fd90960d09349",
  exact: "c74f7f502e5fa9e0d01a025632b552ea2aa61b53a554c71eaf17fa6a21d3e963",
  witness_differential: "3f3608712a80eb82316ed3f183bada5d6efc02ae48fbfcf6321a70fec229471d",
  witness_refusals: "ecf05513fee920b67022fac8089a63e8e00e32fdc82ef22438219a7318264746",
};
const read = (name) => readFileSync(new URL(`../public/distance/${name}.json`, import.meta.url));
const records = JSON.parse(read("records"));

for (const name of Object.keys(SHA256)) {
  test(`distance/${name}.json is the pinned file`, () => {
    assert.equal(createHash("sha256").update(read(name)).digest("hex"), SHA256[name]);
  });
  const original = new URL(`../../lean/proven/Distance/${name}.json`, import.meta.url);
  test(`distance/${name}.json is the copy of lean/proven/Distance/${name}.json`, {skip: !existsSync(original) && "the original is not in this checkout"}, () => {
    assert.ok(readFileSync(original).equals(read(name)), `copy lean/proven/Distance/${name}.json to public/distance again`);
  });
}

test("the numbers the page states are the recount's", () => {
  assert.equal(records.codes.length, 148);
  assert.equal(distance.passed.length, 148);
  assert.equal(distance.failed.length, 0);
  assert.equal(distance.notRun.length, 0);
  assert.equal(records.codes.filter((c) => c.d === 5).length, 88);
  assert.equal(records.codes.filter((c) => c.d === 7).length, 60);
  assert.deepEqual([distance.smallest, distance.largest], [62, 255]);
  assert.equal(distance.total, 391);
  assert.equal(distance.checkers.length, 1);
  assert.equal(distance.listedHashes, 148);
  assert.equal(distance.size(distance.bytes), (records.codes.reduce((s, c) => s + c.certificate_bytes, 0) / 1e9).toFixed(2) + " GB");
  assert.deepEqual(Object.values(records.sources).map((s) => s.licence), ["CC BY 4.0", "CC BY 4.0", "CC BY 4.0", "CC BY 4.0"]);
  const r = results.find((x) => x.id === "distance");
  assert.equal(r.value, "148 of 148");
  assert.deepEqual(r.figure, {kind: "ticks", hit: 148, of: 148});
  assert.equal(r.data, "/distance/records.json");
});

test("the exact distance the page states is the witness checker's", () => {
  const exact = JSON.parse(read("exact"));
  assert.equal(exact.codes.length, 148);
  assert.deepEqual(exact.summary, {codes: 148, exact: 148, "no witness found": 0, "certificate written again and matched": 88});
  assert.equal(distance.exactCodes.length, 148);
  assert.equal(distance.noWitness.length, 0);
  assert.equal(distance.rewritten, 88);
  assert.equal(distance.witnessCheckers.length, 1);
  for (const [i, w] of exact.codes.entries()) {
    const c = records.codes[i];
    assert.deepEqual([w.source, w.file, w.sha256, w.n, w.k, w.d, w.t], [c.source, c.file, c.sha256, c.n, c.k, c.d, c.t]);
    assert.equal(w.verdict, 1);
    assert.equal(w.independent, true);
    assert.equal(w.weight, w.d);
    assert.equal([...w.P].filter((x) => x !== "I").length, w.d);
    assert.equal(w.P.length, w.n);
    assert.equal(w.Q.length, w.n);
    if (w.t === 2) assert.equal(w.certificate_matches, true);
  }
  const rows = distance.exactTable.table.rows;
  assert.equal(rows.length, 148);
  for (const [i, w] of exact.codes.entries()) assert.deepEqual(rows[i].slice(1), [String(w.n), String(w.k), String(w.d), String(w.d), "pass", w.witness_sha256.slice(0, 16)]);
  const md = page("distance");
  for (const words of [
    "## The exact distance",
    "A search found a P of weight exactly d for all 148 codes, and the witness checker printed 1 for each",
    "So for 148 codes the distance is exactly the published one: 88 of distance 5 and 60 of distance 7. No code was left without a witness.",
    "For the 88 codes of distance 5 the certificate was written again",
    "On 1,220 cases from small random codes",
    "Each of 12 broken witnesses",
    "4 of 4 broken proofs are refused",
    "[Data: distance/exact.json](https://labs.tickerz.com/distance/exact.json)",
    "every distance is exactly the published one",
  ]) assert.ok(md.includes(words), words);
  assert.ok(!md.includes("A pass says the distance is at least the published one, not that it is no more"));
});

test("the table has a row for every code, with its source, size, verdict, certificate and hash", () => {
  const rows = distance.table.table.rows;
  assert.equal(rows.length, records.codes.length);
  assert.equal(new Set(rows.map((r) => r[0])).size, rows.length, "the first cell keys the row and must be unique");
  for (const [i, c] of records.codes.entries()) {
    const [, who, n, k, d, t, verdict, , hash] = rows[i];
    assert.equal(who, records.sources[c.source].who);
    assert.deepEqual([n, k, d, t].map(Number), [c.n, c.k, c.d, c.t]);
    assert.equal(verdict, "pass");
    assert.equal(hash, c.sha256.slice(0, 16));
  }
});

test("the page says what is trusted, what is not covered, cites each source and claims no first", () => {
  const md = page("distance");
  for (const words of [
    "148 of 148 pass: 88 with distance 5 and 60 with distance 7, from 62 to 255 qubits. None failed.",
    "600 small random codes",
    "on 600, and on 60 wide ones",
    "4 of 4 broken ones are refused",
    "Of their 391 codes, 148 have a distance of 5 or 7. The other 243",
    "Rattle",
    "Lean's own kernel",
    "The reader",
    "That the rows in each file are the published code",
    "Even distances",
    "Distance 9",
    "Version 1.1.0 of Turgut",
    "doi:10.5281/zenodo.25069087",
    "doi:10.5281/zenodo.25108366",
    "doi:10.5281/zenodo.25095439",
    "GitHub, 2026, commit 1dfc1a45364b",
    "Four public collections, on Zenodo and GitHub",
    "Creative Commons Attribution 4.0",
    "In a search on December 30, 2026",
    "[Data: distance/records.json](https://labs.tickerz.com/distance/records.json)",
    "| code_83_52_7 | Daniil Demin | 83 | 52 | 7 | 3 | pass | 291.4 MB | 09b366b52597ac32 |",
  ]) assert.ok(md.includes(words), words);
  assert.doesNotMatch(md, /[\u2013\u2014!]|undefined|e-\d|world first|first ever/i);
  assert.doesNotMatch(md, /\bNaN\b/, "a number came out as NaN"); // case-sensitive: an author named MarinAndre is not a NaN
});

test("the copy elsewhere says what the data says", () => {
  const full = readFileSync(new URL("../public/llms-full.txt", import.meta.url), "utf8");
  assert.ok(full.includes(`checked ${records.codes.length} published quantum stabilizer codes`));
  assert.ok(full.includes(`${distance.passed.length} of ${records.codes.length} pass`));
});
