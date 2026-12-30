import {test} from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync, existsSync} from "node:fs";
import {results} from "../app/results.ts";
import {page} from "../app/content/pages.ts";
import * as distance from "../app/content/distance.ts";

// public/distance/*.json are lean/proven/Distance/*.json, byte for byte, as written by recount.py, differential.py
// and refusals.py. To refresh, copy the three files again and update these lines.
const SHA256 = {
  records: "59bb5256fbc21ae091f95a48634b5baea4605bda676d28ddb4a31ae40324567d",
  differential: "59a11ae06877baa5f3ff30e28f9619bcc1171b6ac26e5e429599a05ee86727f1",
  refusals: "b468482f383be13317ccf9f971eba43a22f037c52775aff90e2fd90960d09349",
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
    "The exact distance",
    "Even distances",
    "Distance 9",
    "Version 1.1.0 of Turgut",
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
