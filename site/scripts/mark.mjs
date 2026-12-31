// Runs brand/mark.tock, the program that is tock's mark, and keeps what it draws in src/generated/mark.json.
// The header, the icons and the share cards all read that file, so the mark changes only when the program does.
// It runs on the interpreter the model that redesigned the language wrote (bench/solve/runs/g1b), so a build needs no
// Rust. scripts/icons.test.mjs also compiles it (bench/compiler) and holds the two answers against each other.

import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
import { INTERPRETER } from "../../bench/compiler/tock.mjs";
import { site } from "./tokens.mjs";

export const PROGRAM = join(site, "../brand/mark.tock");
export const FILE = join(site, "src/generated/mark.json");

/** What a program answers to an input, on the interpreter. */
export function answer(program, input) {
  const context = vm.createContext({ p: program, i: JSON.stringify(input) });
  vm.runInContext(INTERPRETER, context);
  return JSON.parse(vm.runInContext("JSON.stringify(run(p, JSON.parse(i)))", context));
}
/** The side of the mark's square, and a piece and its socket for the mark and for every kind of value. */
export const draw = () => answer(readFileSync(PROGRAM, "utf8"), {});

/** The edits someone makes to the program's own numbers, in the README's header and the launch film. It ends where it began. */
const EDITS = [["PEG", 20], ["PEG", 44], ["PEG", 34], ["DEEP", 34], ["DEEP", 2], ["DEEP", 13], ["SOCKET", 66], ["SOCKET", 48], ["SOCKET", 55]];
const NAMES = ["DISK", "SOCKET", "PEG", "DEEP"];
const REST = 9;
/**
 * The mark at every number those edits pass, each one a run of the program with that number in it. `when` is its place
 * between 0 and 1: even steps inside an edit, and a rest where a number lands.
 */
export function redraws() {
  const program = readFileSync(PROGRAM, "utf8"), line = (name) => new RegExp(`^let ${name} = (\\d+)$`, "m");
  const numbers = Object.fromEntries(NAMES.map((name) => [name, Number(program.match(line(name))[1])]));
  const drawn = {}, steps = [];
  const take = (name, land) => {
    const key = NAMES.map((n) => numbers[n]).join(" ");
    drawn[key] ??= answer(NAMES.reduce((text, n) => text.replace(line(n), `let ${n} = ${numbers[n]}`), program), {}).cuts.mark;
    steps.push({ line: name, land, key, numbers: { ...numbers } });
  };
  take(null, false);
  for (const [name, to] of EDITS) while (numbers[name] !== to) {
    numbers[name] += Math.sign(to - numbers[name]);
    take(name, numbers[name] === to);
  }
  assert.equal(steps.at(-1).key, steps[0].key, "the edits end on the real mark");
  const waits = steps.map((_, i) => (i === 0 ? 0 : steps[i - 1].land ? REST : 1)), all = waits.reduce((a, b) => a + b, 0);
  let sum = 0;
  return { drawn, steps: steps.map((s, i) => ({ ...s, when: (sum += waits[i]) / all })) };
}
export const text = () => `${JSON.stringify(draw(), null, 2)}\n`;

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  writeFileSync(FILE, text());
  console.log("mark: src/generated/mark.json, drawn by brand/mark.tock");
}
