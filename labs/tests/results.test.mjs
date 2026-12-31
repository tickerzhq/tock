import {test} from "node:test";
import assert from "node:assert/strict";
import {existsSync} from "node:fs";
import {results} from "../app/results.ts";
import {llms} from "../app/content/llms.ts";
import {pages, page} from "../app/content/pages.ts";

test("every result names a committed data file and states each part", () => {
  assert.equal(new Set(results.map((r) => r.id)).size, results.length);
  for (const r of results) {
    assert.ok(existsSync(new URL("../public" + r.data, import.meta.url)), r.data);
    for (const key of ["question", "method", "value", "unit", "compare", "means"]) assert.ok(r[key].length > 2, r.id + " " + key);
    assert.match(r.question, /\?$/);
    assert.doesNotMatch(Object.values(r).join(" "), /[–—!]|NaN|undefined/);
  }
});

test("the inheritance result shows the next run using the last one", () => {
  const r = results.find((x) => x.id === "inheritance");
  const scratch = Number(r.compare.split(" ")[0]);
  assert.ok(Number(r.value) < scratch / 2, r.value + " vs " + scratch);
});

test("llms.txt states every result and links the other two sites", () => {
  const text = llms();
  assert.match(text, /labs\.tickerz\.com\/results\.md/);
  for (const r of results) assert.ok(text.includes(`${r.value} ${r.unit}`), r.id);
  for (const site of ["https://tickerz.com", "https://tock.tickerz.com"]) assert.ok(text.includes(`](${site})`), site);
  assert.doesNotMatch(text, /[\u2013\u2014!]|NaN|undefined/);
});

test("every page has a Markdown twin that carries its words", () => {
  for (const p of pages) {
    const md = page(p.path);
    assert.ok(md.startsWith("# " + p.title), p.path);
    assert.doesNotMatch(md, /NaN|undefined|\]\(\//, p.path);
  }
  assert.ok(page("methods").includes("We trained 4,096 sets of two pairs of tiny neural networks."));
  assert.ok(page("inheritance").includes("| Later rates | 132 |"));
  assert.equal(page("nope"), undefined);
});

test("every page's old address goes to a page tock has, unless a program asks for Markdown", async () => {
  const {redirects} = (await import("../next.config.mjs")).default;
  const {default: library} = await import("../../site/src/generated/library.json", {with: {type: "json"}});
  const known = new Set(["/research", ...JSON.stringify(library).matchAll(/"path":"(\/research\/[^"]+)"/g).map((m) => m[1])]);
  const sent = new Map((await redirects()).map((r) => [r.source, r]));
  for (const {path} of pages) {
    const to = sent.get("/" + path);
    assert.ok(to, `/${path} is not forwarded`);
    assert.ok(known.has(new URL(to.destination).pathname), `${to.destination} is not a page`);
    assert.ok(to.missing.length > 0, `/${path} forwards a program that asks for Markdown`);
  }
});
