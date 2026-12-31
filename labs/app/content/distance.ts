// Can a published quantum code record be checked by a program whose own machine code is proved correct?
// Every number here is read from public/distance/records.json, a byte copy of lean/proven/Distance/records.json
// (written by lean/proven/Distance/recount.py), from exact.json (written by exact.py), and from the differential and
// refusal records beside them.
// tests/distance.test.mjs pins their sha256 and, when the originals are in the checkout, their bytes.
import records from "../../public/distance/records.json" with {type: "json"};
import differential from "../../public/distance/differential.json" with {type: "json"};
import refusals from "../../public/distance/refusals.json" with {type: "json"};
import exact from "../../public/distance/exact.json" with {type: "json"};
import witnessDifferential from "../../public/distance/witness_differential.json" with {type: "json"};
import witnessRefusals from "../../public/distance/witness_refusals.json" with {type: "json"};
import type {Block} from "./blocks.ts";
import * as week from "./week.ts";

const repo = "https://github.com/tickerzhq/tock";
const format = (x: number) => x.toLocaleString("en-US");
export const listed = (xs: string[]) => (xs.length < 2 ? xs.join("") : xs.slice(0, -1).join(", ") + " and " + xs.at(-1));

export type Code = (typeof records.codes)[number];
export const codes: Code[] = records.codes;
type Source = {who: string; title: string; record: string; doi?: string; commit?: string; licence: string};
export const sources = records.sources as Record<string, Source>;
// The sources with rows. Turgut's two versions are one collection.
const names = Object.keys(sources).filter((s) => codes.some((c) => c.source === s));
export const collections = new Set(names.map((s) => s.replace(/-1\.1\.0$/, ""))).size;
const count = ["no", "one", "two", "three", "four", "five", "six"][collections] ?? format(collections);
const Count = count.replace(/^./, (x) => x.toUpperCase());
const where = (s: Source) => (s.doi ? `Zenodo, 2026, doi:${s.doi}` : `GitHub, 2026, commit ${s.commit!.slice(0, 12)}`);

// A file of Turgut's version 1.1.0 with the bytes of a file of version 1.0.0 keeps that row's verdict
// (same_bytes_as): it is the same code, so it is counted once.
const same = (c: Code) => "same_bytes_as" in c && Boolean(c.same_bytes_as);
export const reused = codes.filter(same);
export const counted = codes.filter((c) => !same(c));
export const run = counted.filter((c) => c.verdict !== null);
export const passed = run.filter((c) => c.verdict === 1);
export const failed = run.filter((c) => c.verdict === 0);
export const notRun = counted.filter((c) => c.verdict === null);
export const withD = (d: number) => passed.filter((c) => c.d === d).length;
const ns = run.map((c) => c.n);
export const smallest = Math.min(...ns), largest = Math.max(...ns);
export const bytes = counted.reduce((s, c) => s + (c.certificate_bytes ?? 0), 0);
export const checkers = [...new Set(run.map((c) => c.checker_sha256))];
export const listedHashes = codes.filter((c) => c.sha256_as_listed).length;
const leftOut = Object.values(records.left_out).reduce((s, x) => s + Number(x.match(/^\d+/)![0]), 0);
export const total = codes.length + leftOut;
const estimates = notRun.map((c) => ("estimated_bytes" in c ? Number(c.estimated_bytes) : 0));
const ninesRun = run.filter((c) => c.d === 9);
const biggest = (d: number) => Math.max(...run.filter((c) => c.d >= d).map((c) => c.certificate_bytes ?? 0));

/** A size in decimal units, as the recount printed it. */
export const size = (b: number) => (b >= 1e9 ? (b / 1e9).toFixed(2) + " GB" : (b / 1e6).toFixed(1) + " MB");
const short = (file: string) => file.split("/").at(-1)!.replace(/\.txt$/, "");
/** Who, and for Turgut's two versions, which one. */
export const label = (s: string) => (s.startsWith("turgut") ? `${sources[s].who}, version ${s === "turgut" ? "1.0.0" : "1.1.0"}` : sources[s].who);
const bySource = names.map((s) => [label(s), codes.filter((c) => c.source === s).length] as const);

const random = differential.random, wide = differential.wide;
const broken = Object.entries(differential.broken).filter(([k]) => k !== "control");
const breaks = refusals.breaks.filter((b) => b.name !== "control");
const refused = breaks.filter((b) => !b.accepted).length;
const control = refusals.breaks.find((b) => b.name === "control")!;

/** The upper bound: a logical operator of weight d for each code, checked by the proved witness checker. */
export type Exact = (typeof exact.codes)[number];
export const witnesses: Exact[] = exact.codes;
export const exactCodes = witnesses.filter((w) => w.verdict === 1 && w.weight === w.d && w.lower_bound_verdict === 1);
export const noWitness = witnesses.filter((w) => w.verdict !== 1);
export const rewritten = witnesses.filter((w) => "certificate_matches" in w && w.certificate_matches).length;
export const witnessCheckers = [...new Set(witnesses.map((w) => w.checker_sha256))];
const exactWithD = (d: number) => exactCodes.filter((c) => c.d === d).length;
const slowest = Math.max(...witnesses.map((w) => w.seconds ?? 0));
const wBroken = Object.entries(witnessDifferential.broken).filter(([k]) => k !== "control");
const wBreaks = witnessRefusals.breaks.filter((b) => b.name !== "control");
const wRefused = wBreaks.filter((b) => !b.accepted).length;

export const exactTable: Block = {table: {
  label: "Every code, exact distance",
  head: ["Code", "n", "k", "d", "Weight of P", "Verdict", "sha256 of the witness"],
  rows: witnesses.map((w) => [short(w.file), String(w.n), String(w.k), String(w.d), String(w.weight ?? ""), w.verdict === 1 ? "pass" : "no witness", (w.witness_sha256 ?? "").slice(0, 16)]),
}};

export const title = "A distance checker that brings its proof";
export const question = "Can a published quantum code record be checked by a program whose own machine code is proved correct?";
export const answer = `Yes, for the ${format(run.length)} records it could reach. A small Linux program, whose machine code Lean has proved correct, read ${format(run.length)} published codes with distance 5, 7 or 9 from ${count} public collections and passed ${passed.length === run.length ? "every one" : `${format(passed.length)} of them`}. A second proved program then checked a logical operator of weight d for ${exactCodes.length === run.length ? "each" : `${format(exactCodes.length)} of them`}, so ${exactCodes.length === run.length ? "every" : "each such"} distance is exactly the published one.`;
export const description = `${format(passed.length)} of ${format(run.length)} published quantum codes with distance 5, 7 or 9 pass a checker whose own machine code is proved correct in Lean.`;

export const table: Block = {table: {
  label: "Every code recounted",
  head: ["Code", "Source", "n", "k", "d", "t", "Verdict", "Certificate", "sha256 of the file"],
  rows: counted.map((c) => [short(c.file), label(c.source), String(c.n), String(c.k), String(c.d), String(c.t), c.verdict === 1 ? "pass" : c.verdict === 0 ? "fail" : "not run", c.certificate_bytes ? size(c.certificate_bytes) : "estimated_bytes" in c ? `about ${size(Number(c.estimated_bytes))}` : "", c.sha256.slice(0, 16)]),
}};

export const blocks: Block[] = [
  {p: question},
  {p: answer},
  {h2: "The question", id: "question"},
  {p: "A quantum error-correcting code is judged by its distance: how many qubits an error must touch before the code can miss it. Researchers publish new codes with record distances, found by search programs that readers have to trust. We asked whether a reader could instead check the record with a program that is itself proved, down to the bytes the processor runs."},
  {h2: "How we checked", id: "method"},
  {p: "The certificate. For a code and a number t, it lists every error on up to t qubits with its pattern of failed checks, the syndrome, in strictly increasing order, then their count. If no two errors share a syndrome, the code catches every error on up to 2t qubits, so its distance is at least 2t + 1. A distance of 5 needs t = 2, a distance of 7 needs t = 3, a distance of 9 needs t = 4."},
  {p: "The proved checker. A Linux program of about 41 KB recomputes each syndrome from the code's rows, checks that the list only increases, that each error has at most t qubits, and that the count is the number of such errors, so none is missing. It prints 1 or 0. Lean has proved, against a model of the processor and of Linux, that when these bytes print 1 the syndromes really are distinct. The proof uses only Lean's three usual axioms. It handles codes of up to 256 qubits and 256 checks."},
  {p: `Tested against a brute force. On ${format(random.cases)} small random codes the checker and an independent brute force agree on ${format(random.agree)}, and on ${format(wide.cases)} wide ones, up to 256 qubits by 256 checks, they agree on ${format(wide.agree)}. Each of ${broken.length} broken certificates of the [[5,1,3]] code gets 0.`},
  {p: `Lean refuses broken proofs. With Lean ${refusals.lean}, the untouched certificate is accepted, and ${refused} of ${breaks.length} broken ones are refused: ${listed(breaks.map((b) => b.what.replace(/\.$/, "").replace(/^./, (x) => x.toLowerCase())))}.`},
  {p: `The records. ${Count} public collections, on Zenodo and GitHub, each read in full and checked against the sha256 its author lists: ${listed(bySource.map(([who, n]) => `${format(n)} from ${who}`))}. Of their ${format(total)} files, ${format(codes.length)} have a distance of 5 or 7, or of 9 in version 1.1.0 of Turgut's. ${format(reused.length)} files of version 1.1.0 have the same bytes as files of version 1.0.0 and keep their verdicts, so ${format(counted.length)} codes are counted once each. The other ${format(leftOut)} have an even distance, which this checker cannot show, or a distance of 9 or more (of 11 or more in version 1.1.0), whose certificates would run to hundreds of gigabytes.`},
  {h2: "What we found", id: "result"},
  {p: `${format(passed.length)} of ${format(run.length)} pass: ${format(withD(5))} with distance 5, ${format(withD(7))} with distance 7 and ${format(withD(9))} with distance 9, from ${format(smallest)} to ${format(largest)} qubits. ${failed.length ? `${format(failed.length)} failed.` : "None failed."} ${notRun.length ? `${format(notRun.length)} of distance 9 were not run: each certificate, about ${size(Math.min(...estimates))} to ${size(Math.max(...estimates))}, is larger than the ${format(records.budget_gb)} GB of free disk the run had.` : ""}`.trim()},
  {p: `The certificates came to ${size(bytes)} in all. They were streamed into the checker and hashed, never stored. The largest, of distance 9, was ${size(biggest(9))}. Every row records the certificate's sha256 and the checker's, ${checkers.length === 1 ? "the same checker for all" : `${checkers.length} checkers`}. ${format(listedHashes)} of ${format(codes.length)} files have the sha256 their author lists.`},
  table,
  {p: "The table shows the first 16 hex digits of each file's sha256. The full hashes, the certificate hashes and the run times are in the data file."},
  {links: [["Data: distance/records.json", "/distance/records.json"], ["The brute force comparison", "/distance/differential.json"], ["The refused proofs", "/distance/refusals.json"]]},
  {h2: "The exact distance", id: "exact"},
  {p: "A pass gives a lower bound. To show the distance is no more, one logical operator of weight d is enough: an error that every check misses and that is not a product of the checks, so it changes the encoded state."},
  {p: "The witness checker. A second Linux program, of about 27 KB, reads the same header and qubit lines as the certificate, then three more things: a Pauli P, a Pauli Q, and the checks written out. It checks that the checks commute with one another, that P and Q commute with every check and not with each other, and that P has weight at most 2t + 1. Lean has proved that when these bytes print 1, P is a logical operator: every product of checks commutes with Q, and P does not, so P is not one of them. With a pass from the first checker on the same rows, a third theorem, exact_distance, makes the distance exactly 2t + 1. The proof uses only Lean's three usual axioms."},
  {p: `What we found. A search found a P of weight exactly d for ${exactCodes.length === witnesses.length ? `all ${format(witnesses.length)} codes` : `${format(exactCodes.length)} of ${format(witnesses.length)} codes`}, and the witness checker printed 1 for each, in under ${Math.ceil(slowest)} seconds. So for ${format(exactCodes.length)} codes the distance is exactly the published one: ${format(exactWithD(5))} of distance 5, ${format(exactWithD(7))} of distance 7 and ${format(exactWithD(9))} of distance 9. ${noWitness.length ? `${format(noWitness.length)} have no witness yet.` : "No code was left without a witness."} The search is not trusted; the checker checks what it finds. Distcert also certifies exact distances, for CSS codes and at far larger sizes, up to 5,278 qubits; its checker is not formally proved (see Earlier work).`},
  {p: `The same rows. The witness and the certificate start with the same header and qubit lines. For the ${format(rewritten)} codes of distance 5 the certificate was written again: each has the sha256 the recount recorded and starts with the witness's lines, byte for byte. For the ${format(exactWithD(7) + exactWithD(9))} of distance 7 and 9, whose certificates ran to ${size(biggest(7))}, both take those lines from the same function on the same rows.`},
  {p: `Tested. On ${format(witnessDifferential.cases)} cases from small random codes, the witness checker's verdict equals an independent check that shares no code with it, and each 1 comes with a logical operator that a brute force over every Pauli finds. Each of ${wBroken.length} broken witnesses of a [[62,33,7]] code gets 0. With Lean ${witnessRefusals.lean}, ${wRefused} of ${wBreaks.length} broken proofs are refused: ${listed(wBreaks.map((b) => b.what.replace(/\.$/, "").replace(/^./, (x) => x.toLowerCase())))}.`},
  exactTable,
  {p: "The table shows the first 16 hex digits of each witness's sha256. P and Q themselves, the sha256 of the shared lines and the run times are in the data file."},
  {links: [["Data: distance/exact.json", "/distance/exact.json"], ["The witness comparison", "/distance/witness_differential.json"], ["The refused witness proofs", "/distance/witness_refusals.json"]]},
  ...week.blocks,
  {h2: "What you still trust", id: "trusted"},
  {p: "The model of the x86 processor and of Linux, from Rattle, at a pinned commit. Lean's own kernel."},
  {p: "The reader: about 40 lines of Lean that say how the certificate's text becomes rows, and the short script that turns each author's file into rows. That the rows in each file are the published code."},
  {p: "The definition of distance. Lean states it: the least weight of a Pauli that commutes with every check and is not a product of checks, up to phases. That this is what distance means is the textbook definition, about 15 lines to read."},
  {p: "That the witness and the certificate share their first lines. For distance 5 they were compared byte for byte. For distance 7 and 9 both come from the same function on the same rows, and the certificates were not kept."},
  {h2: "What it does not cover", id: "limits"},
  {p: "Even distances. The certificate shows 2t + 1, so a distance of 6 can only be shown as 5. It is the pure distance, so a degenerate code cannot pass."},
  {p: `Most of distance 9. At t = 4 only the ${format(ninesRun.length)} codes of version 1.1.0 of Turgut's collection whose certificates fit the free disk were run, from ${format(Math.min(...ninesRun.map((c) => c.n)))} to ${format(Math.max(...ninesRun.map((c) => c.n)))} qubits. The other ${format(notRun.length)} would need up to ${size(Math.max(...estimates))} each, and distance 9 in the other collections was not tried.`},
  {p: "Distance 11 and above. At t = 5 the certificates grow past what one machine can stream in a day."},
  {p: `Codes of more than 256 qubits or rows, and claimed distances of 1 or 2. The week's recount above lists how many.`},
  {p: "How many logical qubits a code holds. k is read from the file's name; neither checker counts it."},
  {h2: "Check it yourself", id: "check"},
  {p: `On Linux with elan, Lean's installer, in a copy of [tock](${repo}). The first line builds the checker and has Lean check its proof. The second fetches the records and recounts them, with every certificate that fits the free disk. That takes hours.`},
  {command: "sh lean/proven/check.sh\npython3 lean/proven/Distance/recount.py --fresh --budget disk"},
  {h2: "Earlier work", id: "earlier"},
  {p: "This is not the first machine-checked code distance. In a search on December 30, 2026 we found [Lean-QEC](https://arxiv.org/abs/2605.16523) (May 2026), which proves distances in Lean through a verified translation to SAT, [QECCertificates](https://qcl-suat.github.io/en/news/qeccertificates-open-source.html) (October 2026), and [FFDist](https://github.com/Tencent-Hunyuan/Hyra-results/pull/20) (December 2026), whose Lean checkers are proved sound and compiled to native code. In all of them the proof is about Lean code, and the compiler that turns it into a program is trusted. On December 31 we also found [Distcert](https://arxiv.org/abs/2612.45820) (December 29, 2026), which gives certified upper and lower bounds on the distance of CSS codes, and so exact distances where they meet, on 169 codes of up to 5,278 qubits: each upper bound with an explicit logical operator, each lower bound with a branch-and-bound certificate that a separate checker verifies. That checker is a program, not a formal proof. Closest to this one is [a check of 376 IBM qLDPC distances](https://github.com/qiskit-community/qcode-discovery/issues/24) (December 9, 2026): each lower bound is a SAT instance whose LRAT proof is accepted by cake_lpr, a proof checker verified in HOL4 down to its CakeML machine code. There the verified machine code checks a generic proof, and that the SAT instance encodes the code is checked by controls, not proved. Here the machine code that is proved is the distance checker itself, reading the code's own rows. We found no other distance checker proved down to its machine code. That is what we searched, not proof that nothing else exists."},
  {p: "Others certify distances without a proof assistant, and reach far larger codes. [QEDist](https://arxiv.org/abs/2611.21709) (Lee, November 2026) is an exact tree search for stabilizer codes. [Cheng, Guo and Pan](https://arxiv.org/abs/2611.08247) (November 2026) certify codes of up to 31,200 qubits, and their audit of 26 recent papers found overestimated distances or upper bounds that are not tight in 10. [Hu and Zhang](https://arxiv.org/abs/2612.06857) (December 2026) have a language model design the search for each code, with its pruning rules proved in Lean. Ours is far smaller: 256 qubits and t of at most 7. What it adds is that the program that gives the verdict is itself the thing proved."},
  {h2: "Sources", id: "sources"},
  ...names.map((s): Block => ({p: `${sources[s].who}, [${sources[s].title}](${sources[s].record}), ${where(sources[s])}. Licensed ${sources[s].licence}.`})),
  {p: "Each collection is used under the [Creative Commons Attribution 4.0 licence](https://creativecommons.org/licenses/by/4.0/). The codes are the authors'. The recount and its records are ours, and we changed nothing in the codes."},
  {p: "The processor and Linux model is [Rattle](https://github.com/anthropics/rattle) by Anthropic, Apache 2.0, which its authors call a research preview."},
];
