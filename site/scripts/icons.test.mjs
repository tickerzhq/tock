// The icons are drawn by scripts/icons.mjs from the tokens and from what brand/mark.tock answers. These tests fail when
// a committed icon no longer matches what the program draws today (run npm run icons).

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { HASH_KEY, ICONS, INK, kitSources, sourceHash } from "./icons.mjs";
import { kinds } from "../src/lib/tablet.ts";
import { answer, draw, FILE, PROGRAM, text } from "./mark.mjs";
import { files } from "./run.mjs";
import { headline } from "../../bench/compiler/hand/wide/standing.mjs";
import { build, site } from "./tokens.mjs";

const { colors } = build();

/** Width, height and tEXt chunks of a PNG. */
function png(buf) {
  assert.equal(buf.toString("latin1", 1, 4), "PNG", "not a PNG");
  const text = {};
  for (let at = 8; at < buf.length; ) {
    const len = buf.readUInt32BE(at);
    const type = buf.toString("latin1", at + 4, at + 8);
    if (type === "tEXt") {
      const [k, v] = buf.toString("latin1", at + 8, at + 8 + len).split("\0");
      text[k] = v;
    }
    at += 12 + len;
  }
  return { w: buf.readUInt32BE(16), h: buf.readUInt32BE(20), text };
}

test("icon.svg is what scripts/icons.mjs draws (run npm run icons)", () => {
  const svg = ICONS.find((i) => i.path.endsWith(".svg"));
  assert.equal(readFileSync(join(site, svg.path), "utf8"), svg.svg, "src/app/icon.svg is stale");
});

test("every PNG was drawn from today's drawing, at its size (run npm run icons)", () => {
  for (const icon of ICONS.filter((i) => i.size)) {
    const p = png(readFileSync(join(site, icon.path)));
    assert.deepEqual([p.w, p.h], [icon.size, icon.tall ?? icon.size], icon.path);
    assert.equal(p.text[HASH_KEY], sourceHash(icon.svg, icon.size), `${icon.path} is stale`);
  }
});

test("the brand kit's sources are today's drawing and tokens (run npm run icons)", () => {
  for (const [path, text] of Object.entries(kitSources())) assert.equal(readFileSync(join(site, path), "utf8"), text, `${path} is stale`);
});

/** Contrast of two #rrggbb colors, as WCAG 2.2 counts it. */
function contrast(a, b) {
  const lum = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

// The founder, Dec 28 2026: the icon "doesn't make any sense with the brand and the colors". It was still the old teal
// after the site had turned to carved bone, and nothing said so.
test("the mark wears the site's own stone, and reads on every ground it stands on", () => {
  assert.equal(INK.dark.piece, colors.dark["accent-fill"], "the T is not the bone of the site's buttons");
  for (const [on, ground] of [["dark", INK.ground], ["light", colors.light["surface-page"]], ["light", "#ffffff"], ["dark", "#1f1f1f"]])
    for (const role of ["piece", "socket"]) assert.ok(contrast(INK[on][role], ground) >= 4.5, `${role} is lost on ${ground}`);
});

test("the site draws what the program answers today (run npm run icons)", () => {
  assert.equal(readFileSync(FILE, "utf8"), text(), "src/generated/mark.json is stale");
});

test("the home page runs today's programs on today's interpreter (run npm run icons)", () => {
  for (const [file, want] of Object.entries(files())) assert.equal(readFileSync(join(site, file), "utf8"), want, `${file} is stale`);
});

const rustc = spawnSync("rustc", ["--version"]).status === 0;
test("compiled to a native program, it draws the same mark", { skip: !rustc && "needs rustc" }, () => {
  const input = join(mkdtempSync(join(tmpdir(), "mark-")), "in.json");
  writeFileSync(input, "{}");
  const run = spawnSync(process.execPath, [join(site, "../bench/compiler/tock.mjs"), "run", PROGRAM, input], { encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(JSON.parse(run.stdout), draw());
});

/** Points along a path of M, L, A (circles only) and Z, a tenth of a unit apart or so. */
function walk(d) {
  const out = [];
  let from, start;
  const line = (to) => { for (let i = 0; i <= 60; i++) out.push([0, 1].map((k) => from[k] + ((to[k] - from[k]) * i) / 60)); from = to; };
  for (const [, op, rest] of d.matchAll(/([MLAZ])([^MLAZ]*)/g)) {
    const v = rest.trim().split(/\s+/).map(Number), to = v.slice(-2);
    if (op === "M") start = from = to;
    else if (op === "Z") line(start);
    else if (op === "L") line(to);
    else {
      const [r, , , big, sweep] = v, [dx, dy] = [to[0] - from[0], to[1] - from[1]], h = Math.sqrt(Math.max(0, r * r - (dx * dx + dy * dy) / 4)) / Math.hypot(dx, dy);
      assert.equal(big, 0);
      const k = sweep ? 1 : -1, c = [from[0] + dx / 2 - k * h * dy, from[1] + dy / 2 + k * h * dx];
      const a = Math.atan2(from[1] - c[1], from[0] - c[0]);
      let turn = Math.atan2(to[1] - c[1], to[0] - c[0]) - a;
      if (k * turn < 0) turn += k * 2 * Math.PI;
      for (let i = 0; i <= 120; i++) out.push([c[0] + r * Math.cos(a + (turn * i) / 120), c[1] + r * Math.sin(a + (turn * i) / 120)]);
      from = to;
    }
  }
  return out;
}

test("every cut is 21 wide along its whole length, so each piece fits its socket", () => {
  const { side, cuts } = draw();
  assert.deepEqual(Object.keys(cuts), ["mark", "null", "bool", "number", "text", "list", "map"], "the mark, then the language's kinds of value");
  const inside = ([x, y]) => Math.hypot(x - side / 2, y - side / 2) < side / 2 - 3;
  for (const [name, { piece, socket }] of Object.entries(cuts)) {
    const near = (from, to) => from.filter(inside).map(([x, y]) => Math.min(...to.map(([u, v]) => Math.hypot(u - x, v - y))));
    const [p, s] = [walk(piece), walk(socket)];
    assert.ok([...p, ...s].every(([x, y]) => Math.hypot(x - side / 2, y - side / 2) < side / 2 + 1), `${name} leaves the disk`);
    const gaps = near(p, s);
    assert.ok(Math.min(...gaps) > 209, `${name}: the cut narrows to ${Math.min(...gaps)}`);
    assert.ok(gaps.sort((a, b) => a - b)[gaps.length >> 1] < 211, `${name}: the cut is wider than 21`);
  }
});

test("the tab icon follows the light and dark tab bar", () => {
  const { svg } = ICONS.find((i) => i.path.endsWith(".svg"));
  assert.match(svg, new RegExp(`\\.piece\\{fill:${INK.light.piece}\\}.*prefers-color-scheme:dark\\)\\{\\.piece\\{fill:${INK.dark.piece}\\}`));
});

test("the runner reads a value as brand/tablet.tock does", () => {
  const program = readFileSync(join(site, "../brand/tablet.tock"), "utf8");
  for (const value of [null, true, 0, "", [], {}, { a: [1, "b", { c: null }], d: false }, ...JSON.parse(files()["src/generated/run.json"]).flatMap((p) => [p.input, p.answer])]) {
    const disks = answer(program, { value, columns: 5, rows: 1000 });
    assert.deepEqual(kinds(value), { first: disks.map((d) => d.cut), count: disks.length });
    assert.deepEqual(disks.map((d) => d.row * 5 + d.column), disks.map((_, i) => i));
    for (const d of disks) assert.ok(draw().cuts[d.cut], d.cut);
  }
  let deep = 0;
  for (let i = 0; i < 100_000; i++) deep = [deep];
  assert.deepEqual(kinds(deep, 2), { first: ["list", "list"], count: 100_001 });
});

test("the race's headline is still true of the newest timing", () => {
  const { measures, tasks, languages, fresh } = JSON.parse(files()["src/generated/race.json"]), ids = Object.keys(languages).sort();
  // The words are made from the numbers (bench/compiler/hand/wide/standing.mjs), so what is tested is that nothing on the page is typed.
  const [, title, words] = readFileSync(join(site, "web/home.tock"), "utf8").match(/Block::Race\(\s*"([^"]+)",\s*"([^"]+)"/);
  assert.equal(title, "{raceTitle}");
  for (const field of ["{programs}", "{languages}", "{fresh}", "{freshTimes}"]) assert.ok(words.includes(field), `the race says ${field}`);
  assert.ok(fresh.programs >= 10 && fresh.times > 0, "the programs the compiler was never worked on with stand beside it");
  const at = { tock: 1, c: 1, zig: 1.02, go: 3 }, name = { tock: "tock", c: "C", zig: "Zig", go: "Go" };
  assert.equal(headline(at, name), "Level with C and Zig. Ahead of 1 other.");
  assert.equal(headline({ ...at, tock: 0.5 }, name), "First of 4 languages on time.");
  assert.equal(headline({ ...at, tock: 2 }, name), "Third of 4 languages. Only C and Zig are faster.");
  assert.equal(Object.keys(tasks).length, 14, "every task is shown, the ones tock loses too");
  for (const [id, t] of Object.entries(tasks)) assert.deepEqual(Object.keys(t).sort(), ids, id);
  assert.equal(Object.keys(measures).length, 8, "every measure is shown, the ones tock loses too");
  for (const [id, m] of Object.entries(measures)) if (id !== "build") assert.deepEqual(Object.keys(m).sort(), ids, id);
});
