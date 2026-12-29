// Draws the film into out/.   node render.mjs            out/tock.mp4, with the sound sound.mjs wrote
//                             node render.mjs --stills 0,3.2   those seconds as pictures, to look at
import { bundle } from "@remotion/bundler";
import { renderMedia, renderStill, selectComposition } from "@remotion/renderer";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const here = (f) => fileURLToPath(new URL(f, import.meta.url));
const CHROME = "/opt/pw-browsers/chromium";
const browser = existsSync(CHROME) ? { browserExecutable: CHROME, chromeMode: "chrome-for-testing" } : {};
mkdirSync(here("out"), { recursive: true });
const serveUrl = await bundle({ entryPoint: here("src/index.jsx"), publicDir: here("../site/src/fonts") });
const composition = await selectComposition({ serveUrl, id: "tock", ...browser });
const i = process.argv.indexOf("--stills");
if (i > 0) {
  for (const s of (process.argv[i + 1] ?? "0,3,6.9,10.6,14,18.5,21.2,26.5,29,34.5,40").split(",").map(Number)) {
    await renderStill({ serveUrl, composition, frame: Math.min(composition.durationInFrames - 1, Math.round(s * composition.fps)), output: here(`out/still-${String(s).padStart(5, "0")}.png`), ...browser });
  }
} else {
  await renderMedia({ serveUrl, composition, codec: "h264", crf: 16, pixelFormat: "yuv420p", muted: true, outputLocation: here("out/picture.mp4"), concurrency: 2, ...browser });
  execFileSync("ffmpeg", ["-y", "-v", "error", "-i", here("out/picture.mp4"), "-i", here("out/sound.wav"), "-c:v", "copy", "-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart", "-shortest", here("out/tock.mp4")]);
  console.log("out/tock.mp4");
}
