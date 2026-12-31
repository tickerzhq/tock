// The field's last week: every qubit code published from December 24 to 31, 2026 with a claimed distance of at most
// 7, recounted by the same proved checker. Every number is read from public/distance/week.json, a byte copy of
// lean/proven/Distance/week.json (written by lean/proven/Distance/week.py). tests/distance.test.mjs pins it.
import week from "../../public/distance/week.json" with {type: "json"};
import type {Block} from "./blocks.ts";

const format = (x: number) => x.toLocaleString("en-US");
const repo = "https://github.com/tickerzhq/tock";

type Row = {
  source: string; file: string; sha256: string; n: number; k: number; d: number; t: number; rows: number;
  claim: string; verdict: number | null; reason?: string; finding?: string; exact?: number | null;
  witness_verdict?: number | null; certificate_bytes?: number; shown?: number; kept?: string;
  lighter?: {weight: number; witness_verdict: number | null; witness_sha256: string; P: string};
  board_certificate?: {d_exact?: boolean; d_lower?: number | null} | null;
};
type Source = {who: string; title: string; date: string; record: string; licence: string; paper?: string; doi?: string};

export const codes = week.codes as Row[];
export const sources = week.sources as Record<string, Source>;
export const summary = week.summary as Record<string, number>;
const names = Object.keys(sources);
const of = (s: string) => codes.filter((c) => c.source === s).length;
const boardWeek = (codes as (Row & {date?: string | null})[]).filter((c) => c.source === "unitary" && (c.date ?? "") >= "2026-12-24").length;

export const ran = codes.filter((c) => c.verdict !== null);
export const passed = codes.filter((c) => c.verdict === 1);
export const exact = codes.filter((c) => c.exact);
export const degenerate = codes.filter((c) => c.finding === "degenerate");
export const lighter = codes.filter((c) => c.finding === "lighter logical");
export const lowD = codes.filter((c) => c.reason?.startsWith("d = "));
export const tooBig = codes.filter((c) => c.reason?.includes("reads at most 256"));
export const overBudget = codes.filter((c) => c.reason === "past the budget");
export const notYet = codes.filter((c) => c.reason === "not yet run");
export const lightRow = codes.filter((c) => c.verdict === null && c.finding);
export const reached = codes.length - lowD.length - tooBig.length;
// What the search rules out: a pass or a degenerate code with an odd d leaves no logical operator lighter than d; with
// an even d, t = (d - 2) / 2 reaches only d - 1, so one of weight d - 1 is not ruled out.
const looked = codes.filter((c) => c.verdict === 1 || c.finding);
const oddLooked = looked.filter((c) => c.d % 2 === 1).length, evenLooked = looked.length - oddLooked;
const odd = passed.filter((c) => c.d % 2 === 1).length;
const bytes = ran.reduce((s, c) => s + (c.certificate_bytes ?? 0), 0);
const size = (b: number) => (b >= 1e9 ? (b / 1e9).toFixed(1) + " GB" : (b / 1e6).toFixed(1) + " MB");

// Where the board's own certificate (a SAT solver, not proved) says the distance is exact, and the proved checker
// passed the same code: two independent routes to one lower bound.
const boardExact = passed.filter((c) => c.source === "unitary" && c.board_certificate?.d_exact).length;
const boardPassed = passed.filter((c) => c.source === "unitary").length;

const bySource = names.map((s) => {
  const of = codes.filter((c) => c.source === s);
  const n = (f: (c: Row) => boolean) => String(of.filter(f).length);
  return [sources[s].who + (s === "lyle255" ? ", distance 7" : s === "lyle" ? ", GF(2)" : ""), String(of.length), n((c) => c.verdict === 1), n((c) => !!c.exact), n((c) => c.finding === "degenerate"), n((c) => c.finding === "lighter logical"), n((c) => c.verdict === null && !c.finding)];
});

export const sourceTable: Block = {table: {
  label: "The week by record",
  head: ["Record", "Codes", "Pass", "Exact", "Degenerate", "Lighter logical", "Not run"],
  rows: bySource,
}};

const short = (file: string) => file.split("/").at(-1)!.replace(/\.(txt|json)$/, "").replace(/^stabilizer$/, "");
const label = (c: Row) => (c.source === "lyle255" ? `n${c.n}` : short(c.file));
const verdictWord = (c: Row) => (c.verdict === 1 ? "pass" : c.finding === "lighter logical" ? "lighter logical" : c.finding === "degenerate" ? "degenerate" : "not run");

export const recordTable: Block = {table: {
  label: "Every code of Lyle's two records",
  head: ["Code", "Source", "n", "k", "d", "Verdict", "Distance shown", "sha256 of the file"],
  rows: codes.filter((c) => c.source !== "unitary").map((c) => [label(c), sources[c.source].who, String(c.n), String(c.k), String(c.d), verdictWord(c), c.exact ? `exactly ${c.exact}` : c.verdict === 1 ? `at least ${c.shown}` : "", c.sha256.slice(0, 16)]),
}};

export const lighterTable: Block = {table: {
  label: "Codes with a logical operator lighter than claimed",
  head: ["Code", "n", "k", "Claimed d", "Weight found", "Witness checker", "sha256 of the witness"],
  rows: lighter.map((c) => [short(c.file), String(c.n), String(c.k), String(c.d), String(c.lighter!.weight), c.lighter!.witness_verdict === 1 ? "pass" : c.lighter!.witness_verdict === 0 ? "fail" : "too many rows", c.lighter!.witness_sha256.slice(0, 16)]),
}};

const sourceLine = (s: string) => {
  const x = sources[s];
  const where = x.doi ? `doi:${x.doi}` : `commit ${(week.sources as Record<string, {commit?: string}>)[s].commit?.slice(0, 7)}`;
  return `${x.who}, [${x.title}](${x.record}), ${x.date}, ${where}. Licensed ${x.licence}.${x.paper ? ` [Announcement](${x.paper}).` : ""}`;
};

export const blocks: Block[] = [
  {h2: "The field's last week", id: "week"},
  {p: `From December 24 to 31, 2026, three records published new qubit codes. Version 1.1.0 of Arda Turgut's is in the recount above. The other two are Wayde Lyle's: ${format(of("lyle"))} over GF(2) in his 740 codes over four fields, and a second record of ${format(of("lyle255"))} codes of distance 7. The Unitary Foundation's open QEC Challenge leaderboard, as it stood on December 31, holds ${format(of("unitary"))} codes with a claimed distance of at most 7, ${format(boardWeek)} of them added that week; we took all of them. That is ${format(codes.length)} codes, each read with the same proved checker at t = (d - 1) / 2, each file fetched at a pinned commit and checked against the hash its record lists.`},
  {p: `The checker reached ${format(reached)} of them. The other ${format(lowD.length + tooBig.length)} it cannot read or has nothing to show for: ${format(lowD.length)} claim a distance of 1 or 2, where t is 0, and ${format(tooBig.length)} have more than 256 qubits or rows.${overBudget.length ? ` ${format(overBudget.length)} were left for a later run, their certificates past the budget.` : ""}${notYet.length ? ` ${format(notYet.length)}, with certificates of up to 22 GB each, are still running; this page will say what they give.` : ""}`},
  {p: `${format(passed.length)} passed: the pure distance is at least d, or d - 1 for an even d. ${format(odd)} of them have an odd d, and for ${format(exact.length)} of those, with at most 62 rows, the witness checker also accepted a logical operator of weight d, so the distance is exactly the claimed one. The certificates came to ${size(bytes)}, streamed and never stored.`},
  {p: `${format(degenerate.length)} did not pass because they are degenerate: two Paulis of weight at most t share a syndrome, so the pure-distance checker prints 0${lightRow.length ? `, or, for ${format(lightRow.length)} with a row of weight at most 2t, must print 0 and was not run` : ""}. A 0 proves nothing, so each was looked at again by a separate program, not proved, that multiplies every pair with one syndrome. For all ${format(degenerate.length)} every product is a product of the rows, so nothing lighter than 2t + 1 is a logical operator and the claimed distance holds as far as that program sees. These distances are not shown by a proof.`},
  {p: lighter.length ? `${format(lighter.length)} codes have a logical operator lighter than their claimed distance, so the claim is wrong. Each is in the table below, with the witness kept in the repository.` : `No claim was refuted, within what was searched. For the ${format(oddLooked)} codes checked with an odd claimed d, no logical operator lighter than d was found. For the ${format(evenLooked)} with an even d, none lighter than d - 1, so one of weight d - 1 is not ruled out. The other ${format(codes.length - looked.length)} were not searched.`},
  ...(lighter.length ? [lighterTable] : []),
  sourceTable,
  {p: `Of the ${format(boardPassed)} leaderboard codes that passed, the board's own certificate, from a SAT solver, already calls the distance exact for ${format(boardExact)}. The proved checker is a second route to the same lower bound, through a program whose machine code is proved rather than a solver that is trusted.`},
  recordTable,
  {links: [["Data: distance/week.json", "/distance/week.json"], ["The script", `${repo}/blob/main/lean/proven/Distance/week.py`]]},
  {h3: "Sources of the week"},
  ...names.map((s): Block => ({p: sourceLine(s)})),
  {p: "The codes are their authors'. We fetched them, changed nothing and keep none in the repository: week.json holds each file's sha256 and our verdict."},
];

function listed(xs: string[]) {
  return xs.length < 2 ? xs.join("") : xs.slice(0, -1).join(", ") + " and " + xs.at(-1);
}
