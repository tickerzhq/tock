// Draws tock's pictures from what the compiler really says: the GitHub social preview and the README header
// (light and dark). It runs `tock check` on tests/fixtures/open_vault.tock, keeps the error and the verdict, writes them
// to brand/preview.txt, and sets them in the site's look: the mark (site/scripts/icons.mjs), Marcellus and Geist
// Mono (site/src/fonts), the home page's stone (site/public/objects) and the site's token colors (site/scripts/tokens.mjs). tests/brand.rs fails when the
// compiler's words change and these pictures still show the old ones, so they can't go stale.
//
//   cargo build --release && node brand/make.mjs
//
// Needs Playwright's Chromium (`cd brand && npm install && npx playwright install chromium` on a new machine).
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { drawing, INK } from "../site/scripts/icons.mjs";
import { build } from "../site/scripts/tokens.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const require = createRequire(import.meta.url);
const { chromium } = require("playwright");

// 1. What the compiler says today.
const bin = join(root, "target/release/tock");
const dir = mkdtempSync(join(tmpdir(), "tock-brand-"));
copyFileSync(join(root, "tests/fixtures/open_vault.tock"), join(dir, "vault.tock"));
let stdout = "", stderr = "";
try {
  execFileSync(bin, ["check", dir], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
} catch (e) {
  // A refused program exits 1. That's the point.
  stdout = e.stdout;
  stderr = e.stderr;
}
const block = stderr.split("\n").slice(0, stderr.split("\n").indexOf(""));
const verdict = stdout.trim().split("\n").at(-1);
if (!block[0]?.startsWith("error[") || verdict !== "failed") {
  throw new Error(`tock said something unexpected:\n${stderr}\n${stdout}`);
}
const lines = [...block, verdict];
writeFileSync(join(here, "preview.txt"), lines.join("\n") + "\n");

// 2. The same lines in the site's terminal colors: the message and the carets red, rustc's gutter quiet,
// the code plain, the verdict red.
const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
function paint(line) {
  if (line.startsWith("error[")) return `<b class="err">${esc(line)}</b>`;
  if (line === "failed") return `<b class="err verdict">failed</b>`;
  const m = line.match(/^(\s*\d*\s*)(\||-->)(.*)$/);
  if (!m) return esc(line);
  const [, num, bar, rest] = m;
  if (bar === "-->") return `<span class="gut">${esc(num)}--&gt;${esc(rest)}</span>`;
  const carets = rest.match(/^(\s*)(\^+)(.*)$/);
  if (carets) return `<span class="gut">${esc(num)}|</span>${esc(carets[1])}<span class="err">${carets[2]}${esc(carets[3])}</span>`;
  return `<span class="gut">${esc(num)}|</span>${esc(rest)}`;
}
const term = [`<span class="gut">$</span> tock check`, ...lines.map(paint)].join("\n");

// Inlined: a page made with setContent can't read file:// fonts, and a fallback face would break the caret alignment.
const font = (file) => `data:font/woff2;base64,${readFileSync(join(root, "site/src/fonts", file)).toString("base64")}`;
const svg = (s) => `data:image/svg+xml;base64,${Buffer.from(s).toString("base64")}`;
const { colors } = build();
const STONE = `data:image/avif;base64,${readFileSync(join(root, "site/public/objects/bulla-1500.avif")).toString("base64")}`;
const THEMES = {
  // The README header sits on GitHub's own canvas, so it reads as part of the page; everything on it is a token.
  dark: { bg: "#0d1117", t: colors.dark },
  light: { bg: "#ffffff", t: colors.light },
  // The social preview is a card of its own, on the site's page color.
  card: { bg: colors.dark["surface-page"], t: colors.dark },
};

function page({ theme, w, h, tile, name, title, code, pad, gap, card }) {
  const { bg, t } = THEMES[theme];
  // The README header is what the compiler said, on GitHub's page; the social preview is the home's share card.
  const out = card ? "" : `<pre>${term}</pre>`;
  return `<!doctype html><meta charset="utf-8"><style>
  @font-face { font-family: S; src: url(${font("Marcellus-Latin.woff2")}); }
  @font-face { font-family: M; src: url(${font("GeistMono-Latin.woff2")}); font-weight: 100 900; }
  html, body { margin: 0; width: ${w}px; height: ${h}px; background: ${bg}; color: ${t["text-primary"]}; }
  /* rustc prints -->, not an arrow: no ligatures */
  * { font-variant-ligatures: none; font-feature-settings: "liga" 0, "calt" 0; }
  body { box-sizing: border-box; padding: ${pad}px; display: flex; flex-direction: column; justify-content: center; gap: ${gap}px; }
  body.card { justify-content: space-between; background: ${bg} url(${STONE}) 525px -160px / 960px no-repeat; }
  header { display: flex; align-items: center; gap: ${tile * 0.36}px; }
  header img { width: ${tile}px; height: ${tile}px; }
  header span { font: 400 ${name}px/1 S; letter-spacing: -0.02em; }
  h1 { margin: 0; max-width: ${card ? 560 : w}px; font: 400 ${title}px/0.98 S; letter-spacing: -0.03em; }
  pre { margin: 0; font: 400 ${code}px/1.42 M; white-space: pre; }
  b { font-weight: 600; } .err { color: ${t["state-error"]}; } .gut { color: ${t["text-tertiary"]}; }
  .verdict { font-weight: 700; } .verdict { display: inline-block; margin-top: 0.35em; }
</style><body class="${card ? "card" : ""}"><header><img src="${svg(drawing({ on: INK[theme === "light" ? "light" : "dark"] }))}" alt=""><span>tock</span></header><h1>${card ? "A language that doesn’t say anything." : "It says no."}</h1>${out}</body>`;
}

const SHOTS = [
  // GitHub social preview: 1280×640 is GitHub's "best display" size; the file must stay under 1 MB.
  { file: "social-preview.png", theme: "card", w: 1280, h: 640, tile: 60, name: 46, title: 100, code: 21, pad: 64, gap: 30, scale: 1, card: true },
  // README header, drawn at twice its 830 px display width.
  { file: "readme-dark.png", theme: "dark", w: 830, h: 380, tile: 36, name: 28, title: 72, code: 12.4, pad: 34, gap: 18, scale: 2 },
  { file: "readme-light.png", theme: "light", w: 830, h: 380, tile: 36, name: 28, title: 72, code: 12.4, pad: 34, gap: 18, scale: 2 },
];

const browser = await chromium.launch(
  process.env.PW_CHROMIUM ? { executablePath: process.env.PW_CHROMIUM } : {},
);
for (const s of SHOTS) {
  const ctx = await browser.newContext({ viewport: { width: s.w, height: s.h }, deviceScaleFactor: s.scale });
  const p = await ctx.newPage();
  await p.setContent(page(s), { waitUntil: "load" });
  await p.evaluate(() => Promise.all(["400 20px S", "400 20px M", "700 20px M"].map((f) => document.fonts.load(f))));
  const loaded = await p.evaluate(() => document.fonts.check("700 20px M") && document.fonts.check("400 20px S") && [...document.fonts].every((f) => f.status === "loaded"));
  if (!loaded) throw new Error(`${s.file}: Marcellus or Geist Mono did not load`);
  const overflow = await p.evaluate(() => document.body.scrollHeight > innerHeight || document.body.scrollWidth > innerWidth);
  if (overflow) throw new Error(`${s.file}: the words don't fit`);
  await p.screenshot({ path: join(here, s.file) });
  await ctx.close();
  console.log(`brand/${s.file}`, `${s.w * s.scale}×${s.h * s.scale}`);
}
await browser.close();
const kb = readFileSync(join(here, "social-preview.png")).length / 1024;
if (kb > 1000) throw new Error(`social-preview.png is ${kb.toFixed(0)} KB; GitHub's limit is 1 MB`);
