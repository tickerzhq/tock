// Labs and tock show one list of Tickerz's parts, in the bar and in the footer.
import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {parts} from "../app/parts.ts";

const read = (p) => readFileSync(new URL(p, import.meta.url), "utf8");

test("the parts are the ones tock's header lists, in the same order", () => {
  assert.deepEqual(parts, JSON.parse(read("../../site/src/generated/web.json")).nav.parts);
});

test("the bar and the footer both draw that list, and Labs is the current one", () => {
  const page = read("../app/Plate.tsx");
  assert.equal(page.match(/<Parts\/>/g).length, 2);
  assert.match(page, /aria-current=\{p\.name==="Labs"\?"true":undefined\}/);
});
