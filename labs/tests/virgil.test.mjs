import {test} from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {results} from "../app/results.ts";
import {page} from "../app/content/pages.ts";
import {asWritten} from "../app/content/virgil.ts";

// Copied byte for byte from engine/report/factory-stranger.json and factory-surprise.json in tickerzhq/tickerz at commit
// b0c56271f126fa3328643fd5c305aaadf84bc88b. To refresh, copy both from a newer commit and update these lines.
const PINNED = {
  "virgil-stranger.json": "fe3201793263f3ff60172148045764806152e0d7b15399a7e7c4789060a608dd",
  "virgil-surprise.json": "763940ef4ed6b0b15263e1908e83f0d5217dad81865a7ac137a875a6be6ac85e",
};

test("the scores are the files tickerz committed", () => {
  for (const [file, sha] of Object.entries(PINNED))
    assert.equal(createHash("sha256").update(readFileSync(new URL("../public/" + file, import.meta.url))).digest("hex"), sha, file);
});

test("both answers are told as the no they were", () => {
  assert.ok(asWritten, "a file no longer says what the page's sentences say");
  const r = results.find((x) => x.id === "new-publisher");
  assert.equal(r.value, "9.1%");
  assert.match(r.unit, /not enough to pass/);
  const methods = page("methods"), quant = page("quant");
  for (const words of ["The test failed", "19,597 forecasts", "between -0.0637 and 0.0012", "| Virgil, publisher left out | 0.2987 | 0.2567 |"]) assert.ok(methods.includes(words), words);
  for (const words of ["50.0% of the time, against 51.9% by chance", "3,593 forecasts of 75 daily series", "No price was read"]) assert.ok(quant.includes(words), words);
  assert.doesNotMatch(methods + quant, /[\u2013\u2014!]|NaN|undefined/);
});
