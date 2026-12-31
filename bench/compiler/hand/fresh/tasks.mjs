// Ten small programs of other kinds than the 14 tasks one folder up, to see whether a change to the compiler helps programs it was not made with. They were written, in tock
// and in C with the same algorithm, on 2026-12-29 before the change they were first used for was begun, and before anyone looked at the code they compile to.
// `form` is what a harness reads and writes (wide/schema.mjs), `typed` puts an input into records and `plain` an answer back, `make` draws one input.
import { I, L, R, S } from "../wide/schema.mjs";
const dice = (seed) => { let a = seed; const next = () => { a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; const int = (lo, hi) => lo + Math.floor(next() * (hi - lo + 1)); return { int, one: (xs) => xs[int(0, xs.length - 1)], many: (n, f) => Array.from({ length: n }, f) }; };
const word = (d, n, letters) => d.many(n, () => d.one([...letters])).join("");
export const TASKS = [
  { id: "sieve", form: [I, L(I)], make: (d) => d.int(2, 150), edge: [0, 1, 2, 4] },
  { id: "life", form: [R("In", { rows: L(S), steps: I }), R("Out", { alive: I, changes: I })], make: (d) => { const w = d.int(3, 9); return { rows: d.many(d.int(3, 8), () => word(d, w, "#..")), steps: d.int(1, 4) }; }, edge: [{ rows: ["#"], steps: 2 }, { rows: ["##", "##"], steps: 0 }] },
  { id: "matrix", form: [R("In", { n: I, m: I, power: I, cells: L(I) }), L(I)], make: (d) => { const n = d.int(2, 4), m = d.int(2, 1009); return { n, m, power: d.int(1, 60), cells: d.many(n * n, () => d.int(0, m - 1)) }; }, edge: [{ n: 1, m: 7, power: 0, cells: [3] }, { n: 2, m: 1000000, power: 9, cells: [999999, 1, 0, 999999] }] },
  { id: "edit", form: [R("In", { a: S, b: S }), I], make: (d) => ({ a: word(d, d.int(1, 14), "abcd"), b: word(d, d.int(1, 14), "abcd") }), edge: [{ a: "a", b: "a" }, { a: "abc", b: "xyzxyzxyz" }] },
  { id: "knapsack", form: [R("In", { room: I, things: L(R("Thing", { weight: I, value: I })) }), I], typed: (x) => ({ ...x, things: x.things.map(([weight, value]) => ({ weight, value })) }), make: (d) => ({ room: d.int(5, 60), things: d.many(d.int(1, 9), () => [d.int(1, 25), d.int(1, 99)]) }), edge: [{ room: 0, things: [[1, 1]] }, { room: 9, things: [] }, { room: 4, things: [[5, 100]] }] },
  { id: "runs", form: [S, S], make: (d) => d.many(d.int(1, 9), () => d.one([..."abcxyz"]).repeat(d.one([1, 1, 2, 3, 12]))).join(""), edge: ["a", "aa", "ab"] },
  { id: "words", form: [R("In", { text: S, least: I }), L(R("Count", { word: S, n: I }))], plain: (o) => o.map((x) => [x.word, x.n]), make: (d) => ({ text: d.many(d.int(1, 25), () => d.one(["the", "a", "tock", "bell", "number", "publication", "of", "and", "sunflower", "road"])).join(" "), least: d.int(1, 4) }), edge: [{ text: "a", least: 2 }, { text: "b a b a", least: 1 }] },
  { id: "queens", form: [I, I], make: (d) => d.int(1, 6), edge: [1, 2] },
  { id: "brackets", form: [S, R("Out", { bad: I, deepest: I })], make: (d) => { const go = (n) => (n < 1 ? "" : d.one([() => `(${go(n - 1)})`, () => `[${go(n - 1)}]`, () => `{${go(n - 1)}}x`, () => go(n / 2) + go(n / 2)])()); const s = go(8) + "ab"; return d.int(0, 2) ? s : s.slice(0, d.int(1, s.length)) + d.one([")", "]", "("]); }, edge: ["a", "(", ")", "([)]"] },
  { id: "collatz", form: [R("In", { from: I, to: I }), R("Out", { start: I, steps: I })], make: (d) => { const from = d.int(1, 400); return { from, to: from + d.int(0, 12) }; }, edge: [{ from: 1, to: 1 }, { from: 27, to: 27 }] },
];
/** Forty inputs of a task, always the same, and its edges. */
export const inputs = (t) => { const d = dice([...t.id].reduce((h, c) => Math.imul(h ^ c.charCodeAt(0), 16777619), 2166136261)); return [...Array.from({ length: 40 }, () => t.make(d)), ...t.edge]; };
