// Writes src/data/loop.json, the copy of the loop's state that the home page shows when the feed does not answer:
//   npm run loop
import { writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
registerHooks({ load: (url, context, next) => next(url, url.endsWith(".json") ? { ...context, importAttributes: { type: "json" } } : context), resolve: (s, c, next) => next(s.startsWith("@/") ? new URL("../src/" + s.slice(2), import.meta.url).href : s, c) });
const { readLoop } = await import("../src/lib/loop.ts");
const seen = readLoop(await (await fetch("https://tickerz-labs-research.tickerz.workers.dev/runs", { headers: { "user-agent": "tickerz-agent/tock" }, signal: AbortSignal.timeout(10_000) })).json());
if (!seen) throw new Error("the feed is not what src/lib/loop.ts expects");
writeFileSync(new URL("../src/data/loop.json", import.meta.url), JSON.stringify(seen, null, 1) + "\n");
console.log(`${seen.rounds} rounds, ${seen.kept} kept, ${seen.at}`);
