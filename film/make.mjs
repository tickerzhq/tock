#!/usr/bin/env node
// Makes the film: compiles film.tock, asks it for every frame and for the sound, and has ffmpeg pack them.
//   node film/make.mjs                       out/tock.mp4, 1920 by 1080, 60 frames a second
//   node film/make.mjs --width 320 --fps 15  a small one in about a minute, to look at the motion
//   node film/make.mjs --at 5000,19200       single moments, in thousandths of a second, as pictures in out/
//   node film/make.mjs --film numbers        a launch film, out/numbers.mp4, with the same flags. The others are evolve and talk
// Nothing here draws. film.tock gets a time and a row, and gives back colors. Every finished second is kept in out/,
// so a run that was stopped goes on where it was. Change a film's program and that folder has to go first. Needs rustc and ffmpeg.
import { copyFileSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { execFileSync, spawn } from "node:child_process";
import { cpus } from "node:os";
import { join } from "node:path";
import { compile } from "../bench/compiler/tock.mjs";
const HERE = new URL("./", import.meta.url).pathname, STEP = 80;
const read = (name) => JSON.parse(readFileSync(join(HERE, name), "utf8"));
const bits = (x) => x.toString(2).replaceAll("0", "").length;

/** The program with its constants in front: the letters of the address, and one round of the live loop. */
export function program() {
  const font = read("font.json"), round = read("round.json"), source = readFileSync(join(HERE, "film.tock"), "utf8");
  const chars = Array.from({ length: 94 }, (_, k) => String.fromCharCode(k + 33)), list = (xs) => `[${xs.join(", ")}]`;
  // The thing the film says first: its listener has 4, then 2, then 1, then 0 of its eight lights wrong.
  const shown = round.test.findIndex((x, i) => round.learn.map((l) => bits(l[i][1] ^ x)).join("") === "4210" && bits(x) > 2 && bits(x) < 6);
  if (shown < 0) throw new Error("no thing is missed by 4, 2, 1 and 0");
  // The largest disk of whole marks that is not more than the rounds the loop had run.
  const inside = (e) => { let n = 0; for (let i = -70; i <= 70; i++) for (let j = -70; j <= 70; j++) if (i * i + j * j < e) n++; return n; };
  let edge = 1; while (inside(edge + 1) <= round.count) edge++;
  return {
    shown: round.test[shown], marks: inside(edge),
    text: [
      `let FONT = "${["S", "M"].map((f) => chars.map((c) => font[f].glyphs[c] ?? "(".repeat(48 * 64)).join("")).join("")}"`,
      `let WIDE = ${list(["S", "M"].map((f) => list(chars.map((c) => font[f].wide[c] ?? 0))))}`,
      `let TEST = ${JSON.stringify(round.test)}`, `let HEARD = ${JSON.stringify(round.learn)}`, `let TOLD = ${JSON.stringify(round.taught)}`,
      `let SHOWN = ${shown}`, `let EDGE = ${edge}`, source,
    ].join("\n"),
  };
}

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const flag = (name, or) => { const i = process.argv.indexOf(`--${name}`); return i < 0 ? or : process.argv[i + 1]; };
  const W = +flag("width", 1920), H = (W * 9) / 16, FPS = +flag("fps", 60), HANDS = +flag("hands", Math.max(1, cpus().length - 1)), at = flag("at");
  const NAME = flag("film", "tock"), LAUNCH = NAME === "tock" ? null : await import("./launch/program.mjs"), OUT = LAUNCH ? join(HERE, "out", NAME) : join(HERE, "out");
  if (LAUNCH && !LAUNCH.FILMS.includes(NAME)) throw new Error(`no film ${NAME}: there are tock, ${LAUNCH.FILMS.join(", ")}`);
  const LAST = LAUNCH?.last(NAME) ?? 23500, VOLUME = LAUNCH?.VOLUME ?? "volume=9dB,alimiter=limit=0.8:attack=2:release=60:level=false";
  const VOICE = LAUNCH?.VOICED.includes(NAME) && join(HERE, "out/voice.raw"), BUILD = join(OUT, "build"), FRAMES = join(OUT, `frames-${W}-${FPS}`), png = (t) => join(FRAMES, `${String(t).padStart(5, "0")}.png`), began = Date.now();
  mkdirSync(BUILD, { recursive: true }); mkdirSync(FRAMES, { recursive: true });
  writeFileSync(join(BUILD, "prog.rs"), compile((LAUNCH ?? { program }).program(NAME).text));
  copyFileSync(join(HERE, "../bench/compiler/rt.rs"), join(BUILD, "rt.rs")); copyFileSync(join(HERE, "film.rs"), join(BUILD, "main.rs"));
  execFileSync("rustc", ["--edition=2024", "-O", "-Ctarget-cpu=native", "-Ccodegen-units=1", "-Awarnings", "-o", "film", "main.rs"], { cwd: BUILD, stdio: "inherit" });
  const run = (command, args) => new Promise((ok, no) => spawn(command, args.map(String), { stdio: ["ignore", "inherit", "inherit"] }).on("exit", (c) => (c === 0 ? ok() : no(new Error(`${command} stopped`)))));
  const film = join(BUILD, "film"), raw = ["-f", "rawvideo", "-pix_fmt", "rgb24", "-s", `${W}x${H}`];
  const times = at ? at.split(",").map(Number) : Array.from({ length: Math.floor((LAST * FPS) / 1000) }, (_, i) => Math.floor((i * 1000) / FPS));
  const sound = join(OUT, "sound.raw");
  if (!at) { await run(film, [0, LAST, LAUNCH?.STEP ?? STEP, sound, ...(LAUNCH?.ROOM ? ["room"] : []), ...(VOICE ? [VOICE] : [])]); if (statSync(sound).size !== LAST * 48 * 4) throw new Error("the sound is not whole"); }
  const quietly = ["-v", "error", "-y"], look = ["-c:v", "libx264", "-preset", "slow", "-crf", 16, "-pix_fmt", "yuv420p", "-colorspace", "bt709"];
  // One second of the film at a time: tock's rows go straight into ffmpeg, so nothing but the finished second is kept.
  const pour = (list, args, file) => new Promise((ok, no) => {
    const from = spawn(film, [W, H, 64, list].map(String), { stdio: ["ignore", "pipe", "ignore"] }), to = spawn("ffmpeg", [...quietly, ...raw, ...args, `${file}.part`].map(String), { stdio: ["pipe", "inherit", "inherit"] });
    from.stdout.pipe(to.stdin); let left = 2; const done = (c) => (c !== 0 ? no(new Error(`${file} was not finished`)) : --left || (renameSync(`${file}.part`, file), rmSync(list), ok()));
    // A child that was killed has no exit code: null, which is not 0.
    from.on("exit", done); to.on("exit", done);
  });
  const parts = at ? times.map((t) => [png(t), [t]]) : Array.from({ length: Math.ceil(times.length / FPS) }, (_, i) => [join(FRAMES, `${String(i).padStart(4, "0")}.mp4`), times.slice(i * FPS, (i + 1) * FPS)]);
  const todo = at ? parts : parts.filter(([file]) => !existsSync(file)); let next = 0;
  await Promise.all(Array.from({ length: HANDS }, async () => {
    while (next < todo.length) {
      const [file, some] = todo[next++], list = `${file}.txt`; writeFileSync(list, some.map((t) => `-\t{"t":${t}}\n`).join(""));
      await pour(list, at ? ["-i", "-", "-c:v", "png", "-f", "image2pipe"] : ["-framerate", FPS, "-i", "-", ...look, "-f", "mp4"], file);
    }
  }));
  if (at) for (const t of times) copyFileSync(png(t), join(OUT, `${t}.png`));
  else {
    const order = join(FRAMES, "in-order.txt"); writeFileSync(order, parts.map(([file]) => `file '${file}'\n`).join(""));
    await run("ffmpeg", [...quietly, "-f", "concat", "-safe", 0, "-i", order, "-f", "s16le", "-ar", 48000, "-ac", 2, "-i", sound, "-map", "0:v", "-map", "1:a", "-c:v", "copy",
      "-af", VOLUME, "-ar", 48000, "-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart", join(HERE, "out", W === 1920 ? `${NAME}.mp4` : `${NAME}-${W}.mp4`)]);
  }
  console.log(`${times.length} frames in ${Math.round((Date.now() - began) / 1000)} s`);
}
