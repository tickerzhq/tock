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
  records: "25f84c50223650ad08e1c066f38dec89dc598d53d58bd4e4ea237af4421e3aad",
  differential: "59a11ae06877baa5f3ff30e28f9619bcc1171b6ac26e5e429599a05ee86727f1",
  refusals: "b468482f383be13317ccf9f971eba43a22f037c52775aff90e2fd90960d09349",
  exact: "a0fb35bae797721d217b1462a8fa5f12612414ec48760ba3530122342ee8dc0c",
  witness_differential: "3f3608712a80eb82316ed3f183bada5d6efc02ae48fbfcf6321a70fec229471d",
  witness_refusals: "ecf05513fee920b67022fac8089a63e8e00e32fdc82ef22438219a7318264746",
  week: "38af70e971b8142545fac267909370f6d2400a752fc88ff01791afcd3acd30f7",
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
  assert.equal(records.codes.length, 267);
  // 61 files of Turgut's version 1.1.0 have the bytes of version 1.0.0 files and keep their rows: counted once.
  assert.equal(distance.reused.length, 61);
  assert.ok(distance.reused.every((c) => c.source === "turgut-1.1.0" && records.codes.some((o) => o.source === "turgut" && o.sha256 === c.sha256 && o.verdict === c.verdict)));
  assert.equal(distance.counted.length, 206);
  assert.equal(distance.run.length, 156);
  assert.equal(distance.passed.length, 156);
  assert.equal(distance.failed.length, 0);
  assert.equal(distance.notRun.length, 50);
  assert.ok(distance.notRun.every((c) => c.d === 9 && c.estimated_bytes > records.budget_gb * 1e9));
  assert.ok(distance.run.filter((c) => c.d === 9).every((c) => c.certificate_bytes <= records.budget_gb * 1e9));
  assert.deepEqual([5, 7, 9].map(distance.withD), [89, 60, 7]);
  assert.deepEqual([distance.smallest, distance.largest], [62, 255]);
  assert.equal(distance.total, 586);
  assert.equal(distance.collections, 4);
  assert.equal(distance.checkers.length, 1);
  assert.equal(distance.listedHashes, 267);
  assert.equal(distance.size(distance.bytes), (distance.counted.reduce((s, c) => s + (c.certificate_bytes ?? 0), 0) / 1e9).toFixed(2) + " GB");
  assert.deepEqual(Object.values(records.sources).map((s) => s.licence), ["CC BY 4.0", "CC BY 4.0", "CC BY 4.0", "CC BY 4.0", "CC BY 4.0"]);
  const r = results.find((x) => x.id === "distance");
  assert.equal(r.value, "156 of 156");
  assert.deepEqual(r.figure, {kind: "ticks", hit: 156, of: 156});
  assert.equal(r.data, "/distance/records.json");
});

test("the exact distance the page states is the witness checker's", () => {
  const exact = JSON.parse(read("exact"));
  assert.equal(exact.codes.length, 156);
  assert.deepEqual(exact.summary, {codes: 156, exact: 156, "no witness found": 0, "certificate written again and matched": 89});
  assert.equal(distance.exactCodes.length, 156);
  assert.equal(distance.noWitness.length, 0);
  assert.equal(distance.rewritten, 89);
  assert.equal(distance.witnessCheckers.length, 1);
  for (const [i, w] of exact.codes.entries()) {
    const c = distance.run[i];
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
  assert.equal(rows.length, 156);
  for (const [i, w] of exact.codes.entries()) assert.deepEqual(rows[i].slice(1), [String(w.n), String(w.k), String(w.d), String(w.d), "pass", w.witness_sha256.slice(0, 16)]);
  const md = page("distance");
  for (const words of [
    "## The exact distance",
    "A search found a P of weight exactly d for all 156 codes, and the witness checker printed 1 for each",
    "So for 156 codes the distance is exactly the published one: 89 of distance 5, 60 of distance 7 and 7 of distance 9. No code was left without a witness.",
    "For the 89 codes of distance 5 the certificate was written again",
    "Distcert also certifies exact distances, for CSS codes and at far larger sizes",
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
  assert.equal(rows.length, distance.counted.length);
  assert.equal(new Set(rows.map((r) => r[0])).size, rows.length, "the first cell keys the row and must be unique");
  for (const [i, c] of distance.counted.entries()) {
    const [, who, n, k, d, t, verdict, , hash] = rows[i];
    assert.equal(who, distance.label(c.source));
    assert.ok(who.startsWith(records.sources[c.source].who));
    assert.deepEqual([n, k, d, t].map(Number), [c.n, c.k, c.d, c.t]);
    assert.equal(verdict, c.verdict === null ? "not run" : "pass");
    assert.equal(hash, c.sha256.slice(0, 16));
  }
});

test("the page says what is trusted, what is not covered, cites each source and claims no first", () => {
  const md = page("distance");
  for (const words of [
    "156 of 156 pass: 89 with distance 5, 60 with distance 7 and 7 with distance 9, from 62 to 255 qubits. None failed.",
    "50 of distance 9 were not run",
    "larger than the 57.6 GB of free disk the run had",
    "600 small random codes",
    "on 600, and on 60 wide ones",
    "4 of 4 broken ones are refused",
    "Of their 586 files, 267 have a distance of 5 or 7, or of 9 in version 1.1.0 of Turgut's. 61 files of version 1.1.0 have the same bytes as files of version 1.0.0 and keep their verdicts, so 206 codes are counted once each. The other 319",
    "Rattle",
    "Lean's own kernel",
    "The reader",
    "That the rows in each file are the published code",
    "Even distances",
    "Most of distance 9",
    "Distance 11 and above",
    "doi:10.5281/zenodo.25647439",
    "[Distcert](https://arxiv.org/abs/2612.45820)",
    "Codes of more than 256 qubits or rows",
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
  assert.ok(full.includes(`checked ${distance.run.length} published quantum stabilizer codes`));
  assert.ok(full.includes(`${distance.passed.length} of ${distance.run.length} pass`));
  assert.ok(full.includes(`${distance.notRun.length} more codes of distance 9`));
});

test("the week's recount says what week.json says", () => {
  const data = JSON.parse(read("week"));
  assert.equal(data.codes.length, week.codes.length);
  assert.deepEqual(Object.keys(data.sources), ["lyle", "lyle255", "unitary"]);
  assert.deepEqual(Object.values(data.sources).map((s) => s.licence), ["MIT", "MIT", "Apache 2.0"]);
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
    "A 0 proves nothing",
    "These distances are not shown by a proof.",
    "[Distcert](https://arxiv.org/abs/2612.45820)",
    "[Data: distance/week.json](https://labs.tickerz.com/distance/week.json)",
  ]) assert.ok(md.includes(words), words);
  assert.doesNotMatch(md, /[\u2013\u2014!]|undefined|e-\d|world first|first ever/i);
  assert.doesNotMatch(md, /\bNaN\b/);
});
