// Labs wears the Tickerz mark as tickerz.com draws it (founder, Dec 15 2026: "the logo on labs is different").
// The tab icon is tickerz.com's public/favicon.svg, the mark on a blue disc (Dec 25 2026); the nav and /mark.svg are the
// tape-3 mark, never the retired solid mark or a teal one. The icon files are tickerz.com's, byte for byte.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (p) => readFileSync(new URL(`../${p}`, import.meta.url), "utf8");

test("the tab icon is Tickerz's blue disc", () => {
  const icon = read("app/icon.svg");
  assert.match(icon, /<circle cx="600" cy="600" r="600" fill="#205CFF"\/>/, "Tickerz's blue, tokens.css --tk-brand");
  assert.ok(!/#42d8cc|#060606/i.test(icon), "no teal mark and no ink squircle");
});

test("the share card and the browser bar use the paper ground", () => {
  const card = read("app/card.tsx").match(/GROUND="(#\w+)"/)[1];
  assert.match(read("app/layout.tsx"), new RegExp(`themeColor:"${card}"`));
  // --tk-bg on paper, OKLCH to sRGB (CSS Color 4).
  const paper = [...read("app/tokens.css").matchAll(/--tk-bg: oklch\(([\d.]+)% ([\d.]+) ([\d.]+)\)/g)].at(-1).slice(1).map(Number);
  assert.equal(hex(paper), card);
});

function hex([l, c, h]) {
  const L = l / 100, a = c * Math.cos((h * Math.PI) / 180), b = c * Math.sin((h * Math.PI) / 180);
  const [x, y, z] = [L + 0.3963377774 * a + 0.2158037573 * b, L - 0.1055613458 * a - 0.0638541728 * b, L - 0.0894841775 * a - 1.291485548 * b].map((v) => v ** 3);
  return "#" + [4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z, -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z, -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z]
    .map((v) => Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055)).toString(16).padStart(2, "0")).join("").toUpperCase();
}

test("the nav and /mark.svg draw the tape-3 mark", () => {
  const page = read("app/Plate.tsx");
  assert.match(page, /clipPath="url\(#labs-mark\)" fill="currentColor"><rect x="100" y="328\.333"/);
  assert.ok(!/fill="currentColor"><path d="M160 320H580/.test(page), "the solid mark is retired");
  const mark = read("public/mark.svg");
  assert.match(mark, /clip-path=/);
  assert.match(mark, /fill="#EBEBEB"/);
});
