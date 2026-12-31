import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { ImageResponse } from "next/og";
import sharp from "sharp";
import content from "@/generated/content.json";
import drawing from "@/generated/mark.json";
import { thing } from "@/lib/objects";
import { colors } from "@/lib/tokens";

// The share card every page gets: 1200 x 630, made at build time. A card is the page's opening (components/Plate.tsx)
// seen from far away: its carved object, one line in Marcellus and the mark. A feed shows a card about 350 px wide,
// so nothing else is on it; the page's description goes in og:description, where the app sets it in its own type.
//
// next/og (Satori and resvg) draws the words. It cannot read AVIF, so sharp lays them over the object and writes a JPEG:
// a PNG of a photograph is about a megabyte, and WhatsApp drops a picture that heavy.

export const CARD = { width: 1200, height: 630 } as const;
export const CARD_TYPE = "image/jpeg";

const c = colors.dark;
const PAD = 64;
const MONO = "Geist Mono";
const DISPLAY = "Marcellus";

// Satori reads TrueType or WOFF, not the site's WOFF2, so these are the same fonts written as WOFF with fontTools
// (Geist Mono cut to one weight with varLib.instancer).
const font = (file: string) => readFile(join(process.cwd(), "src/fonts/static", file));
const fonts = Promise.all([
  font("Marcellus-400.woff").then((data) => ({ name: DISPLAY, data, weight: 400 as const })),
  font("GeistMono-400.woff").then((data) => ({ name: MONO, data, weight: 400 as const })),
  font("GeistMono-700.woff").then((data) => ({ name: MONO, data, weight: 700 as const })),
]);

/** Where an object stands: its square's side and its left and top edge, in card px. */
type Place = { size: number; left: number; top: number };
const REST: Place = { size: 780, left: 540, top: -75 };
const PLACE: Record<string, Place> = {
  bulla: { size: 900, left: 492, top: -150 },
  seal: { size: 780, left: 560, top: -75 },
  pillars: { size: 700, left: 510, top: -35 },
  circle: { size: 680, left: 530, top: -25 },
  tiles: { size: 780, left: 600, top: -75 },
};
const TILE: Place = { size: 500, left: 636, top: 65 };
/** Objects with no edge (stones, a tray, a horizon) cover the card and fade under the words, as on the page. */
const FIELD = new Set(["contact", "tray", "horizon"]);

const ground = { create: { ...CARD, channels: 4 as const, background: c["surface-page"] } };
const clear = { create: { ...CARD, channels: 4 as const, background: { r: 0, g: 0, b: 0, alpha: 0 } } };
const fade = Buffer.from(
  `<svg width="1200" height="630"><linearGradient id="g"><stop offset="0.3" stop-color="${c["surface-page"]}"/><stop offset="0.85" stop-color="${c["surface-page"]}" stop-opacity="0"/></linearGradient><path fill="url(#g)" d="M0 0h1200v630H0z"/></svg>`,
);
const alpha = (png: Buffer) => sharp(png).ensureAlpha().extractChannel(3).raw().toBuffer();

/** The object alone, card-sized. `tile` is one of the 21 tablets on the tour's sheet, in the order of lib/tile.ts. */
async function carving(object: string, tile?: number) {
  const file = join(process.cwd(), "public/objects", `${object}-1500.avif`);
  if (FIELD.has(object)) return sharp(file).resize({ width: 1200 }).extract({ left: 0, top: 300, ...CARD }).png().toBuffer();
  const { size, left, top } = tile === undefined ? (PLACE[object] ?? REST) : TILE;
  const art = tile === undefined ? sharp(file) : sharp(await sharp(file).extract({ left: (tile % 3) * 250, top: Math.floor(tile / 3) * 250, width: 250, height: 250 }).png().toBuffer());
  const x = Math.max(0, -left), y = Math.max(0, -top);
  const input = await sharp(await art.resize(size, size, { fit: "cover" }).png().toBuffer())
    .extract({ left: x, top: y, width: Math.min(size - x, CARD.width - Math.max(0, left)), height: Math.min(size - y, CARD.height - Math.max(0, top)) })
    .png()
    .toBuffer();
  return sharp(clear).composite([{ input, left: Math.max(0, left), top: Math.max(0, top) }]).png().toBuffer();
}

const draw = async (words: React.ReactElement) => Buffer.from(await new ImageResponse(words, { ...CARD, fonts: await fonts }).arrayBuffer());

async function respond(layers: Buffer[]) {
  const flat = await sharp(ground).composite(layers.map((input) => ({ input }))).png().toBuffer();
  const jpeg = await sharp(flat).flatten({ background: c["surface-page"] }).jpeg({ quality: 90, chromaSubsampling: "4:4:4", mozjpeg: true }).toBuffer();
  return new Response(new Uint8Array(jpeg), { headers: { "Content-Type": CARD_TYPE } });
}

/** The mark and the name, the corner of every card (DESIGN.md, "The mark"). */
function Mark() {
  return (
    <div style={{ display: "flex", alignItems: "center", gap: 18 }}>
      <svg width={60} height={60} viewBox={`0 0 ${drawing.side} ${drawing.side}`}>
        <path d={drawing.cuts.mark.piece} fill={c["mark-piece"]} />
        <path d={drawing.cuts.mark.socket} fill={c["mark-socket"]} />
      </svg>
      <span style={{ fontFamily: DISPLAY, fontSize: 46, letterSpacing: "-0.02em", color: c["text-primary"] }}>tock</span>
    </div>
  );
}

const AIR = 20;
const SIZES = [144, 132, 120, 108, 96, 84, 72, 64];
/** A write-up is named in its own words, so its card may go smaller than a page's. */
const LONG = [84, 72, 64, 56, 50, 44];

/** True when no pixel of the words comes within AIR of the stone, or runs up into the mark. */
function stands(words: Buffer, stone: Buffer | null) {
  for (let y = 0; y < CARD.height; y++)
    for (let x = 0; x < CARD.width; x++) {
      if (words[y * CARD.width + x] < 32) continue;
      if (y < 160 || x > CARD.width - PAD) return false;
      if (stone) for (let d = 0; d <= AIR && x + d < CARD.width; d++) if (stone[y * CARD.width + x + d] > 32) return false;
    }
  return true;
}

/** A page's card. `page` picks the object (lib/objects.ts); `line` is the page's own headline, as large as the ground
 * beside the stone allows. A line that fits at no size fails the build. */
export async function card({ page, line, tile, long }: { page: string; line: string; tile?: number; long?: boolean }) {
  const { object } = thing(page);
  const field = FIELD.has(object);
  const art = await carving(object, tile);
  const stone = field ? null : await alpha(art);
  const frame = { width: "100%", height: "100%", display: "flex", padding: `${PAD - 8}px ${PAD}px` } as const;
  const mark = await draw(<div style={{ ...frame, alignItems: "flex-start" }}><Mark /></div>);
  for (const width of [520, 580])
    for (const fontSize of long ? LONG : SIZES) {
      const words = await draw(
        <div style={{ ...frame, alignItems: "flex-end" }}>
          <div style={{ display: "flex", width, fontFamily: DISPLAY, fontSize, lineHeight: 0.98, letterSpacing: "-0.03em", color: c["text-primary"] }}>{line}</div>
        </div>,
      );
      if (stands(await alpha(words), stone)) return respond([art, ...(field ? [fade] : []), mark, words]);
    }
  throw new Error(`${page}: "${line}" does not fit beside its object at any size`);
}

/** What a card shows, in words, for a reader who can't see it. */
export const about = (page: string, line: string) => `tock. ${line.replace(/([^.?])$/, "$1.")} ${thing(page).about}.`;

/** A line in a program card's terminal: a gutter (line numbers, rustc's bars) in the quiet color, then the text. */
export type Line = { gutter?: string; text: string; tone?: "error" | "warning" | "muted" | "code" };
const TONE = { error: c["state-error"], warning: c["state-warning"], muted: c["text-tertiary"], code: c["text-primary"] };

/** A shared program's card: what the compiler said about it is the picture. */
export async function programCard({ name, ok, lines }: { name: string; ok: boolean; lines: Line[] }) {
  // The longest line decides the size, so real output never gets cut: 30 px, down to 17 for long lines.
  const longest = Math.max(...lines.map((l) => (l.gutter ?? "").length + l.text.length), 1);
  const size = Math.max(17, Math.min(30, Math.floor((CARD.width - 2 * PAD) / (longest * 0.6))));
  return respond([await draw(
    <div style={{ width: "100%", height: "100%", display: "flex", flexDirection: "column", justifyContent: "space-between", padding: `${PAD - 8}px ${PAD}px` }}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <Mark />
        <span style={{ fontFamily: MONO, fontWeight: 700, fontSize: 40, color: ok ? c["accent-text"] : c["state-error"] }}>{ok ? "ok" : "failed"}</span>
      </div>
      <div style={{ display: "flex", flexDirection: "column", gap: 28 }}>
        <div style={{ display: "flex", fontFamily: DISPLAY, fontSize: Math.min(120, Math.floor(1072 / (name.length * 0.52))), lineHeight: 0.98, letterSpacing: "-0.03em", color: c["text-primary"] }}>{name}</div>
        <div style={{ display: "flex", flexDirection: "column", fontFamily: MONO, fontSize: size, lineHeight: 1.4 }}>
          {lines.map((l, i) => (
            <div key={i} style={{ display: "flex", whiteSpace: "pre", color: TONE[l.tone ?? "code"] }}>
              {l.gutter ? <span style={{ color: c["text-tertiary"] }}>{l.gutter}</span> : null}
              <span>{l.text}</span>
            </div>
          ))}
        </div>
      </div>
    </div>,
  )]);
}

/** A rustc-style diagnostic as the compiler rendered it: the gutter quiet, the message and the carets in
 * the error or warning color, the code itself plain. */
export function diagLines(rendered: string): Line[] {
  const lines = rendered.trimEnd().split("\n");
  const tone = lines[0].startsWith("warning") ? "warning" : "error";
  return lines.map((line, i) => {
    if (i === 0) return { text: line, tone };
    const arrow = line.match(/^(\s*-->)(.*)$/);
    if (arrow) return { gutter: arrow[1], text: arrow[2], tone: "muted" };
    const bar = line.match(/^(\s*\d*\s*\|)(.*)$/);
    if (!bar) return { text: line, tone: "code" };
    return { gutter: bar[1], text: bar[2], tone: /^\s*\^/.test(bar[2]) ? tone : "code" };
  });
}
