// Can a published quantum code record be checked by a program whose own machine code is proved correct?
// Every number here is read from public/distance/records.json, a byte copy of lean/proven/Distance/records.json
// (written by lean/proven/Distance/recount.py), and from the differential and refusal records beside it.
// tests/distance.test.mjs pins their sha256 and, when the originals are in the checkout, their bytes.
import records from "../../public/distance/records.json" with {type: "json"};
import differential from "../../public/distance/differential.json" with {type: "json"};
import refusals from "../../public/distance/refusals.json" with {type: "json"};
import type {Block} from "./blocks.ts";

const repo = "https://github.com/tickerzhq/tock";
const format = (x: number) => x.toLocaleString("en-US");
export const listed = (xs: string[]) => (xs.length < 2 ? xs.join("") : xs.slice(0, -1).join(", ") + " and " + xs.at(-1));

export type Code = (typeof records.codes)[number];
export const codes: Code[] = records.codes;
type Source = {who: string; title: string; record: string; doi: string; licence: string};
export const sources = records.sources as Record<string, Source>;
const names = Object.keys(sources);

export const passed = codes.filter((c) => c.verdict === 1);
export const failed = codes.filter((c) => c.verdict === 0);
export const notRun = codes.filter((c) => c.verdict === null);
const withD = (d: number) => passed.filter((c) => c.d === d).length;
const ns = codes.map((c) => c.n);
export const smallest = Math.min(...ns), largest = Math.max(...ns);
export const bytes = codes.reduce((s, c) => s + (c.certificate_bytes ?? 0), 0);
export const checkers = [...new Set(codes.map((c) => c.checker_sha256))];
export const listedHashes = codes.filter((c) => c.sha256_as_listed).length;
const leftOut = Object.values(records.left_out).reduce((s, x) => s + Number(x.match(/^\d+/)![0]), 0);
export const total = codes.length + leftOut;

/** A size in decimal units, as the recount printed it. */
export const size = (b: number) => (b >= 1e9 ? (b / 1e9).toFixed(2) + " GB" : (b / 1e6).toFixed(1) + " MB");
const short = (file: string) => file.split("/").at(-1)!.replace(/\.txt$/, "");
const bySource = names.map((s) => [sources[s].who, codes.filter((c) => c.source === s).length] as const);

const random = differential.random, wide = differential.wide;
const broken = Object.entries(differential.broken).filter(([k]) => k !== "control");
const breaks = refusals.breaks.filter((b) => b.name !== "control");
const refused = breaks.filter((b) => !b.accepted).length;
const control = refusals.breaks.find((b) => b.name === "control")!;

export const title = "A distance checker that brings its proof";
export const question = "Can a published quantum code record be checked by a program whose own machine code is proved correct?";
export const answer = `Yes, for the ${format(codes.length)} records it could reach. A small Linux program, whose machine code Lean has proved correct, read the ${format(codes.length)} published codes with distance 5 or 7 from three public collections and passed ${passed.length === codes.length ? "every one" : `${format(passed.length)} of them`}.`;
export const description = `${format(passed.length)} of ${format(codes.length)} published quantum codes with distance 5 or 7 pass a checker whose own machine code is proved correct in Lean.`;

export const table: Block = {table: {
  label: "Every code recounted",
  head: ["Code", "Source", "n", "k", "d", "t", "Verdict", "Certificate", "sha256 of the file"],
  rows: codes.map((c) => [short(c.file), sources[c.source].who, String(c.n), String(c.k), String(c.d), String(c.t), c.verdict === 1 ? "pass" : c.verdict === 0 ? "fail" : "not run", c.certificate_bytes ? size(c.certificate_bytes) : "", c.sha256.slice(0, 16)]),
}};

export const blocks: Block[] = [
  {p: question},
  {p: answer},
  {h2: "The question", id: "question"},
  {p: "A quantum error-correcting code is judged by its distance: how many qubits an error must touch before the code can miss it. Researchers publish new codes with record distances, found by search programs that readers have to trust. We asked whether a reader could instead check the record with a program that is itself proved, down to the bytes the processor runs."},
  {h2: "How we checked", id: "method"},
  {p: "The certificate. For a code and a number t, it lists every error on up to t qubits with its pattern of failed checks, the syndrome, in strictly increasing order, then their count. If no two errors share a syndrome, the code catches every error on up to 2t qubits, so its distance is at least 2t + 1. A distance of 5 needs t = 2, a distance of 7 needs t = 3."},
  {p: "The proved checker. A Linux program of about 41 KB recomputes each syndrome from the code's rows, checks that the list only increases, that each error has at most t qubits, and that the count is the number of such errors, so none is missing. It prints 1 or 0. Lean has proved, against a model of the processor and of Linux, that when these bytes print 1 the syndromes really are distinct. The proof uses only Lean's three usual axioms. It handles codes of up to 256 qubits and 256 checks."},
  {p: `Tested against a brute force. On ${format(random.cases)} small random codes the checker and an independent brute force agree on ${format(random.agree)}, and on ${format(wide.cases)} wide ones, up to 256 qubits by 256 checks, they agree on ${format(wide.agree)}. Each of ${broken.length} broken certificates of the [[5,1,3]] code gets 0.`},
  {p: `Lean refuses broken proofs. With Lean ${refusals.lean}, the untouched certificate is accepted, and ${refused} of ${breaks.length} broken ones are refused: ${listed(breaks.map((b) => b.what.replace(/\.$/, "").replace(/^./, (x) => x.toLowerCase())))}.`},
  {p: `The records. Three collections on Zenodo, each read in full and checked against the sha256 its author lists: ${listed(bySource.map(([who, n]) => `${who}, ${format(n)} codes recounted`))}. Of their ${format(total)} codes, ${format(codes.length)} have a distance of 5 or 7. The other ${format(leftOut)} have an even distance, which this checker cannot show, or a distance of 9, whose certificates would run to hundreds of gigabytes.`},
  {h2: "What we found", id: "result"},
  {p: `${format(passed.length)} of ${format(codes.length)} pass: ${format(withD(5))} with distance 5 and ${format(withD(7))} with distance 7, from ${format(smallest)} to ${format(largest)} qubits. ${failed.length ? `${format(failed.length)} failed.` : "None failed."} ${notRun.length ? `${format(notRun.length)} were not run.` : ""}`.trim()},
  {p: `The certificates came to ${size(bytes)} in all. They were streamed into the checker and hashed, never stored. Every row records the certificate's sha256 and the checker's, ${checkers.length === 1 ? "the same checker for all" : `${checkers.length} checkers`}. ${format(listedHashes)} of ${format(codes.length)} files have the sha256 their author lists.`},
  table,
  {p: "The table shows the first 16 hex digits of each file's sha256. The full hashes, the certificate hashes and the run times are in the data file."},
  {links: [["Data: distance/records.json", "/distance/records.json"], ["The brute force comparison", "/distance/differential.json"], ["The refused proofs", "/distance/refusals.json"]]},
  {h2: "What you still trust", id: "trusted"},
  {p: "The model of the x86 processor and of Linux, from Rattle, at a pinned commit. Lean's own kernel."},
  {p: "The reader: about 40 lines of Lean that say how the certificate's text becomes rows, and the short script that turns each author's file into rows. That the rows in each file are the published code."},
  {p: "The textbook step from distinct syndromes to distance. Lean proves that no error on up to 2t qubits goes unnoticed. That this is what distance means is the definition, and is not stated in Lean."},
  {h2: "What it does not cover", id: "limits"},
  {p: "The exact distance. A pass says the distance is at least the published one, not that it is no more."},
  {p: "Even distances. The certificate shows 2t + 1, so a distance of 6 can only be shown as 5. It is the pure distance, so a degenerate code cannot pass."},
  {p: "Distance 9. At t = 4 the certificates of these codes would run to hundreds of gigabytes each."},
  {p: `Version 1.1.0 of Turgut's collection, published December 26, 2026 with 195 codes. Only version 1.0.0 was run.`},
  {p: "A pass does not say the rows commute or how many logical qubits the code holds."},
  {h2: "Check it yourself", id: "check"},
  {p: `On Linux with elan, Lean's installer, in a copy of [tock](${repo}). The first line builds the checker and has Lean check its proof. The second fetches the three records from Zenodo and recounts them. With a budget of ${format(records.budget_gb)} GB a certificate it reaches every code. That takes hours.`},
  {command: "sh lean/proven/check.sh\npython3 lean/proven/Distance/recount.py --fresh --budget " + records.budget_gb},
  {h2: "Earlier work", id: "earlier"},
  {p: "This is not the first machine-checked code distance. In a search on December 30, 2026 we found [Lean-QEC](https://arxiv.org/abs/2605.16523) (May 2026), which proves distances in Lean through a verified translation to SAT, [QECCertificates](https://qcl-suat.github.io/en/news/qeccertificates-open-source.html) (October 2026), and [FFDist](https://github.com/Tencent-Hunyuan/Hyra-results/pull/20) (December 2026), whose Lean checkers are proved sound and compiled to native code. In all of them the proof is about Lean code, and the compiler that turns it into a program is trusted. We found none whose proof covers the machine code that runs, as this one does. That is what we searched, not proof that nothing earlier exists."},
  {h2: "Sources", id: "sources"},
  ...names.map((s): Block => ({p: `${sources[s].who}, [${sources[s].title}](${sources[s].record}), Zenodo, 2026, doi:${sources[s].doi}. Licensed ${sources[s].licence}.`})),
  {p: "Each collection is used under the [Creative Commons Attribution 4.0 licence](https://creativecommons.org/licenses/by/4.0/). The codes are the authors'. The recount and its records are ours, and we changed nothing in the codes."},
  {p: "The processor and Linux model is [Rattle](https://github.com/anthropics/rattle) by Anthropic, Apache 2.0, which its authors call a research preview."},
];
