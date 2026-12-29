// The launch film's program with its letters and its numbers in front of it. No number is typed here or in film.tock:
// speeds and tokens come from bench/compiler/hand/wide/wide.json, the round from ../round.json, the loop from loop.json.
import { readFileSync } from "node:fs";
const read = (f) => readFileSync(new URL(f, import.meta.url), "utf8"), json = (f) => JSON.parse(read(f)), HAND = "../../bench/compiler/hand";
export const LAST = 50000, VOLUME = "volume=5dB,alimiter=limit=0.84:attack=2:release=60:level=false";
const NAMES = { csharp: "C#", cpp: "C++", typescript: "Node", bun: "Bun", php: "PHP", ocaml: "OCaml", tock: "tock" }, name = (l) => NAMES[l] ?? l[0].toUpperCase() + l.slice(1);
const bits = (n) => n.toString(2).replaceAll("0", "").length, str = JSON.stringify, lines = (s) => s.trimEnd().split("\n");

/** Every claim the film makes in numbers. It throws when the results no longer hold one of them. */
export function claims(wide = json(`${HAND}/wide/wide.json`), loop = json("loop.json")) {
  const row = (m, l) => wide.ranks[m].order.find((o) => o.lang === l), all = Object.keys(wide.languages);
  const x = (l) => row("time", l).value / row("time", "tock").value;
  const say = (l) => (x(l) < 1.5 ? [`${Math.round((x(l) - 1) * 100)}%`, "FASTER", `THAN ${name(l).toUpperCase()}`] : [`${x(l) < 10 ? x(l).toFixed(1) : Math.round(x(l))}×`, "AS FAST", `AS ${name(l).toUpperCase()}`]);
  const must = (ok, what) => { if (!ok) throw new Error(`the film says something the results do not: ${what}`); };
  must(all.length === 23 && row("time", "tock").rank === 3, "3rd of 23");
  must(["c", "zig"].every((l) => row("time", l).rank < 3 && row("tokens", l).rank > 21), "only C and Zig are faster, and they are the longest");
  must(["python", "ruby"].every((l) => row("tokens", l).rank < 3 && row("time", l).rank > 21), "only Python and Ruby are shorter, and they are the slowest");
  must(all.filter((l) => row("time", l).rank < 4 && row("tokens", l).rank < 4).join() === "tock", "top 3 in both");
  must(["rust", "blood"].every((l) => say(l)[1] === "FASTER"), "faster than Rust and Blood");
  must(Array.from({ length: 32 }, (_, v) => Number((v & 3) !== 0) === ((v | (v >> 1)) & 1)).every(Boolean) && loop.example.after.includes("(x | (x >> 1)) & 1") && loop.example.before.includes("((x & 3) != 0) as u8"), "same answers");
  must(loop.example.after.length < loop.example.before.length, "shorter program");
  return { all, row, x, say, fewer: `${Math.round((1 - row("tokens", "tock").value / row("tokens", "rust").value) * 100)}%`, tried: loop.tried, kept: loop.kept };
}

export function program() {
  const font = json("../font.json"), big = json("letters.json"), round = json("../round.json"), loop = json("loop.json"), source = read("film.tock"), { all, row, x, say, fewer } = claims();
  const chars = Array.from({ length: 94 }, (_, k) => String.fromCharCode(k + 33)), part = (l) => Math.round(4096 / x(l)), time = (l) => row("time", l).value, tokens = (l) => row("tokens", l).value;
  const quick = ["cpp", "kotlin", "java", "go", "swift", "ruby", "python"].map((l) => [...say(l), name(l), part(l)]);
  const share = (m, l, lo, hi) => Math.log(m(l) / m(lo)) / Math.log(m(hi) / m(lo));
  const places = all.map((l) => [name(l), Math.round(1740 - 760 * share(time, l, "c", "python")), Math.round(170 + 700 * share(tokens, l, "python", "c")), l === "tock" ? 3 : ["c", "zig"].includes(l) ? 1 : ["python", "ruby"].includes(l) ? 2 : 0]);
  // where a name stands beside its dot: 1 left, 2 right, 3 above, 4 below, 0 not named
  const tags = all.map((l) => ({ rust: 1, blood: 2, cpp: 2, go: 4, julia: 3, haskell: 4, elixir: 4, bun: 3, python: 2, ruby: 2, zig: 1, c: 1 })[l] ?? 0);
  // The thing the first network says: its listener has 4, then 2, then 1, then 0 of its eight lights wrong.
  const shown = round.test.findIndex((v, i) => round.learn.map((l) => bits(l[i][1] ^ v)).join("") === "4210" && bits(v) > 2 && bits(v) < 6);
  if (shown < 0) throw new Error("no thing is missed by 4, 2, 1 and 0");
  // Letters are kept by their code, and the cross stands in the place of "~".
  const at = Array(128).fill(0); [...big.chars].forEach((c, i) => { at[c === "×" ? 126 : c.charCodeAt(0)] = i; });
  for (const c of "tock.tickerz.com") if (!font.S.glyphs[c]) throw new Error(`no letter ${c}`);
  if (chars.some((c) => !big.mono.glyphs[c])) throw new Error("the code letters are not whole");
  const made = {
    // "}" is as far from ink as a point can be: a letter the table does not hold leaves nothing on the page
    FONT: [font.S, big.mono].map((f) => chars.map((c) => f.glyphs[c] ?? "}".repeat(48 * 64)).join("")).join(""), WIDE: [font.S, big.mono].map((f) => chars.map((c) => f.wide[c] ?? 0)),
    BIG: [...big.chars].map((c) => big.glyphs[c]).join(""), BIGWIDE: [...big.chars].map((c) => big.wide[c]), BIGAT: at,
    PARTS: [part("rust"), part("blood")], SAYS: [say("rust")[0], say("blood")[0]], QUICK: quick, SPEED: json(`${HAND}/wide/wide.json`).ranks.time.order.map((o) => [name(o.lang), Math.round((4096 * time("c")) / o.value)]), PLACES: places, TAGS: tags, LESS: fewer,
    RUSTY: lines(read(`${HAND}/programs/loan.rs`)), TOCKY: lines(read(`${HAND}/programs/loan.tock`)), BEFORE: lines(loop.example.before), AFTER: lines(loop.example.after), TRIED: loop.tried, KEPT: loop.kept,
    SELF: lines(source.slice(source.indexOf("# Putting things on the page"))), TEST: round.test, HEARD: round.learn, TOLD: round.taught, SHOWN: shown,
  };
  return { text: `${Object.entries(made).map(([k, v]) => `let ${k} = ${str(v)}`).join("\n")}\n${source}`.replaceAll("×", "~"), quick, shown: round.test[shown] };
}
