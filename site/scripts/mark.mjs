// Runs brand/mark.tock, the program that is tock's mark, and keeps what it draws in src/generated/mark.json.
// The header, the icons and the share cards all read that file, so the mark changes only when the program does.
// It runs on the interpreter the model that redesigned the language wrote (bench/solve/runs/g1b), so a build needs no
// Rust. scripts/icons.test.mjs also compiles it (bench/compiler) and holds the two answers against each other.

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
export const text = () => `${JSON.stringify(draw(), null, 2)}\n`;

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  writeFileSync(FILE, text());
  console.log("mark: src/generated/mark.json, drawn by brand/mark.tock");
}
