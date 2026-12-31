// Checks the 12 bit messages of the run again, without a model or a GPU.
//   node bench/mind/check.mjs          message.tock makes the first 40 messages, plain code makes all 1,500, and each is looked up
//   node bench/mind/check.mjs all      message.tock makes all 1,500 (about two minutes on four cores)
// requests.json has the 32 numbers of Qwen's state the program reads for each request. heard.json has the topic each model named first when each of
// the 4,096 messages was written into it. So the share of requests each model got right can be counted again here, and has to be the one in results.json.
import { readFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import vm from "node:vm";
import { INTERPRETER } from "../compiler/tock.mjs";
const read = (f) => readFileSync(new URL(f, import.meta.url), "utf8"), data = (f) => JSON.parse(read(f));

/** What message.tock answers for these states, in tock's own interpreter. */
export function tock(states) {
  const c = vm.createContext({ src: read("message.tock"), lists: read("program.json") });
  vm.runInContext(`${INTERPRETER}\nlists = JSON.parse(lists).lists;`, c);
  return states.map((s) => { c.state = JSON.stringify(s); return vm.runInContext("run(src, [JSON.parse(state), lists])", c); });
}
/** The same in plain code: the list nearest to the state, the first of them when two are as near. */
export function plain(states) {
  const lists = data("program.json").lists;
  return states.map((s) => { let best = 0, least = Infinity; lists.forEach((l, m) => { let d = 0; for (let i = 0; i < l.length; i++) d += (s[i] - l[i]) ** 2; if (d < least) { best = m; least = d; } }); return best; });
}
/** The share of requests whose message makes each model name the right topic, and the same when every request gets the message of the one after it. */
export function score(messages, requests = data("requests.json")) {
  const { topics, messages: heard } = data("heard.json"), share = (at) => Object.fromEntries(["qwen", "smol", "granite"].map((g) => [g, +(requests.filter((r, i) => topics[heard[messages[at(i)]][g]] === r.topic).length / requests.length).toFixed(4)]));
  return { right: share((i) => i), another: share((i) => (i + 1) % requests.length) };
}

if (!isMainThread) parentPort.postMessage(tock(workerData));
else if (process.argv[1] === new URL(import.meta.url).pathname) {
  const requests = data("requests.json"), states = requests.map((r) => r.state), all = plain(states), n = process.argv[2] === "all" ? states.length : 40, w = Math.min(4, availableParallelism()), size = Math.ceil(n / w);
  const made = (await Promise.all(Array.from({ length: w }, (_, i) => new Promise((ok, no) => new Worker(new URL(import.meta.url), { workerData: states.slice(i * size, Math.min(n, (i + 1) * size)) }).on("message", ok).on("error", no))))).flat();
  if (made.length !== n || made.some((m, i) => m !== all[i])) throw new Error("message.tock and the plain code differ");
  const got = score(all, requests), said = data("results.json").codes.find((c) => c.sender === "qwen" && c.bits === 12 && c.made === "evolved").right;
  console.log(`message.tock made ${n} of ${all.length} messages, each the same as the plain code's\nright ${JSON.stringify(got.right)}\nwith another request's message ${JSON.stringify(got.another)}`);
  if (JSON.stringify(got.right) !== JSON.stringify(said)) throw new Error(`results.json says ${JSON.stringify(said)}`);
}
