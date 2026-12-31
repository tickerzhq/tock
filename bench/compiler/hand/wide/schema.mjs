// The form of every task's input and answer, and the plain text every language but tock reads and writes in the wide run (README.md here).
// One value a line: a whole number, a text, how many items a list or a map has and then the items, or 0 or 1 for a value that may be missing.
// A few lines of each language's harness read that, so no language's time to start, memory or size depends on a choice of JSON package.
import { FORMS } from "../tasks.mjs";
export const I = "int", S = "str", L = (list) => ({ list }), M = (map) => ({ map }), O = (opt) => ({ opt }), T = (...tuple) => ({ tuple }), R = (rec, fields) => ({ rec, fields });
const lot = R("Lot", { n: I, price: I }), cell = R("Cell", { r: I, c: I });
/** For a language with records: the types the programs of Rust and Go declare. */
export const TYPED = {
  parking: [R("In", { places: I, events: L(R("Event", { at: I, what: S, car: S })) }), R("Out", { earned: I, refused: I, inside: L(S) })],
  auction: [R("In", { reserve: I, bids: L(R("Bid", { who: S, amount: I })) }), O(R("Sale", { winner: S, pays: I }))],
  bowling: [L(I), L(I)],
  batches: [L(R("Move", { what: S, n: I, price: I })), R("Out", { profit: I, missed: I, left: L(lot) })],
  seats: [R("In", { seats: I, votes: M(I), bar: I }), L(R("Won", { name: S, seats: I }))],
  triage: [L(R("Patient", { name: S, arrives: I, urgency: I, needs: I })), L(R("Visit", { name: S, at: I }))],
  mastermind: [R("In", { colors: S, guesses: L(R("Guess", { letters: S, black: I, white: I })) }), R("Out", { left: I, first: O(S) })],
  knight: [R("In", { rows: L(S), start: cell, goal: cell }), I],
  chat: [L(R("Message", { at: I, who: S, text: S })), L(R("Block", { who: S, first: I, last: I, text: S, reply: O(S) }))],
  deck: [R("In", { cards: L(I), steps: L(S) }), L(I)],
  relay: [R("In", { links: L(R("Link", { a: S, b: S, minutes: I })), start: S, off: L(S) }), R("Out", { times: L(R("Reached", { name: S, at: I })), missed: L(S) })],
  budget: [R("In", { people: L(S), costs: L(R("Cost", { by: S, amount: I, shared: O(L(S)) })) }), L(R("Payment", { payer: S, payee: S, cents: I }))],
  coins: [R("In", { coins: M(I), pay: I }), O(L(R("Used", { value: I, count: I })))],
  loan: [R("In", { debt: I, percent: I, pay: I, extra: M(I) }), O(R("Plan", { years: I, interest: I, last: I }))],
};
/** For a language that takes decoded JSON as it is: the task's own lists and maps. */
export const PLAIN = {
  parking: [R("", { places: I, events: L(T(I, S, S)) }), R("", { earned: I, refused: I, inside: L(S) })],
  auction: [R("", { reserve: I, bids: L(T(S, I)) }), O(R("", { winner: S, pays: I }))],
  bowling: [L(I), L(I)],
  batches: [L(T(S, I, I)), R("", { profit: I, missed: I, left: L(T(I, I)) })],
  seats: [R("", { seats: I, votes: M(I), bar: I }), L(T(S, I))],
  triage: [L(T(S, I, I, I)), L(T(S, I))],
  mastermind: [R("", { colors: S, guesses: L(T(S, I, I)) }), R("", { left: I, first: O(S) })],
  knight: [R("", { rows: L(S), from: T(I, I), to: T(I, I) }), I],
  chat: [L(T(I, S, S)), L(R("", { who: S, from: I, to: I, text: S, reply: O(S) }))],
  deck: [R("", { cards: L(I), do: L(S) }), L(I)],
  relay: [R("", { links: L(T(S, S, I)), start: S, off: L(S) }), R("", { times: L(T(S, I)), missed: L(S) })],
  budget: [R("", { people: L(S), costs: L(R("", { by: S, amount: I, for: O(L(S)) })) }), L(T(S, S, I))],
  coins: [R("", { coins: M(I), pay: I }), O(L(T(I, I)))],
  loan: [R("", { debt: I, percent: I, pay: I, extra: M(I) }), O(R("", { years: I, interest: I, last: I }))],
};
/** A value as lines. A price that a spoiled batch does not have is 0, as in the typed form. */
export function lines(t, v, out = []) {
  if (t === I || t === S) out.push(String(v ?? 0));
  else if (t.list) { out.push(String(v.length)); for (const x of v) lines(t.list, x, out); }
  else if (t.map) { out.push(String(Object.keys(v).length)); for (const k in v) { out.push(k); lines(t.map, v[k], out); } }
  else if (t.opt) { out.push(v == null ? "0" : "1"); if (v != null) lines(t.opt, v, out); }
  else if (t.tuple) t.tuple.forEach((x, i) => lines(x, v[i], out));
  else for (const k in t.fields) lines(t.fields[k], v[k], out);
  return out;
}
/** Lines back into a value. `at` is where to read. */
export function value(t, ls, at = { i: 0 }) {
  if (at.i >= ls.length) throw new Error("the answer ends too soon");
  if (t === I) { const x = ls[at.i++]; if (!/^-?\d+$/.test(x)) throw new Error(`${x} is not a whole number`); return Number(x); }
  if (t === S) return ls[at.i++];
  if (t.list) return Array.from({ length: value(I, ls, at) }, () => value(t.list, ls, at));
  if (t.map) return Object.fromEntries(Array.from({ length: value(I, ls, at) }, () => [ls[at.i++], value(t.map, ls, at)]));
  if (t.opt) return ls[at.i++] === "0" ? null : value(t.opt, ls, at);
  if (t.tuple) return t.tuple.map((x) => value(x, ls, at));
  return Object.fromEntries(Object.entries(t.fields).map(([k, x]) => [k, value(x, ls, at)]));
}
/** The input in the form a language reads, and an answer of that language in the task's own form. */
export const given = (id, typed, x) => lines((typed ? TYPED : PLAIN)[id][0], typed && FORMS[id].typed ? FORMS[id].typed(x) : x);
export const plain = (id, typed, v) => (typed && FORMS[id].plain ? FORMS[id].plain(v) : v);
