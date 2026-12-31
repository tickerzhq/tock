// The library publishes itself: a write-up in the repository is a page at the next build. These tests fail when the
// index is not what the write-ups say, when a study or a benchmark has no page, no answer or no day, or when a list for machines misses one.
import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { pages } from "../../labs/app/content/pages.ts";
import { results } from "../../labs/app/results.ts";
import { plain, asIndex, collect, dayOf, linker, renderer, SECTIONS } from "./library.mjs";

const site = dirname(dirname(fileURLToPath(import.meta.url))), repo = dirname(site);
const entries = collect();
const read = (file) => readFileSync(join(site, file), "utf8");

test("the index is what the write-ups say today (npm test makes it first)", () => {
  assert.equal(read("src/generated/library.json"), asIndex(entries), "src/generated/library.json is stale: npm run library");
});

test("every folder of bench/ with results has a write-up, and every write-up has a page or says why not", () => {
  const files = new Set(entries.map((e) => e.file));
  // Folders whose results belong to another write-up, each with the one that tells them.
  const told = { "bench/lib": 0, "bench/results": "bench/README.md", "bench/generations": "bench/README.md", "bench/tasks": "bench/README.md", "bench/evolve": "bench/README.md" };
  for (const folder of readdirSync(join(repo, "bench")).filter((f) => statSync(join(repo, "bench", f)).isDirectory()).map((f) => `bench/${f}`)) {
    const has = readdirSync(join(repo, folder)).some((f) => f.endsWith(".json"));
    if (!has || folder in told) continue;
    assert.ok(files.has(`${folder}/README.md`), `${folder} has results and no page. Write its README.md: the question as the title, the answer in bold, the day it ran.`);
  }
  for (const r of results) assert.ok(entries.some((e) => e.path === `/research/${r.id}`), `Labs result ${r.id} has no page`);
});

test("a study and a benchmark say their answer and their day, and link to data that exists", () => {
  for (const e of entries.filter((x) => x.section !== "docs")) {
    assert.match(e.date ?? "", /^20\d\d-\d\d-\d\d$/, e.file);
    assert.ok(e.summary.length >= 20 && e.summary.length <= 280, `${e.file}: "${e.summary}"`);
    for (const d of e.data) assert.ok(existsSync(join(repo, d.file)), d.file);
  }
});

test("the pages, the search, llms.txt, the site map and the Markdown twins all read the one index", () => {
  for (const s of SECTIONS) assert.ok(existsSync(join(site, `src/app/${s}/[slug]/page.tsx`)), s);
  for (const file of ["src/app/llms.txt/route.ts", "src/app/search.json/route.ts", "src/app/library.json/route.ts", "src/lib/markdown.ts", "src/lib/library.ts"]) assert.match(read(file), /library/, file);
  assert.match(read("src/lib/publicPages.ts"), /generated\/library\.json/);
});

test("a Labs result written up in a section of the methods page has that section on its own page, and only there", async () => {
  const render = await renderer(entries), rendered = (slug) => render(entries.find((e) => e.path === `/research/${slug}`)).html;
  const sections = results.filter((r) => r.page.startsWith("/methods#"));
  assert.ok(sections.length);
  for (const r of sections) {
    const { blocks } = pages.find((p) => p.path === "methods"), at = blocks.findIndex((b) => b.id === r.id);
    assert.ok(at > 0, `the methods page has no section ${r.id}`);
    assert.match(rendered(r.id), /<table>/);
    const words = blocks[at + 1].p.split(/[.'&]/)[0];
    assert.ok(rendered(r.id).includes(words), `${r.id} lost its write-up`);
    assert.ok(!rendered("labs-methods").includes(words), `${r.id} is written up twice`);
  }
});

test("a day is read however it is written, and a link goes to the page when there is one", () => {
  assert.equal(dayOf("Read 2026-01-02. Run on 2026-12-24."), "2026-12-24");
  assert.equal(dayOf("Run on Dec 5, 2026"), "2026-12-05");
  assert.equal(dayOf("no day"), null);
  const to = linker(entries);
  assert.equal(to("../unknown/README.md", "bench/depth/README.md"), "/research/unknown");
  assert.equal(to("checks/SHI001.md#x", "docs/words.md"), "/docs/shi001#x");
  assert.equal(to("https://tock.tickerz.com/docs", "docs/words.md"), "/docs");
  assert.equal(to("https://tock.tickerz.com.example.org/docs", "docs/words.md"), "https://tock.tickerz.com.example.org/docs");
  assert.equal(plain("a <!-<!-- x -->- y --> b"), "a b");
  assert.throws(() => to("../nowhere.md", "docs/words.md"), /isn't there/);
});
