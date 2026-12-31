#!/usr/bin/env node
// The learners Bedrock does not serve: fresh minds of Anthropic's family, through `claude -p` with no tools, as in bench/woven.
//   node bench/world/learn.mjs <run>     asks every prompt of runs/<run>/prompts.json that is for them and has no saved reply
// Everything the command prints is saved, scrubbed of model and session names, before it is read. A call that fails is kept
// with its error and asked again, at most six times. Nothing is graded here: world.py grade does that.
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ask, scrub } from "../wordless/run.mjs";

const HERE = dirname(fileURLToPath(import.meta.url)), FAMILY = "anthropic", LIMIT = 60 * 60 * 1000, FAILURES = 6;
const run = process.argv[2];
if (!run) throw new Error("usage: node bench/world/learn.mjs <run>");
const dir = join(HERE, "runs", run), prompts = JSON.parse(readFileSync(join(dir, "prompts.json"), "utf8"));
mkdirSync(join(dir, FAMILY), { recursive: true });
const jobs = Object.entries(prompts).filter(([name]) => name.startsWith(`${FAMILY}/`)).flatMap(([name, items]) => items.map((item, i) => ({ name, i, prompt: item.prompt })));
await Promise.all(jobs.map(async ({ name, i, prompt }) => {
  const base = join(dir, `${name}.part${i + 1}`);
  if (existsSync(`${base}.raw.md`)) return;
  writeFileSync(`${base}.prompt.md`, prompt);
  for (;;) {
    const failed = readdirSync(dirname(base)).filter((f) => /^[\w-]+\.part\d+\.failed-\d+\.md$/.test(f) && f.startsWith(`${base.split("/").pop()}.failed-`)).length;
    if (failed >= FAILURES) return console.log(`${name} part ${i + 1}: failed ${FAILURES} times, not asked again`);
    try {
      const reply = await ask(prompt, LIMIT, (raw) => writeFileSync(`${base}.raw.md`, scrub(raw)));
      return console.log(`${name} part ${i + 1}: ${reply === null ? "stopped after sixty minutes" : "saved"}`);
    } catch (e) {
      writeFileSync(`${base}.failed-${failed + 1}.md`, scrub(String(e.message).slice(0, 600)));
      if (existsSync(`${base}.raw.md`)) writeFileSync(`${base}.failed-${failed + 1}.raw.md`, readFileSync(`${base}.raw.md`, "utf8"));
      rmSync(`${base}.raw.md`, { force: true });
    }
  }
}));
