// tock in your own JavaScript: a small language an AI can write and your app can run.
// A program gets one JSON value and answers with one. It has no files, network, clock or randomness, so the same input gives the
// same answer every time. site/scripts/package.mjs puts this behind the interpreter and writes js/tock.js, the file people install.
import { LANGUAGE, parse, equal, run as here } from "./language.js";

/** What a program was stopped for: "syntax", "stopped" (its own mistake, or too many steps), "time" or "memory". */
export class TockError extends Error {
  constructor(reason, message) { super(message); this.name = "TockError"; this.reason = reason; }
}

const say = (e) => (e instanceof Error ? e.message : String(e));

/** Whether a program can be read, without running it. */
export function check(program) {
  try {
    const { examples } = parse(String(program));
    return { ok: true, error: null, examples: examples.length };
  } catch (e) { return { ok: false, error: say(e), examples: 0 }; }
}

/** What a .tock file is. Two languages have the name: the small one here ("program"), and the one that compiles Solana contracts
 * ("contract") and counting rules ("rule"), which this package cannot run. The small one has no types, which tells them apart. */
export function kind(source) {
  if (/^\s*rule\s+[A-Za-z0-9.]+\s*\{/m.test(source)) return "rule";
  if (/^\s*(?:pub\s+)?program\s+\w+\s*\{/m.test(source)) return "contract";
  return /^(?:let\s|example\s|fn\s+\w+\(\s*\w+\s*(?:,|\)|$))/m.test(source) || check(source).ok ? "program" : "contract";
}

function readable(program) {
  const { ok, error } = check(program);
  if (!ok) throw new TockError("syntax", error);
}

/** Runs a program right here. Only for programs you trust: a hostile one can still take all the time and memory you have. */
export function runSync(program, input = null) {
  readable(program);
  try { return here(program, input); } catch (e) { throw new TockError("stopped", say(e)); }
}

// What runs inside the thread. The language comes as text, so a bundler cannot take it apart.
const WORK = `${LANGUAGE}
const work = (program, inputs) => inputs.map((input) => {
  try { return { answer: run(program, input) }; } catch (e) { return { error: e instanceof Error ? e.message : String(e) }; }
});`;

const node = () => {
  const p = globalThis.process;
  return p?.versions?.node && p.getBuiltinModule ? p.getBuiltinModule("node:worker_threads") : null;
};

/** A thread of its own for each call: started, asked once, ended. */
function thread(program, inputs, { ms = 1000, mb = 64 } = {}) {
  return new Promise((resolve, reject) => {
    const threads = node();
    let worker, timer, url;
    const end = (settle, value) => {
      clearTimeout(timer);
      if (url) URL.revokeObjectURL(url);
      worker?.terminate();
      settle(value);
    };
    const stop = (reason, message) => end(reject, new TockError(reason, message));
    // The program's own time starts when its thread is up.
    const hear = (message) => {
      if (message !== "ready") return end(resolve, message);
      clearTimeout(timer);
      timer = setTimeout(() => stop("time", `stopped after ${ms} ms`), ms);
      worker.postMessage([program, inputs]);
    };
    timer = setTimeout(() => stop("time", "the thread never started"), 10_000);
    if (threads) {
      worker = new threads.Worker(`const { parentPort: port } = require("node:worker_threads");\n${WORK}\nport.on("message", ([p, i]) => port.postMessage(work(p, i))); port.postMessage("ready");`,
        { eval: true, env: {}, execArgv: [], resourceLimits: { maxOldGenerationSizeMb: mb, maxYoungGenerationSizeMb: 16, stackSizeMb: 4 } });
      worker.on("message", hear);
      worker.on("error", (e) => (e?.code === "ERR_WORKER_OUT_OF_MEMORY" ? stop("memory", `used more than ${mb} MB`) : stop("stopped", say(e))));
      worker.on("exit", () => stop("stopped", "the thread ended"));
    } else if (typeof Worker === "function") {
      url = URL.createObjectURL(new Blob([`${WORK}\nself.onmessage = ({ data: [p, i] }) => self.postMessage(work(p, i)); self.postMessage("ready");`], { type: "text/javascript" }));
      worker = new Worker(url);
      worker.onmessage = ({ data }) => hear(data);
      worker.onerror = (e) => { e.preventDefault?.(); stop("stopped", e.message || "the thread could not start"); };
    } else stop("stopped", "there are no threads here. runSync works, for programs you trust");
  });
}

/** Runs a program in a thread of its own, with a limit on its time and, on Node, its memory. For programs somebody else wrote. */
export async function run(program, input = null, limits) {
  readable(program);
  const [{ answer, error }] = await thread(program, [input], limits);
  if (error !== undefined) throw new TockError("stopped", error);
  return answer;
}

/** Runs the examples a program carries (`example INPUT -> OUTPUT`) and says which came out right. A program without one is not ok. */
export async function test(program, limits) {
  readable(program);
  const { examples } = parse(program);
  const got = examples.length ? await thread(program, examples.map((x) => x.given), limits) : [];
  const results = examples.map((x, i) => ({ given: x.given, expected: x.answer, ok: "answer" in got[i] && equal(got[i].answer, x.answer), ...got[i] }));
  return { ok: results.length > 0 && results.every((r) => r.ok), examples: results };
}
