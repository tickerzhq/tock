// The brand kit (scripts/brand-kit.mjs, `npm run brand`) makes favicon.ico, apple-icon.png, the manifest's icons
// and public/brand/kit from brand/mark.svg and brand/brand.tokens.json. This test fails when a kit file is out of
// date. That the two sources are today's strokes and tokens is icons.test.mjs's job.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { site } from "./tokens.mjs";

test("every kit file and every icon it makes match the sources (run npm run brand)", () => {
  const run = spawnSync(process.execPath, ["scripts/brand-kit.mjs", "--tokens", "../brand/brand.tokens.json", "--check"], {
    cwd: site,
    encoding: "utf8",
  });
  assert.equal(run.status, 0, run.stderr || run.stdout);
});
