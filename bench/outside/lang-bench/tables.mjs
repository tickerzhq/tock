// The tables of README.md, from results.json. Nothing here is typed in: a new run changes them.
export const COMMIT = "4c17c99c48e1ac55ef0da0af723e304c2e523f18";
export const TASKS = ["sieve", "base64", "binary-trees", "k-nucleotide", "chacha20"], LANGS = ["cpp", "rust", "go", "blood", "tock"];
export const NAMES = { cpp: "C++", rust: "Rust", go: "Go", blood: "Blood", tock: "tock" };
const SIZES = ["S", "M", "L"], OTHERS = LANGS.filter((l) => l !== "tock");
const ms = (n) => (n < 10 ? n.toFixed(2) : n < 100 ? n.toFixed(1) : String(Math.round(n))), times = (n) => (n < 10 ? n.toFixed(2) : n < 100 ? n.toFixed(1) : String(Math.round(n)));
const list = (xs) => (xs.length < 2 ? xs.join("") : `${xs.slice(0, -1).join(", ")} and ${xs.at(-1)}`);
const table = (head, rows) => [`| ${head.join(" | ")} |`, `| ${head.map(() => "---").join(" | ")} |`, ...rows.map((r) => `| ${r.join(" | ")} |`)].join("\n");
/** Where tock is among the five on one task and size, by the median. */
export function place(cells) { const mine = cells.tock.median_ms; return mine === undefined ? undefined : 1 + OTHERS.filter((l) => cells[l].median_ms < mine).length; }
export function report(r) {
  const each = (f) => TASKS.flatMap((t) => SIZES.map((s) => f(t, s, r.tasks[t][s])));
  const time = table(["Task", "Size", ...LANGS.map((l) => NAMES[l]), "tock against Rust", "tock's place of 5"], each((t, s, c) => [t, `${s} (${r.config.sizes[t][s]})`, ...LANGS.map((l) => (c[l].stopped ? "did not finish" : ms(c[l].median_ms))), c.tock.stopped ? "none" : `${times(c.tock.median_ms / c.rust.median_ms)} times`, c.tock.stopped ? "none" : String(place(c))]));
  const spread = table(["Task", "Size", ...LANGS.map((l) => NAMES[l])], each((t, s, c) => [t, s, ...LANGS.map((l) => (c[l].stopped ? "did not finish" : `${ms(c[l].q1_ms)} to ${ms(c[l].q3_ms)}`))]));
  const memory = table(["Task", "Size", ...LANGS.map((l) => NAMES[l])], each((t, s, c) => [t, s, ...LANGS.map((l) => (c[l].stopped ? `stopped at ${Math.round(c[l].rss_max_mib)}` : c[l].rss_max_mib.toFixed(c[l].rss_max_mib < 10 ? 1 : 0)))]));
  const lines = table(["Task", ...LANGS.map((l) => NAMES[l])], TASKS.map((t) => [t, ...LANGS.map((l) => r.lines[t][l])]));
  const cells = each((t, s, c) => ({ t, s, c, p: place(c) })), ran = cells.filter((x) => x.p), beat = ran.filter((x) => x.p < 5), last = ran.filter((x) => x.p === 5);
  const ahead = beat.map(({ t, s, c }) => { const { median_ms: m, q3_ms: q } = c.tock, won = OTHERS.filter((l) => c[l].median_ms > m), clear = won.filter((l) => c[l].q1_ms > q); return `${t} ${s}: ahead of ${list(won.map((l) => NAMES[l]))}${clear.length === won.length ? "" : clear.length ? ` (clear of the spread only for ${list(clear.map((l) => NAMES[l]))})` : " (within the spread of the timings)"}`; });
  const extra = [...new Set(TASKS.flatMap((t) => Object.keys(r.tasks[t].S)))].filter((l) => !LANGS.includes(l)), variants = table(["Task", "Program", "S", "M", "L"], TASKS.flatMap((t) => extra.filter((l) => r.tasks[t].S[l]).map((l) => [t, l, ...SIZES.map((s) => ms(r.tasks[t][s][l].median_ms))])));
  const off = Object.entries(r.pins).filter(([l, v]) => !r.toolchains[l].includes(v)).map(([l, v]) => `${NAMES[l]} (pinned ${v})`);
  return [`## The numbers, ${r.date}`, ...(r.note ? [r.note] : []),
    `Milliseconds inside the algorithm, the median of ${r.config.runs} runs after ${r.config.warmup} warm-up round${r.config.warmup === 1 ? "" : "s"}. Smaller is better.`, time,
    `tock is last of the five on ${last.length} of the ${ran.length} cells it finished, and did not finish ${cells.length - ran.length} of ${cells.length}. ${ahead.length ? `It is ahead of somebody on ${ahead.length}:\n\n${ahead.map((a) => `- ${a}.`).join("\n")}` : "It is ahead of nobody anywhere."}`,
    "### The middle half of the runs, milliseconds", spread, "### Peak memory, MiB, the most of any run", memory,
    ...(extra.length ? ["### The suite's own variants, which ran along, milliseconds", variants] : []), "### Lines of the algorithm, as the suite counts them", lines,
    "### What ran", `${r.machine.cpu}, ${r.machine.vcpus} processors, ${r.machine.memory_gib} GiB, ${r.machine.os}, kernel ${r.machine.kernel}.`,
    table(["Language", "Version", "How it was built", "Cases passed: " + TASKS.join(", ")], LANGS.map((l) => [NAMES[l], r.toolchains[l], `\`${r.flags[l]}\``, TASKS.map((t) => r.checks[t][l]).join(", ")])),
    `The tock line calls the compiler, which then calls \`rustc ${r.rustc} -Ctarget-cpu=${r.isa.level}\` on the Rust it wrote. ${off.length ? `Not the version the suite pins: ${list(off)}.` : "Every version is the one the suite pins."}`].join("\n\n");
}
const OPEN = "<!-- made by run.mjs readme: do not edit -->", CLOSE = "<!-- end of what run.mjs made -->";
export function filled(page, r) { const [a, rest] = page.split(OPEN), z = rest.split(CLOSE)[1]; return `${a}${OPEN}\n\n${report(r)}\n\n${CLOSE}${z}`; }
