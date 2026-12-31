import {test} from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync, existsSync} from "node:fs";
import {results} from "../app/results.ts";
import {page} from "../app/content/pages.ts";
import * as distance from "../app/content/distance.ts";
import * as week from "../app/content/week.ts";

// public/distance/*.json are lean/proven/Distance/*.json, byte for byte, as written by recount.py, differential.py,
// refusals.py, exact.py, witness_differential.py, witness_refusals.py and week.py. To refresh, copy the seven files again and
// update these lines.
const SHA256 = {
  records: "59bb5256fbc21ae091f95a48634b5baea4605bda676d28ddb4a31ae40324567d",
  differential: "59a11ae06877baa5f3ff30e28f9619bcc1171b6ac26e5e429599a05ee86727f1",
  refusals: "b468482f383be13317ccf9f971eba43a22f037c52775aff90e2fd90960d09349",
  exact: "66a07c6a663614ab133755fc1f3d649002c30decb4962d18cc200c5c04fef4bb",
  witness_differential: "3f3608712a80eb82316ed3f183bada5d6efc02ae48fbfcf6321a70fec229471d",
  witness_refusals: "ecf05513fee920b67022fac8089a63e8e00e32fdc82ef22438219a7318264746",
  week: "c0d0d3967b6a8c9fdd50816dcd2b8fcd174b6b61d33e4e7f154c933fd4f6ccde",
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
  assert.equal(records.codes.length, 126);
  assert.equal(distance.passed.length, 126);
  assert.equal(distance.failed.length, 0);
  assert.equal(distance.notRun.length, 0);
  assert.equal(records.codes.filter((c) => c.d === 5).length, 79);
  assert.equal(records.codes.filter((c) => c.d === 7).length, 47);
  assert.deepEqual([distance.smallest, distance.largest], [83, 255]);
  assert.equal(distance.total, 199);
  assert.equal(distance.checkers.length, 1);
  assert.equal(distance.listedHashes, 126);
  assert.equal(distance.size(distance.bytes), (records.codes.reduce((s, c) => s + c.certificate_bytes, 0) / 1e9).toFixed(2) + " GB");
  assert.deepEqual(Object.values(records.sources).map((s) => s.licence), ["CC BY 4.0", "CC BY 4.0", "CC BY 4.0"]);
  const r = results.find((x) => x.id === "distance");
  assert.equal(r.value, "126 of 126");
  assert.deepEqual(r.figure, {kind: "ticks", hit: 126, of: 126});
  assert.equal(r.data, "/distance/records.json");
});

test("the exact distance the page states is the witness checker's", () => {
  const exact = JSON.parse(read("exact"));
  assert.equal(exact.codes.length, 126);
  assert.deepEqual(exact.summary, {codes: 126, exact: 126, "no witness found": 0, "certificate written again and matched": 79});
  assert.equal(distance.exactCodes.length, 126);
  assert.equal(distance.noWitness.length, 0);
  assert.equal(distance.rewritten, 79);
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
  assert.equal(rows.length, 126);
  for (const [i, w] of exact.codes.entries()) assert.deepEqual(rows[i].slice(1), [String(w.n), String(w.k), String(w.d), String(w.d), "pass", w.witness_sha256.slice(0, 16)]);
  const md = page("distance");
  for (const words of [
    "## The exact distance",
    "A search found a P of weight exactly d for all 126 codes, and the witness checker printed 1 for each",
    "So for 126 codes the distance is exactly the published one: 79 of distance 5 and 47 of distance 7. No code was left without a witness.",
    "For the 79 codes of distance 5 the certificate was written again",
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
    "126 of 126 pass: 79 with distance 5 and 47 with distance 7, from 83 to 255 qubits. None failed.",
    "600 small random codes",
    "on 600, and on 60 wide ones",
    "4 of 4 broken ones are refused",
    "Of their 199 codes, 126 have a distance of 5 or 7. The other 73",
    "Rattle",
    "Lean's own kernel",
    "The reader",
    "That the rows in each file are the published code",
    "Even distances",
    "Distance 9",
    "Codes of more than 256 qubits or rows",
    "doi:10.5281/zenodo.25069087",
    "doi:10.5281/zenodo.25108366",
    "doi:10.5281/zenodo.25095439",
    "Creative Commons Attribution 4.0",
    "In a search on December 30, 2026",
    "[Data: distance/records.json](https://labs.tickerz.com/distance/records.json)",
    "| code_83_52_7 | Daniil Demin | 83 | 52 | 7 | 3 | pass | 291.4 MB | 09b366b52597ac32 |",
  ]) assert.ok(md.includes(words), words);
  assert.doesNotMatch(md, /[\u2013\u2014!]|NaN|undefined|e-\d|world first|first ever/i);
});

test("the copy elsewhere says what the data says", () => {
  const full = readFileSync(new URL("../public/llms-full.txt", import.meta.url), "utf8");
  assert.ok(full.includes(`checked ${records.codes.length} published quantum stabilizer codes`));
  assert.ok(full.includes(`${distance.passed.length} of ${records.codes.length} pass`));
});

test("the week's recount says what week.json says", () => {
  const data = JSON.parse(read("week"));
  assert.equal(data.codes.length, week.codes.length);
  assert.deepEqual(Object.keys(data.sources), ["lyle", "lyle255", "unitary", "turgut11"]);
  assert.deepEqual(Object.values(data.sources).map((s) => s.licence), ["MIT", "MIT", "Apache 2.0", "CC BY 4.0"]);
  const counted = {};
  for (const c of data.codes) {
    assert.ok(c.sha256.match(/^[0-9a-f]{64}$/), c.file);
    if (c.verdict === 1) {
      assert.equal(c.shown, 2 * c.t + 1);
      assert.ok(c.shown === c.d || c.shown === c.d - 1, c.file);
      assert.ok(c.certificate_sha256.match(/^[0-9a-f]{64}$/), c.file);
    }
    if (c.exact) {
      assert.equal(c.verdict, 1);
      assert.equal(c.witness_verdict, 1);
      assert.equal(c.exact, c.d);
      assert.equal([...c.P].filter((x) => x !== "I").length, c.d);
      assert.ok(c.rows <= 62);
    }
    if (c.finding === "lighter logical") assert.ok(c.lighter.weight < c.d, c.file);
    if (c.verdict === null && !c.finding) assert.ok(c.reason, c.file);
  }
  for (const c of data.codes) {
    const k = c.exact ? "1, and exact by the witness checker" : c.verdict === 1 ? "1" : c.finding ?? null;
    if (k) counted[k] = (counted[k] ?? 0) + 1;
  }
  for (const [k, v] of Object.entries(counted)) assert.equal(data.summary[k], v, k);
  assert.equal(week.passed.length, data.codes.filter((c) => c.verdict === 1).length);
  assert.equal(week.lighterTable.table.rows.length, week.lighter.length);
  const md = page("distance");
  for (const words of [
    "## The field's last week",
    "aixiv",
    "Unitary Foundation",
    "version 1.1.0 of Arda Turgut's",
    "A 0 proves nothing",
    "These distances are not shown by a proof.",
    "[Distcert](https://arxiv.org/abs/2612.45820)",
    "[Data: distance/week.json](https://labs.tickerz.com/distance/week.json)",
  ]) assert.ok(md.includes(words), words);
  assert.doesNotMatch(md, /[\u2013\u2014!]|NaN|undefined|e-\d|world first|first ever/i);
});
