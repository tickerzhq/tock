// The two launch films as /built plays them: a small copy and a still of each, from the full renders of film/make.mjs.
//   npm run films        needs film/out/numbers.mp4 and film/out/evolve.mp4, and ffmpeg. The copies are committed
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { last } from "../../film/launch/program.mjs";

const site = join(dirname(fileURLToPath(import.meta.url)), "..");
/** The moment of each film its still shows, in seconds. */
export const STILLS = { numbers: 6.6, evolve: 3.4 };
export const hash = (path) => createHash("sha256").update(readFileSync(path)).digest("hex").slice(0, 16);

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  mkdirSync(join(site, "public/film"), { recursive: true });
  const out = {};
  for (const [id, still] of Object.entries(STILLS)) {
    const from = join(site, "../film/out", `${id}.mp4`), film = join(site, "public/film", `${id}.mp4`), poster = join(site, "public/film", `${id}.webp`);
    if (!existsSync(from)) throw new Error(`no ${from}: render it with node film/make.mjs --film ${id}`);
    const run = (...args) => execFileSync("ffmpeg", ["-v", "error", "-y", ...args.map(String)], { stdio: "inherit" });
    run("-i", from, "-vf", "fps=30,scale=1280:-2:flags=lanczos", "-c:v", "libx264", "-preset", "slow", "-crf", 27, "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart", film);
    run("-ss", still, "-i", from, "-frames:v", 1, "-vf", "scale=1280:-2:flags=lanczos", "-c:v", "libwebp", "-quality", 82, poster);
    out[id] = { seconds: Math.round(last(id) / 1000), film: hash(film), still: hash(poster) };
  }
  writeFileSync(join(site, "src/generated/films.json"), `${JSON.stringify(out, null, 2)}\n`);
  console.log(`films: ${Object.keys(out).join(" and ")} in public/film`);
}
