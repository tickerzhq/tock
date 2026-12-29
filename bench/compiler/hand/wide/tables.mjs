// The part of README.md between its two marks, made from wide.json, warm.json, safety.json and lean.json and nothing else, so that no number in it is typed by hand.
import { CATEGORIES } from "./ranks.mjs";
import { answer } from "./standing.mjs";
const row = (c) => `| ${c.join(" | ")} |`, grid = (head, rows) => [row(head), row(Array(head.length).fill("---")), ...rows.map(row)].join("\n");
const kb = (b) => (b === 0 ? "none" : b < 1024 * 1000 ? Math.max(1, Math.round(b / 1024)) + " KB" : (b / 1048576).toFixed(b < 10 * 1048576 ? 1 : 0) + " MB"), and = (xs) => (xs.length < 2 ? xs.join("") : `${xs.slice(0, -1).join(", ")} and ${xs.at(-1)}`);
const FORMS = { time: (x) => x.toFixed(3), start: (x) => x.toFixed(1), memory: (x) => (x / 1024).toFixed(x < 1024 ? 2 : 1), build: (x) => String(Math.round(x)), program: kb, shipped: kb, tokens: String, lines: String };
const NAMES = { time: "Run time", start: "Start", memory: "Memory", build: "Build time", program: "Size of the program", shipped: "Size with the runtime it needs", tokens: "Length in tokens", lines: "Length in lines" };
export function report(w, warm, safety, lean, fresh) {
  const R = w.ranks, name = (l) => w.languages[l].name, of = (c, l) => R[c].order.find((o) => o.lang === l), cell = (c, l) => { const o = of(c, l); return o ? `${FORMS[c](o.value)} (${o.rank})` : "none"; }, ls = R.time.order.map((o) => o.lang), ids = Object.keys(w.tasks), out = [];
  out.push(`**${answer(Object.fromEntries(R.time.order.map((o) => [o.lang, o.value])), Object.fromEntries(ls.map((l) => [l, name(l)])), fresh)}**`);
  out.push(`## The numbers, ${w.date}`, `${ls.length} languages, ${ids.length} tasks, ${ls.length * ids.length} programs, ${ls.length * Object.values(w.method.inputs).reduce((a, b) => a + b, 0)} answers checked. In brackets is the place in the column, where 1 is the best. Smaller is better everywhere.`);
  out.push(grid(["Language", "Run, microseconds", "Start, ms", "Memory, MB", "Build, ms", "Program", "With its runtime", "Tokens", "Lines"], ls.map((l) => [name(l), ...Object.keys(CATEGORIES).map((c) => cell(c, l))])));
  out.push("### Where tock stands", Object.entries(R).map(([c, x]) => {
    const ahead = x.order.filter((o) => o.rank < x.tock).map((o) => name(o.lang)), firsts = x.tock_first_on.filter((id) => !x.tock_even_on.includes(id));
    return `- **${NAMES[c]}: ${x.tock} of ${x.languages}.** ${ahead.length ? `Ahead of it: ${and(ahead)}.` : "No language is ahead of it."} ${x.tock_first_on.length ? `No language beats it on ${x.tock_first_on.length} of the ${ids.length} tasks: ${and(x.tock_first_on)}.${x.tock_even_on.length ? ` On ${and(x.tock_even_on)} the lead is within the spread of the timings.` : ""}` : "On every task some language beats it."}${c === "time" && !firsts.length && x.tock_first_on.length ? " None of these leads is clear." : ""}`;
  }).join("\n"));
  const worst = ids.map((id) => { const best = R.time.tasks[id].best[0]; return { id, best, times: w.tasks[id].tock.us / w.tasks[id][best].us, rank: R.time.tasks[id].rank }; }).sort((a, b) => b.times - a.times);
  out.push(`Its worst tasks by run time: ${and(worst.slice(0, 3).map((x) => `${x.id} (place ${x.rank}, ${x.times.toFixed(1)} times the time of ${name(x.best)})`))}.`);
  out.push("### Run time of each task, microseconds an input", grid(["Language", ...ids], ls.map((l) => [name(l), ...ids.map((id) => w.tasks[id][l].us.toFixed(3))])));
  out.push(`Load of the machine before and after: ${w.load.map((l) => `${l.what} ${l.before} and ${l.after}`).join(", ")}. The machine: ${w.machine.cpu}, ${w.machine.cores} cores, ${w.machine.memory_gb} GB, ${w.machine.os}, shared with other work. The low and high of every number are in \`wide.json\`.`);
  out.push("### Versions and flags", grid(["Language", "Version", "Flags", "How it runs", "What it needs besides Linux"], ls.map((l) => { const x = w.languages[l]; return [x.name, x.version, `\`${x.flags}\``, { native: "machine code made before", jit: "machine code made while it runs", bytecode: "read by an interpreter" }[x.kind], x.needs.length ? `${and(x.needs)}, ${kb(x.runtime_bytes)}` : "nothing"]; })));
  const c = w.languages.c?.tokens_without_table; if (c) out.push(`C has no map, so its programs share one of their own, \`programs/table.h\`, and it counts in the length of each program that uses it. Without it C is at ${c} tokens.`);
  if (warm) out.push(`### Is the warm-up long enough, ${warm.date}`, "Microseconds an input, geometric mean of the tasks, best of three, after so many untimed passes over all inputs:", grid(["Language", ...warm.passes.map((p) => p.toLocaleString("en-US"))], Object.entries(warm.languages).map(([l, xs]) => [name(l), ...xs.map((x) => (x === null ? "not run" : x.toFixed(3)))])));
  if (lean) out.push(`### The others at their leanest, ${lean.date}`, "Above, each language is built the way its own guide says. For C that means a program that finds the system's library when it starts, which takes time and memory that tock does not spend. Here the languages without a runtime of their own are built again to start fast and take little, beside the same tock programs. Median of the tasks, and for time the geometric mean:",
    grid(["Language", "Flags", "Start, ms", "Memory, MB", "Program", "Run, microseconds"], Object.entries(lean.languages).sort((a, b) => a[1].start_ms - b[1].start_ms).map(([l, x]) => [name(l), l === "tock" ? "as above" : `\`${x.flags}\``, x.start_ms.toFixed(2), (x.memory_kb / 1024).toFixed(2), kb(x.program_bytes), x.us.toFixed(3)])));
  if (safety) {
    const link = ([says, u]) => (u.startsWith("http") ? `[${says}](${u})` : `${says} (\`${u}\`)`);
    out.push(`### Safety, as facts, ${safety.date}`, "Each answer links to the page of the maker it rests on. The words taken from that page are in `safety.json`. The loop was started here in every language.");
    out.push(grid(["Language", "Memory safe by default", "A whole number too large", "An endless loop", "Checked before it runs"], [["tock", ...["memory", "overflow", "endless", "before"].map((k) => safety.tock[k])], ...Object.entries(safety.languages).map(([l, f]) => [name(l), link(f.memory), link(f.overflow), f.endless.startsWith("still") ? "runs on" : f.endless, link(f.before)])]));
    out.push("What tock does, shown by the programs in `safety/tock`:", safety.shown.map((t) => `- \`${t.program}.tock\` given \`${JSON.stringify(t.input)}\`: ${t.got === null ? "refused" : t.got === "the program stopped" ? "stopped" : `answers \`${t.got}\``}. ${t.says}.`).join("\n"));
  }
  return out.join("\n\n");
}
export const MARKS = ["<!-- made by wide.mjs readme: do not edit -->", "<!-- end -->"];
/** README.md with its middle made again. */
export const filled = (page, middle) => { const [a, b] = MARKS, i = page.indexOf(a), j = page.indexOf(b); if (i < 0 || j < i) throw new Error("README.md has lost its marks"); return `${page.slice(0, i + a.length)}\n\n${middle}\n\n${page.slice(j)}`; };
