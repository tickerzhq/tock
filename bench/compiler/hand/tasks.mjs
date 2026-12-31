// The 14 tasks of the README's table, from bench/loop/tasks.mjs: those every language had a right program for in the runs of 2026-12-25. Fixed before anything was timed.
// `typed` puts a task's lists of mixed values into records, which is how Rust, Go and Blood decode them. tock and TypeScript read the task's own JSON.
// `plain` puts a typed answer back into the task's form, to compare it. Neither is ever timed.
import FRESH from "../../loop/tasks.mjs";
const pairs = (...ks) => (x) => ks.map((k) => x[k]);
export const FORMS = {
  parking: { typed: (x) => ({ places: x.places, events: x.events.map(([at, what, car]) => ({ at, what, car })) }) },
  auction: { typed: (x) => ({ reserve: x.reserve, bids: x.bids.map(([who, amount]) => ({ who, amount })) }) },
  bowling: {},
  batches: { typed: (x) => x.map(([what, n, price = 0]) => ({ what, n, price })), plain: (o) => ({ ...o, left: o.left.map(pairs("n", "price")) }) },
  seats: { plain: (o) => o.map(pairs("name", "seats")) },
  triage: { typed: (x) => x.map(([name, arrives, urgency, needs]) => ({ name, arrives, urgency, needs })), plain: (o) => o.map(pairs("name", "at")) },
  mastermind: { typed: (x) => ({ colors: x.colors, guesses: x.guesses.map(([letters, black, white]) => ({ letters, black, white })) }) },
  knight: { typed: (x) => ({ rows: x.rows, start: { r: x.from[0], c: x.from[1] }, goal: { r: x.to[0], c: x.to[1] } }) },
  chat: { typed: (x) => x.map(([at, who, text]) => ({ at, who, text })), plain: (o) => o.map(({ who, first, last, text, reply }) => ({ who, from: first, to: last, text, reply: reply ?? null })) },
  deck: { typed: (x) => ({ cards: x.cards, steps: x.do }), plain: (o) => o ?? [] /* An empty slice of Go may print as null. */ },
  relay: { typed: (x) => ({ links: x.links.map(([a, b, minutes]) => ({ a, b, minutes })), start: x.start, off: x.off }), plain: (o) => ({ times: o.times.map(pairs("name", "at")), missed: o.missed }) },
  budget: { typed: (x) => ({ people: x.people, costs: x.costs.map((c) => ({ by: c.by, amount: c.amount, shared: c.for })) }), plain: (o) => o.map(pairs("payer", "payee", "cents")) },
  coins: { plain: (o) => o && o.map(pairs("value", "count")) },
  loan: {},
};
export const TASKS = Object.keys(FORMS).map((id) => FRESH.find((t) => t.id === id));
/** Blood's `black_box` takes a number or a bool only, so its harness is told which parts of an answer to pass through it. */
export const KEEP = { parking: ["earned", "refused", "inside.len()"], bowling: ["len()"], batches: ["profit", "missed", "left.len()"], seats: ["len()"], triage: ["len()"], mastermind: ["left", "first.is_some()"], knight: [""], chat: ["len()"], deck: ["len()"], relay: ["times.len()", "missed.len()"], budget: ["len()"], auction: ["is_some()"], coins: ["is_some()"], loan: ["is_some()"] };
