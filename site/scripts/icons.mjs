// Draws tock's mark everywhere an icon is a file. The shape is what brand/mark.tock answers (scripts/mark.mjs runs it)
// and every color is a token (src/lib/tokens.ts), so changing either one changes every icon: `npm run icons` runs
// before each build. DESIGN.md, "The mark", says what it is.
//
//   src/app/icon.svg                     the tab icon: no tile, its colors follow the reader's light or dark tab bar
//   ../editors/vscode/icon.png           the VS Code extension's icon, a tile with rounded corners
//   ../brand/mark.svg, brand.tokens.json the brand kit's sources; `npm run brand` then draws favicon.ico,
//                                        apple-icon.png, the manifest's icons and public/brand/kit
//   ../brand/mark-live-*.svg            the README's header: the mark while someone edits its numbers
//   ../brand/x-header.png                the header of a profile: values in their cuts, laid out by brand/tablet.tock
//   drawing()                            the mark in brand/make.mjs's pictures
//
// Each PNG carries a hash of the drawing it was made from, so scripts/icons.test.mjs fails when a drawing changes and
// its pictures weren't redrawn.

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { crc32 } from "node:zlib";
import { Resvg } from "@resvg/resvg-js";
import { answer, draw, redraws } from "./mark.mjs";
import { build, site } from "./tokens.mjs";

const { colors } = build();

const { side, cuts } = draw();

/** The mark's colors on the site's dark page, where the tile is, and on a pale one. */
const ink = (t) => ({ piece: t["mark-piece"], socket: t["mark-socket"] });
export const INK = { ground: colors.dark["surface-page"], dark: ink(colors.dark), light: ink(colors.light) };

const VIEW = 512;
const n = (v) => String(Number(v.toFixed(3)));
const svg = (body) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${VIEW} ${VIEW}">${body}</svg>\n`;

/** The mark's two pieces, `share` of the view wide and in the middle of it. */
function pieces(share, fill) {
  const scale = (VIEW * share) / side, at = n((VIEW * (1 - share)) / 2);
  return `<g transform="translate(${at} ${at}) scale(${Number(scale.toFixed(6))})"><path ${fill("piece")} d="${cuts.mark.piece}"/><path ${fill("socket")} d="${cuts.mark.socket}"/></g>`;
}

/**
 * The mark alone, or on a tile when `tile` gives the tile's corner as a share of its side (0 is a full-bleed square for
 * platforms that round it themselves). `share` is how much of the view the mark spans.
 */
export function drawing({ share = 1, tile, on = INK.dark }) {
  const ground = tile === undefined ? "" : `<rect width="${VIEW}" height="${VIEW}"${tile ? ` rx="${n(VIEW * tile)}"` : ""} fill="${INK.ground}"/>`;
  return svg(ground + pieces(share, (role) => `fill="${on[role]}"`));
}

/** The tab icon: the bare disk as large as the tab allows, in the colors of the reader's tab bar. */
const rule = ({ piece, socket }) => `.piece{fill:${piece}}.socket{fill:${socket}}`;
export const tab = () => svg(`<style>${rule(INK.light)}@media (prefers-color-scheme:dark){${rule(INK.dark)}}</style>${pieces(1, (role) => `class="${role}"`)}`);

/** The README's header: the program's four numbers beside the mark, edited once and left as they were. */
export function live(theme) {
  const { drawn, steps } = redraws(), { socket } = INK[theme], t = colors[theme];
  /** A value over the edits, keeping only the moments it changes. */
  const play = (attribute, value) => {
    const kept = steps.map((s) => [n(s.when), value(s)]).filter(([, v], i, all) => i === 0 || v !== all[i - 1][1]);
    return `<animate attributeName="${attribute}" calcMode="discrete" begin="1s" dur="5s" keyTimes="${kept.map(([when]) => when).join(";")}" values="${kept.map(([, v]) => v).join(";")}"/>`;
  };
  const shape = (role) => `<path fill="${INK[theme][role]}" d="${cuts.mark[role]}">${play("d", (s) => drawn[s.key][role])}</path>`;
  const lines = Object.entries(steps[0].numbers).map(([name, home], row) => {
    const y = 78 + row * 52, seen = [...new Set(steps.map((s) => s.numbers[name]))];
    const number = (v) => `<text x="${40 + 16.8 * (name.length + 7)}" y="${y}" fill="${socket}" visibility="${v === home ? "visible" : "hidden"}">${v}${seen.length > 1 ? play("visibility", (s) => (s.numbers[name] === v ? "visible" : "hidden")) : ""}</text>`;
    return `<text x="40" y="${y}" fill="${t["text-secondary"]}" xml:space="preserve">let ${name} = </text>${seen.map(number).join("")}`;
  });
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 664 300"><g font-family="ui-monospace,SFMono-Regular,Menlo,Consolas,monospace" font-size="28">${lines.join("")}</g><g transform="translate(384 20) scale(${n(260 / side)})">${shape("piece")}${shape("socket")}</g></svg>\n`;
}

/**
 * Values in tock's cuts, one disk each, `columns` across. brand/tablet.tock reads the values and places the disks. A disk
 * is 89 of 105 parts of its place: the gap between two is 16, a little under the cut.
 */
export function tablet({ value, columns, rows }) {
  const place = (side * 105) / 89, at = (i) => n(i * place + (place - side) / 2);
  const disks = answer(readFileSync(join(site, "../brand/tablet.tock"), "utf8"), { value, columns, rows });
  if (disks.length < columns * rows) throw new Error(`${disks.length} values do not fill ${columns} by ${rows}`);
  const body = disks.map(({ cut, column, row }) => `<g transform="translate(${at(column)} ${at(row)})"><path fill="${INK.dark.piece}" d="${cuts[cut].piece}"/><path fill="${INK.dark.socket}" d="${cuts[cut].socket}"/></g>`);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${n(columns * place)} ${n(rows * place)}"><rect width="100%" height="100%" fill="${INK.ground}"/>${body.join("")}</svg>\n`;
}
/** What the home page's two small programs are given and what they answer, in that order. */
const RUNS = ["chat", "coins"].flatMap((id) => {
  const given = JSON.parse(readFileSync(join(site, `run/${id}.json`), "utf8"));
  return [given, answer(readFileSync(join(site, `run/${id}.tock`), "utf8"), given)];
});

/** Every icon: its repo path, the drawing it comes from, and its pixel width (none for an SVG), with its height when it is not square. */
export const ICONS = [
  { path: "src/app/icon.svg", svg: tab() },
  // The VS Code extension's icon, in the marketplace and the extensions list (editors/vscode/package.json).
  { path: "../editors/vscode/icon.png", svg: drawing({ tile: 1 / 6, share: 0.72 }), size: 256 },
  { path: "../brand/x-header.png", svg: tablet({ value: RUNS, columns: 12, rows: 4 }), size: 1500, tall: 500 },
  { path: "../brand/mark-live-dark.svg", svg: live("dark") },
  { path: "../brand/mark-live-light.svg", svg: live("light") },
];

/** The brand kit's two sources, as they should be today. */
const TOKENS = "../brand/brand.tokens.json";
export function kitSources() {
  const kit = JSON.parse(readFileSync(join(site, TOKENS), "utf8"));
  for (const [name, node] of Object.entries(kit.color)) {
    if (name.startsWith("$")) continue;
    const hex = colors.dark[name];
    node.$value = { colorSpace: "srgb", components: [1, 3, 5].map((i) => Number((parseInt(hex.slice(i, i + 2), 16) / 255).toFixed(4))), hex };
  }
  return { "../brand/mark.svg": svg(pieces(1, (role) => `fill="role:${role}"`)), [TOKENS]: `${JSON.stringify(kit, null, 2)}\n` };
}

/** What a picture is drawn from: the drawing and its size. A PNG carries this in a tEXt chunk. */
export const sourceHash = (svg, size) => createHash("sha256").update(`${size}\n${svg}`).digest("hex").slice(0, 16);
export const HASH_KEY = "tock:drawing";

/** Adds a tEXt chunk right after IHDR. */
function stamp(png, key, value) {
  const data = Buffer.from(`${key}\0${value}`, "latin1");
  const chunk = Buffer.alloc(12 + data.length);
  chunk.writeUInt32BE(data.length, 0);
  chunk.write("tEXt", 4, "latin1");
  data.copy(chunk, 8);
  chunk.writeUInt32BE(crc32(chunk.subarray(4, 8 + data.length)), 8 + data.length);
  const ihdrEnd = 8 + 8 + png.readUInt32BE(8) + 4;
  return Buffer.concat([png.subarray(0, ihdrEnd), chunk, png.subarray(ihdrEnd)]);
}

/** The bytes of one icon, drawn by the brand kit's renderer. */
export function render({ svg, size }) {
  if (!size) return Buffer.from(svg);
  return stamp(Buffer.from(new Resvg(svg, { fitTo: { mode: "width", value: size } }).render().asPng()), HASH_KEY, sourceHash(svg, size));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const files = [...ICONS.map((icon) => [icon.path, render(icon)]), ...Object.entries(kitSources())];
  for (const [path, bytes] of files) {
    const file = join(site, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, bytes);
    console.log(`icons: ${path}, ${(bytes.length / 1024).toFixed(1)} KB`);
  }
}
