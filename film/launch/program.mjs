// A launch film's program: its letters and numbers, then the kit (kit.tock), then the film (numbers.tock or evolve.tock). No number is typed here or there:
// colors are the site's, speeds and tokens come from race.json (race-talk.json for talk), the 23-language race as it stood when each film was made, the round from ../round.json, the loop from loop.json.
import { readFileSync } from "node:fs";
const read = (f) => readFileSync(new URL(f, import.meta.url), "utf8"), json = (f) => JSON.parse(read(f)), HAND = "../../bench/compiler/hand";
export const FILMS = ["numbers", "evolve", "talk"], VOICED = ["talk"], STEP = 256, ROOM = true, last = (film) => Number(read(`${film}.tock`).match(/^let LAST = (\d+)$/m)[1]), VOLUME = "volume=6.5dB,alimiter=limit=0.82:attack=3:release=80:level=false";
const NAMES = { csharp: "C#", cpp: "C++", typescript: "Node", bun: "Bun", php: "PHP", ocaml: "OCaml", tock: "tock" }, name = (l) => NAMES[l] ?? l[0].toUpperCase() + l.slice(1);
const bits = (n) => n.toString(2).replaceAll("0", "").length, str = JSON.stringify, lines = (s) => s.trimEnd().split("\n");

/** Every claim the film makes in numbers. It throws when the results no longer hold one of them. */
export function claims(wide = json("race.json"), loop = json("loop.json"), film = "numbers") {
  const row = (m, l) => wide.ranks[m].order.find((o) => o.lang === l), all = Object.keys(wide.languages);
  const x = (l) => row("time", l).value / row("time", "tock").value;
  const say = (l) => (x(l) < (film === "talk" ? 2 : 1.5) ? [`${Math.round((x(l) - 1) * 100)}%`, "faster", `than ${name(l)}.`] : [`${x(l) < 10 ? x(l).toFixed(1) : Math.round(x(l))}×`, "as fast", `as ${name(l)}.`]);
  const must = (ok, what) => { if (!ok) throw new Error(`the film says something the results do not: ${what}`); };
  if (film === "talk") {
    must(all.length === 23 && all.filter((l) => row("time", l).rank === 1).sort().join() === "c,tock", "nothing is faster, and C tied");
    must(["start", "memory"].every((m) => row(m, "tock").rank === 1 && all.filter((l) => row(m, l).rank === 1).length === 1), "first to start, and the least memory");
  } else {
    must(all.length === 23 && row("time", "tock").rank === 3, "3rd of 23");
    must(["c", "zig"].every((l) => row("time", l).rank < 3 && row("tokens", l).rank > 21), "only C and Zig are faster, and they are the longest");
  }
  must(["python", "ruby"].every((l) => row("tokens", l).rank < 3 && row("time", l).rank > 21), "only Python and Ruby are shorter, and they are the slowest");
  must(all.filter((l) => row("time", l).rank < 4 && row("tokens", l).rank < 4).join() === "tock", "top 3 in both");
  must(["rust", "blood"].every((l) => say(l)[1] === "faster"), "faster than Rust and Blood");
  must(Array.from({ length: 32 }, (_, v) => Number((v & 3) !== 0) === ((v | (v >> 1)) & 1)).every(Boolean) && loop.example.after.includes("(x | (x >> 1)) & 1") && loop.example.before.includes("((x & 3) != 0) as u8"), "same answers");
  must(loop.example.after.length < loop.example.before.length, "shorter program");
  return { all, row, x, say, fewer: `${Math.round((1 - row("tokens", "tock").value / row("tokens", "rust").value) * 100)}%`, tried: loop.tried, kept: loop.kept };
}

/** The kept record of how the language changed, for the evolution film. */
export function record() {
  const bench = "../../bench", ledger = json(`${bench}/teach/ledger.json`), right = (file, name) => json(`${bench}/${file}/results.json`).filter((r) => r.arm === "veiled" && (r.name ?? r.run).startsWith(name)).reduce(([a, b], r) => [a + r.solved, b + r.of], [0, 0]);
  const answer = (file, n) => [...JSON.parse(read(`${bench}/${file}`).match(/\[[^]*\]/)[0])[n]].map((c) => c.codePointAt(0) - 0x2800);
  // The same program in each version, as a model that had just learned it wrote it. Version 0's first line has a word that is no longer in the language.
  const wrote = (v, n, wide) => lines(read(`${bench}/teach/runs/${v}/learn-1.raw.md`).match(/POTHOLES\n```\n([^]*?)```/)[1]).slice(n, n ? -1 : undefined).map((l) => l.replace(/^ {4}/, "")).map((l) => (l.length > wide ? `${l.slice(0, wide - 3)}...` : l).replaceAll('\\', "/"));
  return {
    DAYS: ["Two small networks", "December 24, 2026", "The same day", "December 25", "The same day"], SOLVED: [...right("wordless", ""), ...right("nested", "given")],
    SHORTONE: answer("wordless/runs/ada/veiled-1.raw.md", 4), SHORTSAYS: ["keep the positives", "square them", "add them up"],
    LONGONE: answer("nested/runs/given-cor/veiled-1.raw.md", 8), LONGSAYS: ["if", "it is over 5", "double", "double", "or else", "flip its sign", "done"],
    VERSIONS: [wrote("v0", 1, 64), ...["g1b", "g2a", "g3a"].map((v) => wrote(v, 0, 49))], SIZES: [ledger.version0, ...ledger.entries.filter((e) => e.score)].map((e) => Math.round(e.score.tokensPerSolved)), QUICKER: Math.round(read(`${bench}/compiler/README.md`).match(/\| tock, interpreted \| [\d.]+ \| [\d.]+ \| ([\d.]+) \|/)[1]),
  };
}
/** How many times as fast C is on the programs written after the compiler was tuned: the geometric mean. */
const twice = ({ fresh }) => { const all = Object.values(fresh); return Math.exp(all.reduce((sum, t) => sum + Math.log(t.tock / t.c), 0) / all.length); };
/** What the long film says and when: each word's time, the words under the picture, and how loud the voice is, 50 times a second. */
/** Every number the voice says, beside the result it comes from. Stops if one is not said, or no longer true. */
export function told(all, { weights, loop, exploit, hacks, gone, python, rust, wide }) {
  const numbers = {
    "eighty one million numbers": Math.floor(weights / 1e6) === 81, "Fourteen programs": wide.tasks.length === 14, "twenty four times": Math.round(python) === 24,
    "two hundred and twenty eight million": Math.floor(loop.tried / 1e6) === 228, "nine hundred and sixty one": loop.kept === 961, "three hundred and twenty million": exploit.usdM === 320,
    "eleven real hacks": hacks === 11, "Almost one and a half billion dollars": gone >= 1450 && gone < 1500, "fifty four percent faster": Math.round((rust - 1) * 100) === 54, "ten new ones": Object.keys(wide.fresh).length === 10, "C ran twice as fast": Math.abs(twice(wide) - 2) < 0.1,
  };
  for (const [words, holds] of Object.entries(numbers)) if (!all.includes(words) || !holds) throw new Error(`the voice says something the results do not: ${words}`);
}
function spoken(letters, loop, x, wide) {
  const { lines: said, loud, weights } = json("voice.json"), content = json("../../site/src/generated/content.json"), exploit = content.exploits.find((e) => e.id === "wormhole");
  const long = (text) => [...text].reduce((sum, c, i) => sum + (c === " " ? letters[1].space : letters[1].wide[c.charCodeAt(0) - 33]) - 22, 22);
  const phrases = said.filter((l) => !l.song).flatMap(({ words, end }) => {
    const parts = [[]]; for (const w of words) { parts.at(-1).push(w); const size = parts.at(-1).reduce((n, v) => n + v[0].length + 1, 0); if (/[.:]$/.test(w[0]) || (/,$/.test(w[0]) && size > 16) || size > 46) parts.push([]); }
    return parts.filter((p) => p.length).map((p, i, all) => { const text = p.map((w) => w[0]).join(" "); let at = 0; return [p[0][1], all[i + 1]?.[0][1] ?? end + 350, long(text), p.map((w) => { const here = at; at += long(`${w[0]} `); return [w[0], w[1], here]; })]; });
  });
  const code = exploit.program.split("\n"), start = code.findIndex((l) => l.startsWith("program")), hacked = code.slice(start, code.indexOf("", start)), at = hacked.findIndex((l) => l.includes("UncheckedAccount"));
  const gone = content.exploits.reduce((sum, e) => sum + (e.usdM ?? 0), 0);
  // The song: when each note starts, in which line of it, how much of the line has been sung by then, and how high it is.
  const song = said.find((l) => l.song), lines4 = song.lyrics, tune = song.song.map(([when, note], i) => { let line = 0, at = i; while (at >= lines4[line].length) at -= lines4[line++].length; return [when, line, lines4[line].slice(0, at + 1).join("").trimEnd().length, note]; });
  told(said.flatMap((l) => l.words.map((w) => w[0])).join(" "), { weights, loop, exploit, hacks: content.exploits.length, gone, python: x("python"), rust: x("rust"), wide });
  return { ...Object.fromEntries(said.map((l) => [`S_${l.id.toUpperCase()}`, [l.at, ...l.words.map((w) => w[1]), l.end]])), LOUD: loud, CAPTIONS: phrases, WEIGHTS: weights, HACKED: hacked, HACKEDAT: at, GONE: content.exploitTotal.usd.replace(" billion", "B"), LATE: Math.round(1000 * x("python")), TUNE: tune };
}
/** Two more races of the long film: microseconds to start and thousands of bytes of memory, tock and four that people know. */
function raced(row, race) {
  const five = (m, unit) => ["tock", "zig", "c", "go", "rust"].map((l) => [name(l), Math.round(row(m, l).value * unit)]);
  return { STARTS: five("start", 1000), MEMORIES: five("memory", 1), TWICE: Math.round(twice(race)) };
}
export function program(film = "numbers") {
  const letters = json("letters.json"), round = json("../round.json"), loop = json("loop.json"), kit = read("kit.tock"), source = read(`${film}.tock`), race = json(film === "talk" ? "race-talk.json" : "race.json"), { all, row, x, say, fewer } = claims(race, loop, film);
  const part = (l) => Math.round(4096 / x(l)), time = (l) => row("time", l).value, tokens = (l) => row("tokens", l).value;
  const quick = ["cpp", "kotlin", "java", "go", "swift", "ruby", "python"].map((l) => [...say(l), name(l), part(l)]);
  const share = (m, l, lo, hi) => Math.log(m(l) / m(lo)) / Math.log(m(hi) / m(lo));
  const places = all.map((l) => [name(l), Math.round(1740 - 760 * share(time, l, "c", "python")), Math.round(170 + 700 * share(tokens, l, "python", "c")), l === "tock" ? 3 : ["c", "zig"].includes(l) ? 1 : ["python", "ruby"].includes(l) ? 2 : 0]);
  // where a name stands beside its dot: 1 left, 2 right, 3 above, 4 below, 0 not named
  const tags = all.map((l) => ({ rust: 1, blood: 2, cpp: 2, go: 4, julia: 3, haskell: 4, elixir: 4, bun: 3, python: 2, ruby: 2, zig: 1, c: 1 })[l] ?? 0);
  // The thing the first network says: its listener has 4, then 2, then 1, then 0 of its eight lights wrong.
  const shown = round.test.findIndex((v, i) => round.learn.map((l) => bits(l[i][1] ^ v)).join("") === "4210" && bits(v) > 2 && bits(v) < 6);
  if (shown < 0) throw new Error("no thing is missed by 4, 2, 1 and 0");
  // Colors are the site's tokens for its dark page, as light.
  const css = read("../../site/src/lib/tokens.ts"), dark = css.slice(css.search(/"?dark"?: \{/)), light = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  const color = (n) => { const hex = dark.match(new RegExp(`"${n}": "#([0-9a-f]{6})"`))?.[1]; if (!hex) throw new Error(`no color ${n}`); return [0, 2, 4].map((i) => Math.round(4096 * light(parseInt(hex.slice(i, i + 2), 16) / 255))); };
  const screen = (v) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);
  // The hacks the compiler refuses, biggest first. tests/exploits.rs fails if it ever accepts one.
  const hacks = json("../../site/src/generated/content.json").exploits.map((e) => [e.name.replace(/ (Finance|PAXG.*|v1)$/, "").replace("Metaplex ", ""), e.amount]);
  const story = record();
  // A number as two characters, none of them a quote or a backslash.
  const one = (n) => String.fromCharCode(n < 51 ? n + 40 : n + 41), two = (v) => { const n = v + 2048; if (n < 0 || n > 7224) throw new Error(`${v} does not fit two characters`); return one(Math.floor(n / 85)) + one(n % 85); }, inks = letters.flatMap((f) => f.lines);
  const made = {
    INK: inks.flat().map(two).join(""), INKAT: inks.reduce((at, l) => [...at, at.at(-1) + l.length * 2], [0]), WIDE: letters.map((f) => f.wide), SPACE: letters.map((f) => f.space), KERN: letters.slice(0, 2).flatMap((f) => f.kern).map(two).join(""),
    COL: ["text-primary", "text-secondary", "text-tertiary", "border-strong", "mark-piece", "mark-socket", "surface-page"].map(color), CURVE: Array.from({ length: 4097 }, (_, v) => Math.round(screen(v / 4096) * 255 * 256)),
    PARTS: [part("rust"), part("blood")], SAYS: [say("rust")[0], say("blood")[0]], QUICK: quick, SPEED: race.ranks.time.order.map((o) => [name(o.lang), Math.round((4096 * time("c")) / o.value)]), PLACES: places, TAGS: tags, LESS: fewer,
    HACKS: hacks, RUSTY: lines(read(`${HAND}/programs/loan.rs`)), TOCKY: lines(read(`${HAND}/programs/loan.tock`)), BEFORE: lines(loop.example.before), AFTER: lines(loop.example.after), TRIED: loop.tried, KEPT: loop.kept,
    SELF: lines(kit.slice(kit.indexOf("# Clay. A stone"))), TIMES: Math.round(x("python")), TEST: round.test, HEARD: round.learn, TOLD: round.taught, SHOWN: shown, ...story, ...(film === "talk" ? { ...spoken(letters, loop, x, race), ...raced(row, race) } : { LOUD: "", DUCK: 0, SAY: 0 }),
  };
  return { text: `${Object.entries(made).map(([k, v]) => `let ${k} = ${str(v)}`).join("\n")}\n${kit}\n${source}`.replaceAll("×", "~"), quick, shown: round.test[shown] };
}
