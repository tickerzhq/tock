// The tables of README.md, from results.json. Nothing here is typed in: a new run changes them.
export const COMMIT = "1181b3b83fea52ee85a66548845f8bf92e33fb67";
export const TASKS = ["nqueen", "sudoku", "bedcov"];
const sec = (ms) => (ms / 1000).toFixed(2), table = (head, rows) => [`| ${head.join(" | ")} |`, `| ${head.map(() => "---").join(" | ")} |`, ...rows.map((r) => `| ${r.join(" | ")} |`)].join("\n");
const list = (xs) => (xs.length < 2 ? xs.join("") : `${xs.slice(0, -1).join(", ")} and ${xs.at(-1)}`);
/** Where a language is among those that have the task, by the median. */
export const place = (cells, l) => 1 + Object.values(cells).filter((c) => c.median_ms < cells[l].median_ms).length;
export function report(r) {
  const langs = Object.keys(r.languages).filter((l) => TASKS.some((t) => r.tasks[t][l])), name = (l) => r.languages[l].name, cell = (l, f) => TASKS.map((t) => (r.tasks[t][l] ? f(r.tasks[t][l], t) : "none"));
  const sums = langs.map((l) => ({ l, all: TASKS.every((t) => r.tasks[t][l]), sum: TASKS.reduce((n, t) => n + (r.tasks[t][l]?.median_ms ?? 0), 0) })).sort((a, b) => b.all - a.all || a.sum - b.sum);
  const time = table(["Language", ...TASKS, "all three"], sums.map(({ l, all, sum }) => [name(l), ...cell(l, (c, t) => `${sec(c.median_ms)} (${place(r.tasks[t], l)})`), all ? sec(sum) : "none"]));
  const spread = table(["Language", ...TASKS], sums.map(({ l }) => [name(l), ...cell(l, (c) => `${sec(c.q1_ms)} to ${sec(c.q3_ms)}`)])), memory = table(["Language", ...TASKS], sums.map(({ l }) => [name(l), ...cell(l, (c) => String(Math.round(c.memory_mib)))]));
  const against = TASKS.map((t) => { const cs = r.tasks[t], mine = cs.tock, over = Object.keys(cs).filter((l) => l !== "tock" && cs[l].median_ms > mine.median_ms).sort((a, b) => cs[a].median_ms - cs[b].median_ms); return `- **${t}**: place ${place(cs, "tock")} of ${Object.keys(cs).length}, ${(mine.median_ms / cs.c.median_ms).toFixed(2)} times the time of C with gcc${cs.rust ? ` and ${(mine.median_ms / cs.rust.median_ms).toFixed(2)} times that of Rust` : ""}. ${over.length ? `It takes less time than ${list(over.map(name))}.` : "No language here takes longer."}`; });
  return [`## The numbers, ${r.date}`, ...(r.note ? [r.note] : []), `Seconds for the whole process, the median of ${r.runs} run${r.runs === 1 ? "" : "s"}. In brackets is the place among the languages that have the task. Smaller is better. "none" means that the suite has no such program, or that it was not built here.`, time, "Against the others, tock is here:", against.join("\n"),
    Object.keys(r.other).length ? `Every program prints what the suite's C prints, except ${list(Object.entries(r.other).map(([l, ts]) => `${name(l)} on ${list(ts)}`))}.` : "Every program prints what the suite's C prints.", "### The middle half of the runs, seconds", spread, "### Peak memory, MiB, the most of any run", memory, "### What ran", `${r.machine.cpu}, ${r.machine.vcpus} processors, ${r.machine.memory_gib} GiB, kernel ${r.machine.kernel}.`,
    table(["Language", "Version", "How it was built"], langs.map((l) => [name(l), r.languages[l].version, r.languages[l].flags === "none" ? "not built before" : `\`${r.languages[l].flags}\``])),
    ...(r.missing.length ? [`No compiler was found for ${list(r.missing)}.`] : []), ...(Object.keys(r.failed).length ? [`Not built here: ${Object.entries(r.failed).map(([l, ts]) => `${name(l)} (${list(Object.keys(ts))})`).join(", ")}. The reasons are in \`results.json\`.`] : [])].join("\n\n");
}
const OPEN = "<!-- made by run.mjs readme: do not edit -->", CLOSE = "<!-- end of what run.mjs made -->";
export function filled(page, r) { const [a, rest] = page.split(OPEN), z = rest.split(CLOSE)[1]; return `${a}${OPEN}\n\n${report(r)}\n\n${CLOSE}${z}`; }
