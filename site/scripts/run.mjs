// The programs a reader can run on the home page (web/home.tock, Block::Run) and the interpreter that runs them there.
// Writes src/generated/run.json, each program with its input and its answer, and src/generated/interpreter.js, the
// interpreter the model that redesigned the language wrote, with one line added so a worker can import it.
// Also src/generated/race.json, the benchmark the page draws under it (Block::Race), and the same table in ../README.md.
// And src/generated/outside.json, what other people's tools and benchmarks say of tock (Block::Outside).
// scripts/icons.test.mjs fails when any of them is stale.

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { INTERPRETER } from "../../bench/compiler/tock.mjs";
import { onFresh } from "../../bench/compiler/hand/wide/standing.mjs";
import { record } from "../../film/launch/program.mjs";
import { answer, PROGRAM } from "./mark.mjs";
import { site } from "./tokens.mjs";

const PROGRAMS = [
  { id: "logo", title: "The logo", file: PROGRAM, input: {} },
  { id: "coins", title: "Coins", file: "run/coins.tock", input: "run/coins.json" },
  { id: "chat", title: "Chat", file: "run/chat.tock", input: "run/chat.json" },
];

/** The race on the home page (Block::Race) and in the README: every language of bench/compiler/hand/wide, on all it measured. */
function race() {
  const r = JSON.parse(read("../bench/compiler/hand/wide/wide.json")), fresh = JSON.parse(read("../bench/compiler/hand/fresh/results.json"));
  return {
    date: r.date,
    machine: r.machine.cpu.replace(/\(R\)|\(TM\)/g, "").replace(/\s+/g, " "),
    // Programs the compiler was not worked on with, and how many times as long tock takes on them as C.
    fresh: { programs: Object.keys(fresh.tasks).length, times: Number(onFresh(fresh).toFixed(1)) },
    languages: Object.fromEntries(Object.entries(r.languages).map(([id, l]) => [id, l.name])),
    measures: Object.fromEntries(Object.entries(r.ranks).map(([id, m]) => [id, Object.fromEntries(m.order.map((o) => [o.lang, o.value]))])),
    tasks: Object.fromEntries(Object.entries(r.tasks).map(([id, t]) => [id, Object.fromEntries(Object.entries(t).map(([l, x]) => [l, x.us]))])),
  };
}

/** What tools and suites other people wrote say of tock (Block::Outside), lost races included. ../docs/outside.md tells the same. */
function outside() {
  const proofs = JSON.parse(read("../replays/outside.json")), signatures = JSON.parse(read("../replays/signatures.json"));
  const plb2 = JSON.parse(read("../bench/outside/plb2/results.json")), lang = JSON.parse(read("../bench/outside/lang-bench/results.json"));
  const tasks = Object.values(plb2.tasks), ran = Object.keys(plb2.languages).filter((l) => tasks.every((t) => t[l]));
  const seconds = ran.map((l) => [l, plb2.languages[l].name, Number((tasks.reduce((n, t) => n + t[l].median_ms, 0) / 1000).toFixed(2))]).sort((a, b) => a[2] - b[2]);
  const cells = Object.values(lang.tasks).flatMap((sizes) => Object.values(sizes)), slowest = (c) => c.tock.stopped || Object.values(c).every((o) => o.stopped || o.median_ms <= c.tock.median_ms);
  return {
    proofs: { theorems: proofs.checked.reduce((n, f) => n + f.theorems, 0), files: proofs.checked.filter((f) => f.theorems).length, kernels: proofs.kernels.length },
    signatures: { cases: signatures.cases, refused: signatures.refused },
    plb2: { date: plb2.date, tasks: tasks.length, seconds: seconds.map(([id, name, s]) => ({ id, name, seconds: s })) },
    lang: { date: lang.date, tasks: Object.keys(lang.tasks).length, cells: cells.length, languages: Object.keys(cells[0]).length, last: cells.filter(slowest).length },
  };
}

/** How the language came to be (Block::Evolve), from the kept runs of bench/ and the film's one recorded round. film/launch tells the same record. */
function evolution() {
  const it = record(), round = JSON.parse(read("../film/round.json")), speed = read("../bench/compiler/README.md");
  const bits = (x) => x.toString(2).replaceAll("0", "").length, thing = round.test.findIndex((x, i) => round.learn.map((l) => bits(l[i][1] ^ x)).join("") === "4210" && bits(x) > 2 && bits(x) < 6);
  const took = (how) => Number(speed.match(new RegExp(`\\| \\**tock, ${how}\\** \\| ([\\d.]+) \\|`))[1]);
  return {
    practice: { thing: round.test[thing], heard: round.learn.map((l) => l[thing][1]) },
    short: { signs: it.SHORTONE, says: it.SHORTSAYS, solved: it.SOLVED.slice(0, 2) }, long: { signs: it.LONGONE, says: it.LONGSAYS, solved: it.SOLVED.slice(2) },
    versions: it.VERSIONS.map((lines, i) => ({ lines, tokens: it.SIZES[i] })), speed: { times: it.QUICKER, compiled: took("compiled"), interpreted: took("interpreted") },
  };
}

const MEASURES = { time: "Speed", start: "Start-up", memory: "Memory", build: "Build time", program: "Program size", shipped: "Size with its runtime", tokens: "Tokens to write it", lines: "Lines to write it" };

/** The README with its two tables of the race, between the two marks: the fastest ten, then tock's place in every measure. */
function readme({ languages, measures }) {
  const by = (m) => Object.keys(measures[m]).sort((a, b) => measures[m][a] - measures[m][b]);
  const rows = by("time").slice(0, 10).map((id) => (id === "tock" ? `| **tock** | **${measures.time[id].toFixed(3)}** |` : `| ${languages[id]} | ${measures.time[id].toFixed(3)} |`));
  const places = Object.entries(MEASURES).map(([m, name]) => `| ${name} | ${by(m).indexOf("tock") + 1} of ${by(m).length} | ${languages[by(m)[0]]} |`);
  const table = ["| The fastest ten | Microseconds per input, geometric mean |", "|---|---|", ...rows, "", "| Measure | tock's place | First |", "|---|---|---|", ...places].join("\n");
  const text = read("../README.md"), next = text.replace(/(<!-- race:.*-->\n)[\s\S]*?(<!-- \/race -->)/, (_, open, close) => `${open}\n${table}\n\n${close}`);
  if (!next.includes(table)) throw new Error("README.md lost the marks around its table of the race");
  return next;
}

const read = (file) => readFileSync(file.startsWith("/") ? file : join(site, file), "utf8");

export function files() {
  const programs = PROGRAMS.map(({ id, title, file, input }) => {
    const source = read(file), given = typeof input === "string" ? JSON.parse(read(input)) : input;
    return { id, title, source, input: given, answer: answer(source, given) };
  });
  const raced = race();
  return {
    "../README.md": readme(raced),
    "src/generated/run.json": `${JSON.stringify(programs, null, 2)}\n`,
    "src/generated/race.json": `${JSON.stringify(raced, null, 2)}\n`,
    "src/generated/outside.json": `${JSON.stringify(outside(), null, 2)}\n`,
    "src/generated/evolution.json": `${JSON.stringify(evolution(), null, 2)}\n`,
    "src/generated/interpreter.js": `// @generated by scripts/run.mjs from bench/solve/runs/g1b/proposal.raw.md. Never edit it.\n${INTERPRETER}export { run };\n`,
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  for (const [file, text] of Object.entries(files())) writeFileSync(join(site, file), text);
  console.log("run: src/generated/run.json, race.json, outside.json, evolution.json, interpreter.js and the table in README.md");
}
