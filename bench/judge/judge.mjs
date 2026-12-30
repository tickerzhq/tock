#!/usr/bin/env node
// Scores two forecasters with judge.tock, compiled. Needs rustc.
//   node bench/judge/judge.mjs <rows.json>   {"series": [[row, ...], ...]}, a row as judge.tock says
// Prints the two errors and the share of answers inside the first one's range, all in millionths, and the program's sha256.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { quick } from "../compiler/tock.mjs";

export const PROGRAM = readFileSync(new URL("./judge.tock", import.meta.url), "utf8");

export function judge(series) {
  const dir = mkdtempSync(join(tmpdir(), "judge-"));
  try {
    quick(PROGRAM, join(dir, "prog"));
    const ask = (inputs) => {
      writeFileSync(join(dir, "in.json"), JSON.stringify(inputs));
      execFileSync("./prog", ["in.json", "0"], { cwd: dir });
      const out = JSON.parse(readFileSync(join(dir, "out.json"), "utf8"));
      if (out.unsupported) throw new Error(`not compiled: ${out.unsupported}`);
      if (out.rows.some((r) => !("ok" in r))) throw new Error("the program stopped on a series");
      return out.rows.map((r) => r.ok);
    };
    const each = ask(series.map((rows) => ({ rows })));
    const [first, second, inside] = ask([{ series: each }])[0];
    return { first, second, inside, series: each.length, rows: series.reduce((n, s) => n + s.length, 0), program: createHash("sha256").update(PROGRAM).digest("hex") };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) console.log(JSON.stringify(judge(JSON.parse(readFileSync(process.argv[2], "utf8")).series)));
