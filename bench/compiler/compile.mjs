// Compiles a tock program to Rust. The parser is the interpreter's own, so both read a program the same way.
//   rust(interpreterSource, program) gives the Rust source of a program on rt.rs. It throws when the program does not parse.
// Every value in the generated code is of one of three forms: a boxed `V`, or an `i64` or a `bool` where types.mjs proves that it is always one.
// The input's kinds cannot be known here. Where the program does arithmetic on a value of the input, the code guesses that it is a number, looks once, and goes on
// with the bare number. In the same way it guesses that a text held against another in a loop lies in its word. A wrong guess drops the run and starts it again in a copy
// of the program that guesses less, and at last in one that guesses nothing.
// Steps are counted as the interpreter counts them, but added up beforehand for each stretch of code that always runs whole.
import { BOO, DSC, FUN, LET, LST, MAP, MISS, NEAR, NUL, NUM, OPEN, STEPS, TOP, TXT, Shape, Types, inside, isText, number, open, passesOf, type } from "./types.mjs";
const parsers = new Map();
/** The parser inside an interpreter's source, run in a context of its own. */
export function parserOf(source, vm) {
  if (!parsers.has(source)) { const c = vm.createContext(Object.create(null), { codeGeneration: { strings: false, wasm: false } }); vm.runInContext(source, c, { timeout: 4000 }); parsers.set(source, (p) => { c.__p = p; return JSON.parse(vm.runInContext("JSON.stringify(parse(__p), (k, v) => (k === 'v' && typeof v === 'number' && !Number.isSafeInteger(v) ? { big: String(v) } : v))", c, { timeout: 4000 })); }); }
  return parsers.get(source);
}
const NAT = "len push pop shift insert remove keys values entries has get str int kind isdigit isalpha isalnum isupper islower isspace ord chr split tokens join chars slice replace upper lower trim starts ends find count sum min max abs range grid map filter reduce any all unique enumerate zip reverse sort desc group repeat pad padr copy days ymd date weekday monthdays leap minutes clock".split(" ");
const NEEDS = { push: 2, insert: 3, remove: 2, has: 2, get: 2, replace: 3, starts: 2, ends: 2, find: 2, count: 2, min: 0, max: 0, grid: 2, map: 2, filter: 2, reduce: 2, zip: 2, group: 2, repeat: 2, pad: 2, padr: 2, monthdays: 2 };
/** Built-ins written as a call of their own in Rust, by how many values that call takes. The others get all their values in one slice and read what they need. */
const TAKES = { len: 1, push: 2, has: 2 };
const ALIAS = { append: "push", contains: "has", includes: "has", indexOf: "find", startswith: "starts", endswith: "ends", items: "entries" };
const nativeOf = (n) => { const m = Object.hasOwn(ALIAS, n) ? ALIAS[n] : n; return NAT.includes(m) ? m : null; };
const BIN = { "+": "add", "-": "sub", "*": "mul", "/": "div", "%": "rem" }, TEST = { "<": "lt", "<=": "le", ">": "gt", ">=": "ge" };
const CHANGES = new Set(["remove", "pop", "shift", "insert", "sort", "reverse"]);
/** Built-ins that make no list and no map. */
const PLAIN = new Set("len push pop shift insert remove has get str int kind isdigit isalpha isalnum isupper islower isspace ord chr upper lower trim replace join starts ends find count sum min max abs any all desc pad padr weekday monthdays leap minutes clock".split(" "));
/** Built-ins that call a function they are given. */
const CALLS = new Set(["map", "filter", "sort", "reduce", "any", "all", "sum", "min", "max", "group", "count", "find"]);
const names = (p) => (p.xs ? p.xs.flatMap(names) : [p.n]), isNeg = (e) => e.k === "neg" && e.a.k === "lit" && typeof e.a.v === "number";

/** What the last program compiled came to: how many names and places were proven, guessed or left boxed. For the README, not for the program. */
export const report = { names: 0, numbers: 0, bools: 0, lists: 0, boxed: 0, guesses: 0 };

/** `steps` is how many a run may take: what is known of how far numbers go holds for no more than that. */
export function rust(ast, { guess = true, steps: allowed = STEPS } = {}) {
  let id = 0, loops = 0; const fresh = (s = "t") => `${s}${++id}`, out = [];
  /** Whether the program itself writes a number out that is not whole: then nothing is known of how far numbers go. */
  const far = JSON.stringify([ast.mains, ast.globals]).includes('{"big":'), plainly = (w) => { const m = new Map(); return w.code.replace(/\b[A-Za-z_]*\d+\w*/g, (x) => (/^\d/.test(x) ? x : m.get(x) ?? (m.set(x, `x${m.size}`), `x${m.size}`))); };
  const mains = ast.mains.map((fns, m) => { const ways = []; for (const [level, tag] of guess ? [[2, ""], [1, "a"], [0, "b"]] : [[0, "b"]]) { const w = oneMain(fns, ast.globals, `${m}${tag}`, level); if (level === 1 && ways.length && plainly(ways[0]) === plainly(w)) ways.pop(); ways.push(w); if (!w.guesses && level < 2) break; }
    // Each way is a module of its own, so that rustc can make them into machine code side by side.
    out.push(...ways.map((w) => `mod ${w.name} { use super::*;\n${w.code}\npub const MAIN: fn(V) -> V = ${w.name}; }`), `static M${m}: One = One { ways: &[${ways.map((w) => `(${w.name}::MAIN, ${w.plain})`).join(", ")}], at: Count::new(0), near: ${ways[0].near}, fits: ${ways[0].fits ? `${ways[0].name}::${ways[0].fits}` : "any_input"} };`); return `&M${m}`; });
  const s = (x) => JSON.stringify(JSON.stringify(x)).replace(/[\u007f-\uffff]/g, (c) => c).replace(/\\u([0-9a-f]{4})/g, "\\u{$1}").replace(/\\b/g, "\\u{8}").replace(/\\f/g, "\\u{c}");
  return `use crate::rt::*;\n${out.join("\n")}\npub static PROGRAM: Program = Program { mains: &[${mains.join(", ")}], examples: &[${ast.mains.length > 1 ? ast.examples.map((x) => `(${s(x.given)}, ${s(x.answer)})`).join(", ") : ""}] };\n`;

  function oneMain(fns, globals, m, GUESS) {
    const near = GUESS === 2 && !far, has = (n) => Object.hasOwn(fns, n), fnName = (n) => `f${m}_${n}`;
    // ---- where names live. A frame is a function, one pass of a loop, or the top. `cell` names are shared with a function inside.
    const captured = new Set(), late = new Set(); // `late`: names that may be read before they have a value, which only a V can say
    // Lists written out that one name holds and that are only ever looked into, by that name or by a function it is given to: their items lie among the names of the function, and no list is made. `flats`: the name and how many items,
    // `taking`: names of functions that take such a list, `kept`: names that need a list after all, `writers`: where each name gets its value.
    let flatting = false; const flats = new Map(), taking = new Set(), kept = new Set(), writers = new Map(), keep = (key) => { flats.delete(key); taking.delete(key); if (!kept.has(key)) { kept.add(key); T.changed = true; } };
    const share = (key) => { if (!captured.has(key)) { captured.add(key); T.changed = true; } };
    let emit, T, guesses = 0, words = 0;
    // The shape of the input (types.mjs): what it was seen to be used as, which the first copy of a program has its input held against before it runs, and then counts on.
    const shaped = near && fns.main.args.length <= 1, seen = shaped ? new Shape() : null; let given = null;
    // What is asked of names and expressions, learned in one round and used in the next: a number (n), a number in some branch only (w), something to look into (c), or a list (l). `t` are names and expressions
    // held against another value in a loop further in than the place they get theirs, which is quick when they surely lie in one word. `p` are expressions put where the program later wants a number. `wary` names are held against null.
    let asked = { n: new Set(), w: new Set(), c: new Set(), l: new Set(), p: new Set(), t: new Set() }, wary = new Set(); const learned = { n: new Set(), w: new Set(), c: new Set(), l: new Set(), p: new Set(), t: new Set(), wary: new Set() };
    // How many branches deep a name gets its value and an expression stands: a use in a branch says nothing of the other ways through, where the input may well hold null.
    const nests = new Map(); /* how many loops stand around the place where a name last got a value, at least */ const defined = new Map(), define = (v, c) => { const d = c?.deep ?? 0; nests.set(v.key, Math.max(nests.get(v.key) ?? 0, c?.nest ?? 0)); if (!(defined.get(v.key) <= d)) defined.set(v.key, d); }, deeper = (c, f) => { c.deep = (c.deep ?? 0) + 1; const x = f(); c.deep--; return x; };
    const certain = (h, c) => h.f.writer === c.w && (c.deep ?? 0) <= (defined.get(h.v.key) ?? 0) || h.f.kind === "top";
    const owners = new Map(), spans = new Map(); // names by what they are called in Rust, and those of loops over a few numbers written out: from, to
    let flows = []; // what is put into the lists the program makes: [expression, its place in the program, region, place in the list]
    const frame = (kind, up, ns, key) => ({ kind, up, key, vars: new Map(ns.map((n) => { const v = { n, top: kind === "top", key: `${key}/${n}`, id: `v${++id}_${n}` }; owners.set(v.id, v); return [n, v]; })) });
    /** Names a function body may give a value to in the function itself. */
    function declared(body, loops = []) {
      const ns = new Set(), go = (b, inner) => { for (const x of b) {
        if (x.k === "let") for (const n of names(x.p)) { if (!inner.includes(n)) ns.add(n); }
        else if (x.k === "set") { const t = (e) => { if (e.k === "list") e.xs.forEach(t); else base(e); }, base = (e) => { if (e.k === "var") { if (!inner.includes(e.n)) ns.add(e.n); } else if (e.k === "at") base(e.a); }; t(x.to); }
        else if (x.k === "if") { go(x.a, inner); go(x.b, inner); } else if (x.k === "while") go(x.b, inner);
        else if (x.k === "for") go(x.b, [...inner, ...names(x.p), ...(x.at ? [x.at] : [])]);
        exprs(x, (e) => { if (e.k === "call" && e.xs[0]?.k === "at") { let a = e.xs[0]; while (a.k === "at") a = a.a; if (a.k === "var" && !inner.includes(a.n)) ns.add(a.n); } });
      } }; go(body, loops); return [...ns];
    }
    /** Every expression of a statement itself, not of the statements or functions in it. */
    function exprs(x, f) { const go = (e) => { if (!e || typeof e !== "object") return; if (Array.isArray(e)) return e.forEach(go); if (e.k === "lam") return; if (e.k) f(e); for (const [k, v] of Object.entries(e)) if (k !== "k" && k !== "p" && k !== "v") go(v); }; for (const k of ["e", "c", "to"]) go(x[k]); }
    /** Every name that is ever a variable: a call through one of these may be of any function. */
    const variables = new Set(), walk = (o) => { if (!o || typeof o !== "object") return; if (Array.isArray(o)) return o.forEach(walk); if (o.p) names(o.p).forEach((n) => variables.add(n)); if (o.k === "for" && o.at) variables.add(o.at); if (o.k === "set") { const t = (e) => { if (e.k === "var") variables.add(e.n); else if (e.k === "list") e.xs.forEach(t); }; t(o.to); } if (o.args && Array.isArray(o.args)) o.args.flatMap(names).forEach((n) => variables.add(n)); Object.values(o).forEach(walk); };
    walk(globals); walk(Object.values(fns));
    // Every function the program holds as a value: written in place, or a name used without calling it. An input holds none, so whatever a name, a parameter or a list item gives to a built-in is one of these.
    const values = [], gather = (o) => { if (!o || typeof o !== "object") return; if (Array.isArray(o)) return o.forEach(gather); if (o.k === "lam") values.push(Object.values(o)); if (o.k === "var" && (has(o.n) || CHANGES.has(nativeOf(o.n)))) values.push(has(o.n) ? fns[o.n].body : null); Object.values(o).forEach(gather); };
    gather(globals); gather(Object.values(fns));
    /** Whether nothing under a statement list, or in a function it calls, could change what a loop goes over. `held` asks it of a function kept as a value: what that calls by a name, or gives to a built-in, is itself such a function
     * and is asked by itself. A loop goes on undisturbed when its list only gets longer. `places` asks whether nothing can come to be at any place either. `over` may also be all the lists and maps that must stay as they are (`all`). */
    function quiet(b, over, places = false, seen = new Set(), held = false) {
      // A change is known by the region it was seen to reach. If the loop goes over another one, it goes on undisturbed.
      const reach = (t) => t.all ?? [t.l && T.find(t.l), t.m && T.find(t.m), ...(t.k & OPEN ? [T.anyList, T.anyMap] : [])].filter(Boolean), apart = (o) => { const t = T.cell(o), mine = reach(over); return over.k !== 0 && !reach(t).some((r) => mine.includes(r)); }; // a place never seen to be written reaches nothing
      let ok = true; const go = (o) => {
        if (!ok || !o || typeof o !== "object") return; if (Array.isArray(o)) return o.forEach(go);
        if (o.k === "set") { const t = (e) => { if (e.k === "at") { if (!apart(e)) ok = false; for (let a = e.a; a.k === "at"; a = a.a) if (!apart(a)) ok = false; } else if (e.k === "list") e.xs.forEach(t); }; t(o.to); }
        if (held && o.k === "lam") return;
        if (!held && o.k === "var" && has(o.n)) ok = false; // A function given to a built-in is called from there. One written in place is looked into here.
        if (o.k === "call") {
          const n = nativeOf(o.f);
          if (!held && variables.has(o.f)) ok = false;
          else if (has(o.f)) { if (!seen.has(o.f)) { seen.add(o.f); if (!quiet(fns[o.f].body, over, places, seen, held)) ok = false; } }
          else if (!n) { if (!held) ok = false; }
          else if (CHANGES.has(n) && !apart(o)) ok = false;
          else if (n === "push") { if (places && !apart(o)) ok = false; for (let a = o.xs[0]; a?.k === "at"; a = a.a) if (!apart(a)) ok = false; }
          // A function that is not written in this call may be any the program holds. A built-in among them reaches only what is given away, and that is among the values of any kind.
          else if (!held && T.handed.has(o)) { const all = new Set(), away = reach(over).some((r) => r.any); if (values.some((v) => (v ? !quiet(v, over, places, all, true) : away))) ok = false; }
        }
        for (const v of Object.values(o)) if (typeof v === "object") go(v);
      }; go(b); return ok;
    }

    /** Whether a list written out holds only what is written out too, and nothing in the program could ever change it or a list in it: one is then enough for all runs. */
    const same = (e) => e.k === "lit" || isNeg(e) || e.k === "list" && e.xs.length > 0 && e.xs.every(same), room = (e) => (e.k === "list" ? 16 + 8 * (e.xs.length + e.xs.length % 2) + e.xs.reduce((n, x) => n + room(x), 0) : 0);
    let parted = false; // whether the expression being written is part of such a list
    function lasts(e, t) {
      if (!same(e) || t.k !== LST) return false; const all = new Set(), into = (y) => { if (y.l && !all.has(y = T.find(y.l))) { all.add(y); [...y.f.values(), y.r].forEach(into); } }; into(t);
      return ![...all].some((r) => r.any || r.moves) && quiet([globals, ...Object.values(fns).map((f) => f.body)], { k: LST, all: [...all] }, true);
    }
    /** What a loop goes over when that is a list of numbers written out in the program that nothing changes, or a list of such lists of which it takes the first few: what kind of table that is, the table, and what the loop costs beside its passes. */
    function written(e, t, c, p) {
      if (!flatting) return null; if (e.k === "var") { const hs = homes(e.n, c.fr, c.sure), ws = hs.length === 1 && writers.get(hs[0].v.key); e = ws && ws.size === 1 && [...ws][0]; } if (!e || e.k !== "list" || e.xs.length > 64 || !lasts(e, t)) return null;
      const one = (x) => (isNeg(x) ? `V::Num(-${x.a.v})` : x.k === "lit" && typeof x.v === "number" ? `V::Num(${x.v})` : null), n = p.xs?.length, all = e.xs.map((x) => (!n ? one(x) : x.k === "list" && x.xs.length >= n ? x.xs.slice(0, n).map(one) : null));
      return all.every((x) => (n ? x?.every(Boolean) : x)) ? [n ? `[[V; ${n}]; ${all.length}]` : `[V; ${all.length}]`, `[${all.map((x) => (n ? `[${x.join(", ")}]` : x)).join(", ")}]`, all.length >> 3] : null;
    }
    /** Whether something under this makes lists or maps, in a function it calls too. Going over a range makes none. */
    function makes(o, seen = new Set()) {
      if (!o || typeof o !== "object") return false; if (Array.isArray(o)) return o.some((x) => makes(x, seen)); if (["list", "map", "lam"].includes(o.k)) return true;
      if (o.k === "for" && o.e.k === "call" && !has(o.e.f) && nativeOf(o.e.f) === "range") return makes(o.e.xs, seen) || makes(o.b, seen);
      if (o.k === "call") { if (has(o.f)) { if (!seen.has(o.f)) { seen.add(o.f); if (makes(fns[o.f].body, seen)) return true; } } else if (!PLAIN.has(nativeOf(o.f))) return true; }
      return Object.values(o).some((x) => makes(x, seen));
    }
    /** Whether all that is made while this call runs, its values too, is of no more use once it has answered: the answer is no more than a word, and nothing from before the call is written to, so nothing there can lead to it. */
    function passing(e, t, c) {
      if (!t.k || t.k & ~(NUM | BOO | NUL | MISS) || !makes(e)) return false;
      let top = c.fr; while (top.up) top = top.up;
      // No name from outside is given a value: neither one of the whole program nor, by a function written in here, one of the function around it.
      const done = new Set(), sets = (o, bad) => { if (!o || typeof o !== "object") return false; if (Array.isArray(o)) return o.some((x) => sets(x, bad)); if (o.k === "set") { const at = (y) => (y.k === "var" ? bad || top.vars.has(y.n) : y.k === "list" && y.xs.some(at)); if (at(o.to)) return true; } if (o.k === "call" && has(o.f) && !done.has(o.f)) { done.add(o.f); if (sets(fns[o.f].body, false)) return true; } return Object.values(o).some((x) => sets(x, bad)); };
      if (sets(e, true)) return false;
      const all = [...top.vars.values()], look = (o) => { if (!o || typeof o !== "object") return; if (Array.isArray(o)) return o.forEach(look); if (o.k === "var") homes(o.n, c.fr, c.sure).forEach((h) => all.push(h.v)); Object.values(o).forEach(look); }; look(e);
      const over = new Set(), add = (g) => { if (!g || over.has(g = T.find(g))) return; over.add(g); [...g.f.values(), g.r].forEach(into); }, into = (y) => { add(y.l); add(y.m); if (y.k & OPEN) { add(T.anyList); add(T.anyMap); } }; new Set(all).forEach((v) => into(T.read(cellOf(v))));
      return quiet([e], { k: LST | MAP, all: [...over] }, true);
    }

    /** One Rust function being written: its frames, what it needs from outside, and the steps of the stretch being written. */
    function writer(up, isTop) {
      const w = { up, env: new Map(), cost: 0, isTop };
      /** Rust for the place of a variable, from this function. */
      w.place = (v, fr) => {
        if (fr.kind === "top") return `G${m}_${v.n}`;
        if (fr.writer === w) return captured.has(v.key) ? `*${v.id}` : v.id;
        share(v.key); return `*${w.outer(v, fr)}`;
      };
      /** Rust for the pointer to a variable of a function further out. */
      w.outer = (v, fr) => { if (fr.writer === w) { share(v.key); return v.id; } if (!w.env.has(v.key)) w.env.set(v.key, { i: w.env.size, v, fr }); return `(*env.add(${w.env.get(v.key).i}))`; };
      return w;
    }
    const seg = (w, f) => { const was = w.cost; w.cost = 0; const s = f(), c = w.cost; w.cost = was; return [s, c]; };
    const paid = (w, f) => { const [s, c] = seg(w, f); return c ? `{ w += ${c}; ${s} }` : s; };

    // ---- values: `s` is Rust, `r` its form ("v" a V, "n" an i64, "b" a bool), `t` its type
    const val = (s, t, r = "v") => ({ s, t, r }), num = (s, t) => val(s, t, "n"), bool = (s) => val(s, type(BOO), "b");
    const V0 = (x) => (x.r === "l" && x.flat && keep(x.flat), x.r === "n" ? `V::Num(${x.s})` : x.r === "b" ? `V::Bool(${x.s})` : x.r === "l" ? `${x.s}.v` : x.s);
    /** Whether the items of this list come right after it: it was made with all its room at once, and gets no longer. */
    const V = (x) => (T.widen(x.t), V0(x));
    const close = (t) => steady(t) && !T.find(t.l).loose;
    /** For what takes a list in any form. */
    const L0 = (x) => (x.r === "l" ? x.s : close(x.t) ? `close(${V0(x)})` : V0(x)), L = (x) => (T.widen(x.t), L0(x));
    /** A list that keeps its length, holds nothing but true and false, and is seen by nothing but the few operations that know it: a byte an item. Whatever else is given one, by way of `V` or `L`, makes them all words again. */
    const slim = (t) => { if (!T.slims || t.k !== LST) return false; const g = T.find(t.l); return !g.wide && !g.moves && !g.loose && T.all(g).k === BOO; };
    /** Whether the lists of this type keep the length they are made with. A write that would make one longer is then taken for a wrong guess. */
    const steady = (t) => near && t.k === LST && !T.find(t.l).moves;
    /** As a bare number. Only for what is surely a number, or null where null counts as 0: a null holds 0. */
    const N = (x) => (x.r === "n" ? x.s : `(${V(x)}).n()`), B = (x) => (x.r === "b" ? x.s : `(${V(x)}).b()`);
    const isNum = (x) => x.t.k === NUM || x.t.k === 0, asZero = (x) => (x.t.k & ~(NUM | NUL | MISS)) === 0, goes = ({ mag, base, adds }) => ({ mag, base, adds }), firm = (x) => GUESS && x.t.hard && x.t.k === (NUM | MISS), mayBe = (x) => GUESS && x.t.k !== 0 && (x.t.k & ~(NUM | MISS | OPEN)) === 0;
    /** As a number, proven or guessed, or null if it is neither. */
    const wants = (x) => x.from?.forEach((q) => { q.want = true; });
    const guessed = (x) => { if (isNum(x)) return x; if (!mayBe(x)) return null; guesses++; T.note(x.t, "n"); wants(x); return num(x.sure ?? `a_number(${V(x)})`, { ...number(x.t.mag, x.t.neg, false), ...goes(x.t) }); };
    const asNumber = (x) => (asZero(x) ? num(N(x), { ...x.t, k: NUM, l: null, m: null }) : guessed(x));
    const shape = (t) => (t.k === NUM ? "n" : t.k === BOO ? "b" : "v"), put = (x, r) => (r === "n" ? N(x) : r === "b" ? B(x) : r === "l" ? (x.r === "l" ? x.s : close(x.t) ? `view_close(${V0(x)})` : `view(${V0(x)})`) : V0(x)), RUST = { n: "i64", b: "bool", v: "V", l: "L" };
    const cellOf = (v) => T.cell(v.key), shapeOf = (v) => (v.top || captured.has(v.key) || late.has(v.key) ? "v" : steady(T.read(cellOf(v))) ? "l" : shape(cellOf(v))), taken = (v) => { const r = shapeOf(v); return r === "l" && !taking.has(v.key) ? "v" : r; };
    const whole = (v) => { if (flats.has(v.key) || taking.has(v.key)) keep(v.key); }, flatOf = (v) => ((flats.has(v.key) || taking.has(v.key)) && shapeOf(v) === "l" ? v.key : undefined);
    /** As a list, if it is some value of the input. */
    const listed = (x) => { if (!GUESS || !(x.t.k & OPEN) || x.t.k & ~(OPEN | MISS | LST)) return x; guesses++; T.note(x.t, "l"); return val(`a_list(${V(x)})`, type(LST, { l: T.anyList, path: x.t.path })); };
    /** As a value that lies in its word, if it is some value of the input or a text. */
    const worded = (x) => { if (GUESS < 2 || T.mixed || !(x.t.k & (OPEN | TXT & ~LET)) || x.t.k & (LST | MAP | FUN | DSC)) return x; guesses++; words++; T.note(x.t, "w"); return val(`a_word(${V(x)})`, x.t.k & OPEN ? type(NUL | BOO | NUM | LET | MISS, { ...goes(x.t), neg: true }) : { ...x.t, k: x.t.k & ~(TXT & ~LET) }); };
    /** The Rust for a value given to a name, whose type then covers it. */
    function give(v, x, as) {
      const k = x.t.k; if (as === undefined) { if (x.flat) keep(x.flat); if (!flatting) { if (!writers.has(v.key)) writers.set(v.key, new Set()); writers.get(v.key).add(x.lit ?? null); } }
      if (asked.n.has(v.key)) wants(x);
      if (asked.n.has(v.key) && !wary.has(v.key) && k !== NUM && mayBe(x)) x = guessed(x);
      else if (GUESS && asked.w.has(v.key) && k & OPEN && mayBe(x)) { guesses++; T.note(x.t, "x"); x = val(`number_or_null(${V(x)})`, type(NUM | MISS | NUL, { ...goes(x.t), neg: true })); }
      else if (GUESS && asked.c.has(v.key) && !wary.has(v.key) && k & MISS && (k & ~(LST | MAP | MISS)) === 0 && k & (LST | MAP)) { guesses++; x = val(`there(${V(x)})`, { ...x.t, k: k & ~MISS }); }
      else if (asked.l.has(v.key) && !wary.has(v.key)) x = listed(x);
      if (asked.t.has(v.key)) x = worded(x);
      T.join(cellOf(v), x.t); return put(x, as ?? shapeOf(v));
    }
    const slowly = (v) => { if (!late.has(v.key)) { late.add(v.key); T.changed = true; } };
    /** Learns that an expression is used as a number (n) or looked into (c), so that the next round can guess it where it is made. */
    function ask(e, c, what = "n") {
      learned[what].add(e);
      if (e.k === "var") for (const h of homes(e.n, c.fr, c.sure)) { if (certain(h, c)) learned[what].add(h.v.key); else if (what === "n") learned.w.add(h.v.key); else if (what === "t") learned.t.add(h.v.key); }
      else if (what === "n" && e.k === "bin" && e.op === "+") { ask(e.a, c); ask(e.b, c); } else if (what === "n" && e.k === "cond") { ask(e.a, c); ask(e.b, c); } else if (what === "n" && e.k === "bin" && e.op === "??") { learned.n.add(e.a); ask(e.b, c); }
      else if (what === "n" && e.k === "call" && !has(e.f) && ["min", "max"].includes(nativeOf(e.f)) && e.xs.length === 2) e.xs.forEach((y) => ask(y, c));
    }
    const beware = (e, c) => { if (e.k === "var") for (const h of homes(e.n, c.fr, c.sure)) learned.wary.add(h.v.key); };

    /** The frames a name may be found in, from inside out, up to the first where it surely has a value. */
    function homes(n, fr, sure) { const xs = []; for (let f = fr; f; f = f.up) { const v = f.vars.get(n); if (!v) continue; const set = f.kind === "for" || v.arg || sure.has(v.key); xs.push({ v, f, set }); if (set) break; } return xs; }
    /** A name's value from the places it may be in, or `last` when none of them has one. */
    function found(hs, c, last) {
      if (hs[0]?.set) return { ...val(c.w.place(hs[0].v, hs[0].f), T.read(cellOf(hs[0].v)), shapeOf(hs[0].v)), flat: flatOf(hs[0].v) };
      hs.forEach((h) => whole(h.v));
      if (hs.length > 1 || !hs[0]?.v.top) hs.forEach((h) => { if (!h.set) slowly(h.v); });
      const at = (h) => put(val(c.w.place(h.v, h.f), null, shapeOf(h.v)), "v"), s = hs.reduceRight((rest, h) => (h.set ? at(h) : `match ${at(h)} { V::Unset => ${rest}, v => v }`), last && V(last));
      return val(hs.length ? `(${s})` : s, T.either(...hs.map((h) => T.read(cellOf(h.v))), ...(last && !hs.at(-1)?.set ? [last.t] : [])));
    }
    const read = (n, c) => { const hs = homes(n, c.fr, c.sure); return found(hs, c, hs.at(-1)?.set ? null : named(n)); };
    const loose = new Set(); // functions used as values: who calls them, and with what, is not known
    function named(n) { if (has(n)) { if (!loose.has(n)) { loose.add(n); T.changed = true; } return val(`V::Fun(&F${m}_${n})`, type(FUN)); } const k = nativeOf(n); if (k === "desc") T.mix(); if (k === "push" || CHANGES.has(k)) T.move(open()); if (k) T.reach({ mag: TOP }); /* what it gives may then be anywhere */ return k ? val(`native::<${NAT.indexOf(k)}>()`, type(FUN)) : val(`never("no such name")`, type(0)); }
    /** A write to a name. If it may not have a value yet: the nearest that has one, or else the function's own. `op` makes the new value from the old. */
    function write(n, c, value, op) {
      const hs = homes(n, c.fr, c.sure); for (const h of hs) nests.set(h.v.key, Math.max(nests.get(h.v.key) ?? 0, c.nest ?? 0)); let own = c.fr; while (own.kind === "for") own = own.up;
      const mine = own.vars.get(n); if (!hs.at(-1)?.set && !hs.some((h) => h.f === own) && mine) hs.push({ v: mine, f: own });
      if (hs.length === 1 || hs[0].set) { const h = hs[0]; if (h.f === own || h.set) {
        const p = c.w.place(h.v, h.f); if (!op) return `${p} = ${give(h.v, value())};`;
        whole(h.v); if (!h.set) slowly(h.v); const r = shapeOf(h.v), t = T.read(cellOf(h.v));
        return `{ let n = ${give(h.v, op(h.set ? val(p, t, r) : val(`(match ${put(val(p, t, r), "v")} { V::Unset => V::Null, v => v })`, T.either(t, type(NUL)))))}; ${p} = n; }`; } }
      // several places: which one is decided first, as the interpreter does
      hs.forEach((h) => { whole(h.v); slowly(h.v); }); const homeV = mine ?? hs.at(-1).v; slowly(homeV);
      const v = fresh(), p = fresh("p"), home = `&raw mut ${c.w.place(homeV, mine ? own : hs.at(-1).f)}`;
      const pick = hs.reduceRight((rest, h) => { const q = c.w.place(h.v, h.f); return h.set ? `&raw mut ${q}` : `if !matches!(${q}, V::Unset) { &raw mut ${q} } else { ${rest} }`; }, home);
      const x = op ? op(val(`(match *${p} { V::Unset => V::Null, v => v })`, T.either(type(NUL), ...hs.map((h) => T.read(cellOf(h.v)))))) : value();
      for (const h of [...hs, { v: homeV }]) T.join(cellOf(h.v), x.t);
      return `{ let ${p}: *mut V = ${pick}; let ${v} = ${V(x)}; *${p} = ${v}; }`;
    }
    const declareAt = (n, c) => { let f = c.fr; while (f.kind === "for" && !f.vars.has(n)) f = f.up; return f; };
    const declare = (n, c, x) => { const f = declareAt(n, c), v = f.vars.get(n), size = flatOf(v) && x.lit && flats.get(v.key); if (size) x = { ...x, r: "l", s: `flat([${x.items}], &raw mut ${v.id}_at)` }; const s = `${c.w.place(v, f)} = ${(define(v, c), give(v, x))};`; c.sure.add(v.key); return s; };

    const text = (s) => { const u = [...Array(s.length)].map((_, i) => s.charCodeAt(i)); if (u.some((x) => x > 255)) return `from_units(&[${u.join(", ")}])`; return u.length === 1 ? `one(${u[0]})` : u.length <= 7 ? `tiny(&[${u.join(", ")}])` : `long(const { &TextObj::of(&[${u.join(", ")}]) })`; };
    const narrow = (e) => e.k === "lit" && typeof e.v === "string" && e.v.length <= 16 && /^[\0-\xff]*$/.test(e.v);
    function literal(v) {
      if (v === null) return val("V::Null", type(NUL)); if (typeof v === "boolean") return bool(`${v}`); if (typeof v === "string") return val(text(v), type(v.length <= (/^[\0-\xff]*$/.test(v) ? 7 : 3) ? LET : TXT));
      if (typeof v === "number") return num(`${v}i64`, number(Math.abs(v), v < 0));
      const n = BigInt(Number(v.big)); if (n >= 2n ** 62n) throw new Error("a number this large is not compiled"); return num(`${n}i64`, type(NUM, { mag: Infinity, neg: n < 0n, hard: true }));
    }
    const fixed = (e) => (e.k === "lit" && (typeof e.v === "number" || typeof e.v === "string") ? e.v : null);

    // ---- looking into lists, maps and texts
    /** Where the types of a list's items are kept: of one place, or of all. */
    const cells = (l, i) => (i !== null && l.tuple ? (l.f.has(i) ? [l.f.get(i)] : []) : [...l.f.values(), l.r]);
    /** What is at an index. `i` is the index as a value, `k` the number or text when it is written out. */
    function look(a, i, k) {
      const t = T.at(a.t, k, i.t), only = a.t.k, l = only === LST && T.find(a.t.l), from = l && !l.any ? cells(l, typeof k === "number" && l.tuple ? k : null) : undefined;
      if (l && isNum(i)) {
        if (slim(a.t)) return inside(i.t, l) ? bool(`flag(${L0(a)}, ${N(i)})`) : { ...val(`flag_at(${L0(a)}, ${N(i)})`, t), from };
        if (typeof k === "number" ? l.tuple && k < l.min : inside(i.t, l)) return { ...val(`item(${L(a)}, ${N(i)})`, t), from };
        const up = i.t.neg ? "at" : "up", x = { ...val(`list_${up}(${L(a)}, ${N(i)})`, t), from, listed: true }; if (T.all(l).k === NUM) x.sure = `number_${up}(${L(a)}, ${N(i)})`; return x;
      }
      if (a.t.k === (LST | MISS) && isNum(i)) return val(`${close({ ...a.t, k: LST }) ? "row_close" : "row_at"}(${V(a)}, ${N(i)})`, t);
      if (typeof k === "string") { const j = T.slot(a.t, k); if (j >= 0) return val(`slot(${V(a)}, ${j})`, t); if (k !== "length" && k.length <= 16 && /^[\0-\xff]*$/.test(k)) return val(`{ static mut H: u32 = 0; at_key(${V(a)}, ${V(i)}, &raw mut H) }`, t); }
      return val(`${only === MAP ? "map_at" : "at"}(${V(a)}, ${V(i)})`, t);
    }
    const count = (x) => (x.t.k === LST ? num(`list_len(${L0(x)})`, number(2 ** 29, false)) : num(`len(${V(x)}).n()`, number(2 ** 32, false)));
    /** An index: a negative number written out counts from the end, and then costs nothing. */
    /** What looks into a list is a number, or was a wrong guess. A place that is not there, looked up for it, is null, and the list has nothing at that. */
    const placing = (k, e, i, c) => { if (GUESS < 2 || k !== LST || isNum(i) || !mayBe(i)) return i; ask(e, c); return guessed(i); };
    const index = (e, a, c) => (!isNeg(e) ? ex(e, c) : a.t.k === LST ? num(`(${count(a).s} - ${e.a.v})`, number(2 ** 32)) : val(`from_end(${V(a)}, ${e.a.v})`, number()));

    // ---- arithmetic
    /** Names of loops that count no further than how often `v` goes into `x`, by those two names: `for k in range(x / v, -1, -1)`. */
    const shares = new Map(), one = (e, c) => { const hs = e.k === "var" ? homes(e.n, c.fr, c.sure) : [], v = hs.length === 1 && hs[0].set && !hs[0].v.top && !captured.has(hs[0].v.key) && hs[0].v; return v || null; };
    /** What `k * v` and `x - k * v` are for such a k: never further from 0 than x, and on its side of 0 for the second (lean/Ranges.lean). */
    function shareOf(e, c) {
      if (e.op === "*") for (const [p, q] of [[e.a, e.b], [e.b, e.a]]) { const s = p.k === "var" && shares.get(one(p, c)?.key); if (s && one(q, c)?.key === s.v) { const t = T.read(T.cell(s.x)); return t.k === NUM && t.mag < TOP ? { mag: t.mag, neg: true, x: s.x } : null; } }
      if (e.op === "-" && e.b.k === "bin" && e.b.op === "*") { const s = shareOf(e.b, c), x = s && one(e.a, c); if (x && x.key === s.x) return { mag: s.mag, neg: T.read(T.cell(s.x)).neg }; }
      return null;
    }
    /** Rust that does nothing but look at names and add: it may as well be done a little earlier. */
    const CALM = /^(?:\{ let (?=t\d)|\}|=|;|&?[[\]]|(?:plus|less|by|list_len|list|V::Num)\(|V::Null|v\d+_\w+|t\d+|\d+i64|\d+|&|\.v|[(),\s-])*$/;
    const SURE = { "+": "plus", "-": "less", "*": "by" }, LIMIT = { "+": (a, b) => a + b, "-": (a, b) => a + b, "*": (a, b) => a * b };
    function arith(op, a, b, e, c, at = e) {
      let x, y;
      if (op !== "+") { if (e) { ask(e.a, c); ask(e.b, c); } x = asNumber(a); y = asNumber(b); }
      else {
        const both = e && asked.n.has(e);
        if (a.t.k === NUM && asZero(b) || b.t.k === NUM && asZero(a)) { x = asNumber(a); y = asNumber(b); }
        else if (both || (a.t.k === NUM && a.t.hard) || (b.t.k === NUM && b.t.hard) || firm(a) || firm(b)) { if (mayBe(a) && (isNum(b) || mayBe(b)) || isNum(a) && mayBe(b)) { x = guessed(a); y = guessed(b); if (e) { ask(e.a, c); ask(e.b, c); } } }
        else if (isNum(a) && isNum(b)) { x = a; y = b; }
      }
      if (x && y) {
        const p = x.t, q = y.t, hard = true;
        const by = N(y).match(/^(\d+)i64$/), c = by ? +by[1] : 0, whole = (t) => near || t.mag < TOP;
        // Divided by a number written out that is at least 1: a processor's own division gives what doubles do, rounded down, for every whole number under 2^53 (lean/Ranges.lean).
        if (c > 0 && c <= TOP && (op === "/" || op === "%") && whole(p)) {
          if (op === "/") return p.neg ? num(`${N(x)}.div_euclid(${N(y)})`, number(Math.ceil(p.mag / c), true, hard)) : num(`((${N(x)}) as u64 / ${c}) as i64`, number(Math.floor(p.mag / c), false, hard));
          return p.neg ? num(p.mag + c <= TOP || c % 2 === 0 ? `${N(x)}.rem_euclid(${N(y)})` : `rem_odd(${N(x)}, ${N(y)})`, number(c - 1, false, hard)) : num(`((${N(x)}) as u64 % ${c}) as i64`, number(Math.min(p.mag, c - 1), false, hard));
        }
        if ((op === "/" || op === "%") && !p.neg && !q.neg && whole(p) && whole(q)) return num(`${op === "/" ? "over_n" : "past_n"}(${N(x)}, ${N(y)})`, number(op === "/" ? p.mag : Math.min(p.mag, q.mag), false, hard));
        if (op === "/") return num(`${p.mag < 2 ** 31 && q.mag < 2 ** 31 ? "floor_near" : p.mag < TOP ? "floor_div" : "div_n"}(${N(x)}, ${N(y)})`, number(p.mag, p.neg || q.neg, hard));
        if (op === "%") return num(`rem_n(${N(x)}, ${N(y)})`, number(q.mag, q.neg, hard));
        const mag = LIMIT[op](p.mag, q.mag), neg = op === "-" || p.neg || q.neg; if (mag < TOP) return num(`${SURE[op]}(${N(x)}, ${N(y)})`, op === "*" ? number(mag, neg, hard) : op === "+" && p.mag < q.mag ? T.step(at, q, p.mag, c.few ?? 1, neg, hard) : T.step(at, p, q.mag, c.few ?? 1, neg, hard));
        return num(`${BIN[op]}_n(${N(x)}, ${N(y)})`, number(TOP, neg, hard));
      }
      const s = op === "+" && a.t.k === LST && b.t.k === LST && (a.part || b.part) && (b.part ?? V(b)).match(CALM) ? `after::<${!!a.part}, ${!!b.part}>(${[a, b].map((x) => x.part ?? `(${V(x)}, V::Null, V::Null)`).join(", ")})` : `${BIN[op]}(${V(a)}, ${V(b)})`; if (op !== "+") return num(`${s}.n()`, number());
      if (isText(a.t) || isText(b.t)) return val(isText(a.t) && isText(b.t) ? `concat(${V(a)}, ${V(b)})` : s, type(TXT));
      const k = a.t.k | b.t.k; if (k & OPEN || !a.t.k || !b.t.k) { if (!a.t.k || !b.t.k) return val(s, type(0)); T.escape(a.t, false); T.escape(b.t, false); return val(s, open()); }
      const none = NUL | MISS, ts = [type(k & ~(LST | none), { m: k & MAP ? T.either(a.t, b.t).m : null, mag: TOP, neg: true })]; if (k & (NUM | BOO)) ts.push(number()); if (a.t.k & none && b.t.k & none) ts.push(type(NUL)); if (k & TXT) ts.push(type(TXT));
      if (k & LST) ts.push(T.list(at, null, T.either(...[a.t, b.t].filter((t) => t.l).map((t) => T.all(t.l))), "sum", true)); return val(s, T.either(...ts));
    }

    // ---- expressions: `ex` gives a value, `is` gives whether it holds
    /** Two ways to a value, brought to one form. */
    function merge(a, b, want) { if (want && !(isNum(a) && isNum(b)) && (isNum(a) || mayBe(a)) && (isNum(b) || mayBe(b))) { a = guessed(a); b = guessed(b); } const t = T.either(a.t, b.t), r = shape(t); return [put(a, r), put(b, r), t, r]; }
    /** Code for a branch, with the steps it costs. */
    const branch = (c, f) => { const was = c.w.cost; c.w.cost = 0; const x = deeper(c, f), k = c.w.cost; c.w.cost = was; return [x, (s) => (k ? `{ w += ${k}; ${s} }` : `{ ${s} }`)]; };
    function ex(e, c) {
      c.w.cost++;
      switch (e.k) {
        case "lit": return literal(e.v);
        case "var": return read(e.n, c);
        case "list": { const part = parted; parted = same(e); const xs = e.xs.map((x) => placed(x, ex(x, c))), t = T.list(e, xs.map((x) => x.t)); parted = part; e.xs.forEach((x, j) => flows.push([x, c, t.l, j])); const items = xs.map(V).join(", "), made = `list(&[${items}])`; return { ...val(flatting && !part && lasts(e, t) ? `{ static mut K: V = V::Unset; lasting(&raw mut K, ${32 + room(e)}, || ${made}) }` : made, t), lit: e, items, one: xs.length === 1 && xs[0] }; }
        case "map": {
          if (e.xs.length > 0 && e.xs.length <= 8 && e.xs.every(([k]) => k.k === "lit" && typeof k.v === "string") && new Set(e.xs.map(([k]) => k.v)).size === e.xs.length) { const xs = e.xs.map(([k, x]) => [k.v, V(ex(k, c)), ex(x, c)]); return val(`map_of([${xs.map(([, k, x]) => `(${k}, ${V(x)})`).join(", ")}])`, T.map(e, xs.map(([k, , x]) => [k, x.t]))); }
          const t = fresh("m"), all = [], s = e.xs.map(([k, x]) => { const q = fresh("k"), kx = ex(k, c), vx = ex(x, c); all.push([typeof fixed(k) === "string" ? k.v : null, vx.t]); if (kx.t.k & LST) T.mix(); return `let ${q} = real_key(${V(kx)}); map_set(${t}, ${q}, ${V(vx)});`; }).join(" ");
          return val(`{ let ${t} = map_new(${e.xs.length}); ${s} V::Map(${t}) }`, T.map(e, all)); }
        case "lam": return lambda(e, c);
        case "neg": { const a = ex(e.a, c), n = asNumber(a); if (n) return num(n.t.mag < TOP ? `(-${N(n)})` : `whole_n(-${N(n)})`, { ...number(n.t.mag, true), ...goes(n.t) }); if (a.t.k & OPEN) T.mix(); T.escape(a.t); return val(`neg(${V(a)})`, isText(a.t) ? type(DSC) : type(OPEN, { mag: TOP, neg: true })); }
        case "cond": { const q = is(e.c, c), [a, pa] = branch(c, () => ex(e.a, c)), [b, pb] = branch(c, () => ex(e.b, c)), [x, y, t, r] = merge(a, b, asked.n.has(e)); return val(`(if ${q} ${pa(x)} else ${pb(y)})`, t, r); }
        case "at": { let a = ex(e.a, c); ask(e.a, c, "c"); if (e.a.k !== "var" && asked.l.has(e.a)) a = listed(a); if (!isNeg(e.i)) { const i = placing(a.t.k & ~MISS, e.i, ex(e.i, c), c), x = look(a, i, fixed(e.i)); if (asked.n.has(e)) wants(x); if (a.t.k & OPEN && i.t.k === NUM && (asked.n.has(e) || asked.c.has(e) || a.t.k & LST)) { ask(e.a, c, "l"); if (e.a.k === "var" && a.t.k & LST) homes(e.a.n, c.fr, c.sure).forEach((h) => learned.l.add(h.v.key)); } return x; } const q = fresh(), x = look({ ...a, s: q }, index(e.i, { ...a, s: q }, c), null); return { ...x, s: `{ let ${q} = ${a.s}; ${x.s} }`, sure: x.sure && `{ let ${q} = ${a.s}; ${x.sure} }` }; }
        case "cut": { const a = fresh(), x = ex(e.a, c); return part(V(x), a, e.xs.map((y) => V(index(y, val(a, x.t), c))), sliced(e, x.t), x.t); }
        case "call": { const x = call(e, c); return passing(e, x.t, c) ? val(`{ let m = mark(); let r = ${x.s}; release(m); r }`, x.t, x.r) : x; }
        case "not": case "chain": c.w.cost--; return bool(is(e, c));
      }
      if (e.op === "&&") { c.w.cost--; return bool(is(e, c)); }
      if (e.op === "||") { const q = fresh(), a = ex(e.a, c), [b, pb] = branch(c, () => ex(e.b, c)), [x, y, t, r] = merge({ ...a, s: q }, b); beware(e.a, c); T.note(a.t, "x"); return val(`{ let ${q} = ${a.s}; if ${truth({ ...a, s: q })} { ${x} } else ${pb(y)} }`, t, r); }
      if (e.op === "??") {
        const q = fresh(), a = ex(e.a, c), [b, pb] = branch(c, () => ex(e.b, c)); beware(e.a, c); T.note(a.t, "x"); if (a.r !== "v") return val(`{ let ${q} = ${a.s}; if false ${pb(put(b, shape(T.either(a.t, b.t))))} else { ${put({ ...a, s: q }, shape(T.either(a.t, b.t)))} } }`, T.either(a.t, b.t), shape(T.either(a.t, b.t)));
        const [x, y, t, r] = merge(val(q, { ...a.t, k: a.t.k & ~(NUL | MISS) }), b, asked.n.has(e)); return val(`{ let ${q} = ${a.s}; if ${q}.is_null() ${pb(y)} else { ${x} } }`, t, r);
      }
      const a = ex(e.a, c), b = ex(e.b, c), most = shareOf(e, c); if (most && isNum(a) && isNum(b)) { ask(e.a, c); ask(e.b, c); return num(`${SURE[e.op]}(${N(a)}, ${N(b)})`, number(most.mag, most.neg)); }
      return arith(e.op, a, b, e, c);
    }
    /** What is put into a list, as a number if the program wants one from that place. */
    const placed = (e, x) => { const y = asked.p.has(e) && !(e.k === "var" && homesWary(e)) ? guessed(x) ?? x : x; return asked.t.has(e) ? worded(y) : y; }, homesWary = (e) => [...wary].some((k) => k.endsWith(`/${e.n}`));
    /** A part of a list or text. `part`: what it is a part of and from where to where, for a sum that needs no list of its own for it. */
    const part = (x, a, ns, t, of) => ({ ...val(`{ let ${a} = ${x}; slice(&[${[a, ...ns].join(", ")}]) }`, t), part: of.k === LST && ns.length < 3 ? `{ let ${a} = ${x}; (${[a, ...ns, "V::Null", "V::Null"].slice(0, 3).join(", ")}) }` : undefined });
    const sliced = (e, t) => (t.k & OPEN ? T.any() : T.either(...(t.k & TXT ? [type(TXT)] : []), ...(t.k & LST ? [T.list(e, null, T.all(t.l), "cut", true)] : [])));
    /** One comparison, of two values that have names already. */
    function test(op, a, b, ea, eb, c) {
      if (op === "in" || op === "!in") return `${op === "in" ? "" : "!"}${b.t.k === MAP ? "has_key" : "has"}(${V(b)}, ${V(a)})`;
      if (op === "==" || op === "!=") {
        const e2 = (x) => (x === a ? ea : eb);
        const no = op === "==" ? "" : "!"; for (const [x, y, e] of [[a, eb, ea], [b, ea, eb]]) { if (y.k === "lit" && y.v === null) { beware(e, c); T.note(x.t, "x"); return x.r === "v" ? `${no}${x.s}.is_null()` : no ? "true" : "false"; } }
        if (a.t.k === NUM && b.t.k === NUM) return `${N(a)} ${op} ${N(b)}`; if (a.r === "b" && b.r === "b") return `${a.s} ${op} ${b.s}`;
        for (const [x, y, e] of [[a, b, eb], [b, a, ea]]) { if (y.t.k === NUM) { if (y.t.hard && e2(x).k === "bin" && "+-*/%".includes(e2(x).op)) ask(e2(x), c); return `${no}is_num(${V(x)}, ${N(y)})`; } if (narrow(e)) return `${no}${e.v.length <= 7 ? `is(${V(x)}, ${text(e.v)})` : `is_text(${V(x)}, &[${[...e.v].map((q) => q.charCodeAt(0)).join(", ")}])`}`; }
        if ([a, b].some((x) => x.t.k && !(x.t.k & ~(NUL | BOO | NUM | MISS | LET)))) return `${no}is(${V(a)}, ${V(b)})`;
        // One of the two is worth a look before the loop: a name that has its value from outside it, or what the program put into a list of its own.
        const far = (e) => e.k === "var" && homes(e.n, c.fr, c.sure).every((h) => h.set && (nests.get(h.v.key) ?? 0) < (c.nest ?? 0)), own = [[a, ea], [b, eb]].find(([, e]) => far(e)); if (own) ask(own[1], c, "t"); else if (c.nest) (a.from ?? b.from)?.forEach((q) => { q.word = true; });
        return `${no}same(${V(a)}, ${V(b)})`;
      }
      let x = isNum(a) && a.t.k ? a : null, y = isNum(b) && b.t.k ? b : null;
      // Of two values of the input of which one comes first, both are numbers more often than not.
      if (GUESS > 1 && !x && !y && mayBe(a) && mayBe(b)) { x = guessed(a); y = guessed(b); ask(ea, c); ask(eb, c); }
      if (firm(a) && !x && (y || mayBe(b))) x = guessed(a); if (firm(b) && !y && (x || mayBe(a))) y = guessed(b);
      if ((x?.t.hard || firm(a) && x || x && mayBe(b)) && !y) { y = guessed(b); ask(eb, c); } else if ((y?.t.hard || y && mayBe(a)) && !x) { x = guessed(a); ask(ea, c); } if (x && !x.t.hard && y?.t.hard) ask(ea, c); if (y && !y.t.hard && x?.t.hard) ask(eb, c);
      return x && y ? `${N(x)} ${op} ${N(y)}` : `${TEST[op]}(${V(a)}, ${V(b)})`;
    }
    const truth = (x) => (x.t.k === BOO ? B(x) : x.t.k === NUM ? `(${N(x)} != 0)` : x.t.k && !(x.t.k & ~(BOO | NUL | MISS)) ? `is_true(${V(x)})` : `truth(${V(x)})`);
    function is(e, c) {
      if (e.k === "not") { c.w.cost++; return `!${is(e.a, c)}`; }
      if (e.k === "bin" && e.op === "&&") { c.w.cost++; return `(${is(e.a, c)} && ${paid(c.w, () => deeper(c, () => is(e.b, c)))})`; }
      if (e.k === "bin" && e.op === "||") { c.w.cost++; return `(${is(e.a, c)} || ${paid(c.w, () => deeper(c, () => is(e.b, c)))})`; }
      if (e.k === "chain") {
        c.w.cost++; let a = fresh("a"), x = ex(e.a, c), ea = e.a; let s = `{ let ${a} = ${x.s}; `, end = ""; x = { ...x, s: a, sure: undefined };
        e.rest.forEach(([op, n], j) => { const b = fresh("b"), last = j === e.rest.length - 1; let y; const step = () => { y = ex(n, c); const code = y.s; y = { ...y, s: b, sure: undefined }; const t = test(op, x, y, ea, n, c); return `let ${b} = ${code}; ${last ? t : `if !(${t}) { false } else `}`; }; if (j === 0) s += step(); else { const [t, k] = seg(c.w, step); s += `{ ${k ? `w += ${k}; ` : ""}${t}`; end += " }"; } a = b; x = y; ea = n; });
        return s + end + " }";
      }
      beware(e, c); return truth(ex(e, c));
    }
    function call(e, c) {
      const hs = homes(e.f, c.fr, c.sure), nat = has(e.f) ? null : nativeOf(e.f);
      if (hs.length) { // the name may hold a function. If not, the function or built-in of that name is meant
        const f = fresh("f"), look = found(hs, c, val("V::Null", type(NUL))), special = !!e.xs.length;
        // The values are written once for either, so calls in calls would double the code at each step. A few steps in, what is called is settled first and the values are written once.
        if (twice >= 4 && (nat ? !["push", "slice", "sort", "reverse"].includes(nat) : has(e.f)) && (look.t.k & (FUN | OPEN) || !look.t.k)) {
          const g = V(named(e.f)), xs = e.xs.map((x) => { const y = ex(x, c); T.escape(y.t); return V(y); }).join(", "); T.mix(); return val(`{ let ${f} = ${V(look)}; let ${f} = if ${f}.is_fun() { ${f} } else { ${g} }; apply_named(${f}, &[${xs}], ${special}) }`, open());
        }
        twice++;
        const [a, k1] = seg(c.w, () => `apply_named(${f}, &[${e.xs.map((x) => { const y = ex(x, c); T.escape(y.t); return V(y); }).join(", ")}], ${special})`), [b, k2] = seg(c.w, () => plainCall(e, c, nat)); twice--;
        if (!(look.t.k & (FUN | OPEN)) && look.t.k) return val(`{ w += ${k2}; ${b.s} }`, b.t, b.r);
        T.escape(b.t); return val(`{ let ${f} = ${V(look)}; if ${f}.is_fun() { w += ${k1}; ${a} } else { w += ${k2}; ${V(b)} } }`, open());
      }
      return plainCall(e, c, nat);
    }
    /** A call. A function gives back its steps with its answer, and is told how deep it is, so neither goes through memory. */
    const called = (n, xs, w = "w", d = "d") => { const g = fresh("g"); return `{ let ${g} = ${fnName(n)}(${[...xs, ...(calls ? [d] : [])].join(", ")}); ${w === "w" ? `w += ${g}.1; tick(&mut w);` : `spend(${g}.1);`} ${g}.0 }`; };
    let twice = 0; // how many calls through a name that is also a function's or a built-in's stand around this one
    const back = (n) => T.cell(`${fnName(n)} gives`);
    function plainCall(e, c, nat) {
      if (has(e.f)) {
        const f = fns[e.f], ps = heads.get(e.f), ts = e.xs.map(() => fresh()), arg = (j, x) => (ps[j].v ? (e.xs[j] && ["n", "l"].forEach((q) => { if (asked[q].has(ps[j].v.key)) ask(e.xs[j], c, q); }), give(ps[j].v, (x.flat && !calls && !loose.has(e.f) && !kept.has(ps[j].v.key) && !taking.has(ps[j].v.key) && shapeOf(ps[j].v) === "l" && (taking.add(ps[j].v.key), T.changed = true), x), taken(ps[j].v))) : (T.join(T.cell(ps[j].key), x.t), V(x))), nothing = val("V::Null", type(NUL)), t = T.read(back(e.f));
        if (e.xs.length <= f.args.length) return val(called(e.f, f.args.map((_, j) => arg(j, j < e.xs.length ? ex(e.xs[j], c) : nothing))), t, shape(t));
        const xs = e.xs.map((x) => ex(x, c)); return val(`{ ${xs.map((x, j) => `let ${ts[j]} = ${x.s};`).join(" ")} ${called(e.f, f.args.map((_, j) => arg(j, { ...xs[j], s: ts[j], sure: undefined })))} }`, t, shape(t));
      }
      if (!nat) return val(`never("no such function")`, type(0));
      const n = e.xs.length;
      if (nat === "push" && n > 0 && e.xs[0].k === "at") {
        const l = fresh(), at = hold(e.xs[0], c, () => val("list(&[])", T.list(e, null, null, "held"))), rest = e.xs.slice(1).map((x) => { const t = fresh(), y = placed(x, ex(x, c)); return [t, `let ${t} = ${y.s};`, y]; });
        if (n > 1 && at.t.l) flows.push([e.xs[1], c, at.t.l, null]); T.join(T.cell(e), T.read(at.t));
        const p = n < 2 ? val(`never("push takes two values")`, type(0)) : pushed(val(l, at.t), { ...rest[0][2], s: rest[0][0] }); return val(`{ let ${l} = ${V(at)}; ${rest.map((r) => r[1]).join(" ")} ${p.s} }`, p.t);
      }
      if (nat === "slice" && n > 0) { const a = fresh(), x = ex(e.xs[0], c); return part(V(x), a, e.xs.slice(1).map((y) => V(index(y, val(a, x.t), c))), sliced(e, x.t), x.t); }
      // A function written in the call of a built-in gets that built-in's values, so its names have types too.
      const xs = []; e.xs.forEach((x, j) => xs.push(x.k === "lam" && j === 1 && INNER.has(nat) ? lambda(x, c, inputs(nat, xs[0].t, x.args.length)) : ex(x, c)));
      if (n < (NEEDS[nat] ?? 1)) return val(`{ ${xs.map((x) => `let _ = ${x.s};`).join(" ")} never("a built-in takes more values") }`, type(0));
      // More values than the Rust for it takes: all of them run first, in order, and what is over is dropped after.
      const takes = TAKES[nat]; if (n > takes) { const ts = xs.map(() => fresh()), r = builtin(nat, e, xs.slice(0, takes).map((x, j) => ({ ...x, s: ts[j], sure: undefined })), c); return { ...r, s: `{ ${xs.map((x, j) => `let ${ts[j]} = ${x.s};`).join(" ")} ${r.s} }`, sure: undefined }; }
      return builtin(nat, e, xs, c);
    }
    const pushed = (l, x) => { T.move(l.t); T.put(l.t, null, number(), x.t); return val(l.t.k === LST ? `list_push(${V(l)}, ${V(x)})` : `push(${V(l)}, ${V(x)})`, { ...l.t, k: l.t.k & (LST | OPEN) }); };
    const BY = new Set(["map", "filter", "sort", "any", "all", "sum", "count", "find"]);
    const INNER = new Set(["map", "filter", "sort", "any", "all", "sum", "min", "max", "group", "count", "find"]);
    const inputs = (nat, t, n) => (nat === "sort" && n === 2 ? [T.items(t), T.items(t)] : ["map", "filter", "count", "find"].includes(nat) ? [T.items(t), number(2 ** 32, false)] : [T.items(t)]);
    const YES = new Set("isdigit isalpha isalnum isupper islower isspace starts ends any all leap".split(" ")), WORDS = new Set("str join upper lower trim replace pad padr clock chr kind".split(" ")), COUNTS = new Set("ord abs count find monthdays sum".split(" ")), PERHAPS = new Set("int days weekday minutes".split(" "));
    function builtin(nat, e, xs, c) {
      if (CHANGES.has(nat)) T.join(T.cell(e), T.read(xs[0].t));
      if (nat === "len") return count(xs[0]);
      const n = xs.length, [a, b, d] = xs, args = xs.map(V).join(", "), own = e.xs[1]?.k === "lam" && INNER.has(nat);
      const one = own && n === 2 && nat === "map" && e.xs[1].k === "lam" && e.xs[1].args.length === 1 && !e.xs[1].args[0].xs && e.xs[1].body.length === 1 && e.xs[1].body[0].k === "return" && e.xs[1].body[0].e.k === "lit" && (e.xs[1].body[0].e.v === null || ["number", "boolean"].includes(typeof e.xs[1].body[0].e.v)) ? e.xs[1].body[0].e : null;
      const by = one ? `map_one(${V(a)}, ${V(literal(one.v))}, ${calls})` : own && n === 2 && BY.has(nat) ? `${nat === "sort" && e.xs[1].args.length === 2 ? "order" : nat}_by(${V(a)}, ${b.direct})` : null, slow = by ?? (n === 1 && ["int", "ord", "chr"].includes(nat) ? `${nat}(${args})` : n === 2 && ["starts", "ends"].includes(nat) ? `V::Bool(${nat}(${args}))` : `(const { NAT[${NAT.indexOf(nat)}].2 })(&[${args}])`);
      if (CALLS.has(nat) && xs.some((x, j) => j > 0 && (j === 1 || nat === "reduce") && e.xs[j].k !== "lam" && x.t.k & (FUN | (T.mixed ? OPEN : 0))) && !T.handed.has(e)) { T.handed.add(e); T.changed = true; }
      // A function that is not written here may change what it is given, or keep it.
      if (INNER.has(nat) && n > 1 && !own && b.t.k & (FUN | (T.mixed ? OPEN : 0)) || nat === "reduce") { xs.forEach((x) => T.escape(x.t)); return val(nat === "sort" ? `sort(&[${args}])` : slow, YES.has(nat) ? type(BOO) : COUNTS.has(nat) ? number() : open()); }
      const each = () => T.items(a.t), gives = () => T.read(T.cell(lams.get(e.xs[1]).key + " gives")), list = (t, tag) => T.list(e, null, t, tag);
      switch (nat) {
        case "push": if (a.t.l) flows.push([e.xs[1], c, a.t.l, null]); T.join(T.cell(e), T.read(a.t)); return pushed(a, placed(e.xs[1], b));
        case "has": return bool(`${a.t.k === MAP ? "has_key" : "has"}(${args})`);
        case "min": case "max":
          if (n === 2 && !own) { let x = isNum(a) ? a : null, y = isNum(b) ? b : null; const want = asked.n.has(e) || firm(a) && mayBe(b) || firm(b) && mayBe(a); if ((want || y?.t.hard) && !x && (y || mayBe(b))) { x = guessed(a); ask(e.xs[0], c); } if ((want || x?.t.hard) && x && !y) { y = guessed(b); ask(e.xs[1], c); }
            if (x && y) return Object.assign(num(`Ord::${nat}(${N(x)}, ${N(y)})`, nat === "min" && !x.t.neg && !y.t.neg ? { ...(x.t.mag < y.t.mag ? x.t : y.t), hard: x.t.hard || y.t.hard } : T.either(x.t, y.t)), nat === "min" ? { top: Math.min(x.top ?? x.t.mag, y.top ?? y.t.mag) } : {});
            if (b.t.k & (OPEN | FUN) && a.t.k & (LST | OPEN) || a.t.k & OPEN) { T.escape(a.t, false); T.escape(b.t, false); return val(`${nat}2(${args})`, open()); } return val(`${nat}2(${args})`, T.either(a.t, b.t, type(MISS))); }
          if (n === 1 && a.t.k === LST || own && a.t.k === LST) return val(slow, T.either(each(), type(MISS))); break;
        case "pop": case "shift": case "remove": { const s = nat === "remove" ? `remove(&[${args}])` : nat === "pop" && n === 1 && a.t.k === LST ? `list_pop(${V(a)})` : slow; T.drop(a.t); return val(s, a.t.k & OPEN ? T.any() : T.either(...(a.t.l ? [T.all(a.t.l)] : []), ...(a.t.m ? [T.all(a.t.m)] : []), type(MISS))); }
        case "insert": T.move(a.t); T.put(a.t, null, number(), d.t); return val(slow, { ...a.t, k: a.t.k & (LST | OPEN) });
        case "keys": return val(slow, list(T.keys(a.t)));
        case "values": return val(slow, list(a.t.k & OPEN ? T.any() : a.t.m ? T.all(a.t.m) : type(0)));
        case "entries": return val(slow, list(T.list(e, [T.keys(a.t), a.t.k & OPEN ? T.any() : a.t.m ? T.all(a.t.m) : type(0)], null, "pair", true)));
        case "get": return val(slow, T.either(T.at(a.t, fixed(e.xs[1]), b.t), d ? d.t : type(NUL)));
        case "range": return val(slow, ((t) => T.list(e, null, t, "list", true))(xs.every((x) => isNum(x) || asZero(x)) ? number(Math.max(...xs.map((x) => x.t.mag)), xs.some((x) => x.t.neg)) : number()));
        case "grid": return val(`grid(&[${args}])`, T.list(e, null, T.list(e, null, d ? d.t : type(NUL), "row", true), "list", true));
        case "map": if (one && typeof one.v === "boolean") { const t = T.list(e, null, gives(), "flags", a.t.k === LST); return val(slim(t) ? `flags_for(${V(a)}, ${one.v}, ${calls})` : slow, t); }
          if (own) return val(slow, T.list(e, null, gives(), "list", a.t.k === LST)); break;
        case "filter": case "unique": if (nat === "unique" || own) return val(slow, list(each())); break;
        case "chars": return val(slow, list(each()));
        case "sort": return val(by ?? `sort(&[${args}])`, T.list(e, null, each(), "list", true));
        case "reverse": return val(`reverse(&[${args}])`, T.either(...(a.t.k & (TXT | OPEN) ? [type(TXT)] : []), ...(!isText(a.t) ? [list(each())] : [])));
        case "enumerate": return val(`enumerate(&[${args}])`, list(T.list(e, [number(2 ** 32, false), each()], null, "pair", true)));
        case "zip": return val(slow, list(T.list(e, [each(), T.items(b.t)], null, "pair")));
        case "group": if (own) { if (gives().k & LST) T.mix(); return val(slow, T.map(e, [], list(each()))); } break;
        case "split": return val(slow, list(type(TXT))); case "tokens": return val(slow, list(T.either(type(TXT), number())));
        case "ymd": return val(slow, T.either(T.list(e, [number(), number(), number()]), type(MISS)));
        case "date": return val(slow, type(TXT | MISS));
        case "copy": return val(slow, a.t);
        case "repeat": if (e.xs[0].k === "list" && n === 2) { const t = T.list(e, null, a.one ? a.one.t : T.all(a.t.l), "flags", true), one = a.one && isNum(b); if (!one) T.widen(t); return val(one && slim(t) ? `flags(${B(a.one)}, ${N(b)})` : slow, t); } return val(slow, a.t.k & OPEN ? T.any() : T.either(...(a.t.k & TXT ? [type(TXT)] : []), ...(a.t.l ? [list(T.all(a.t.l))] : [])));
        case "desc": T.escape(a.t); return val(slow, type(DSC));
      }
      if (n === 2 && ["starts", "ends"].includes(nat)) return bool(slow.slice(8, -1)); if (YES.has(nat) && (n === 1 || own || !INNER.has(nat))) return val(slow, type(BOO)); if (WORDS.has(nat)) return val(slow, type(nat === "chr" ? LET : TXT)); if (COUNTS.has(nat)) return num(`${slow}.n()`, nat === "abs" ? number(isNum(a) ? a.t.mag : TOP, false) : nat === "sum" ? number() : number(2 ** 32)); if (near && nat === "int" && n === 1) { guesses++; return val(`a_near(${slow})`, T.either(number(NEAR), type(MISS))); } if (PERHAPS.has(nat)) return val(nat === "days" ? `days(&[${args}])` : slow, T.either(number(), type(MISS)));
      xs.forEach((x) => T.escape(x.t)); return val(["min", "max"].includes(nat) && n === 2 ? `${nat}2(${args})` : slow, open());
    }
    /** The value at a place, which is made there first if there is none. */
    function hold(e, c, make) {
      const x = ex(e, c); if (e.k !== "at" || !(x.t.k & (NUL | MISS | OPEN)) && x.t.k) return x;
      // A row of a list of lists is guessed to be there already.
      if (GUESS && x.listed && x.t.k & (LST | MAP) && !(x.t.k & (NUL | OPEN))) { guesses++; return val(`there(${V(x)})`, { ...x.t, k: x.t.k & ~MISS }); }
      const v = fresh(), made = make(); return val(`{ let ${v} = ${V(x)}; if ${v}.is_null() { let ${v} = ${made.s}; ${paid(c.w, () => store(e, c, () => val(v, made.t)))} ${v} } else { ${v} } }`, T.either({ ...x.t, k: x.t.k & ~(NUL | MISS) }, made.t));
    }
    function store(to, c, value, op) {
      if (to.k === "var") return write(to.n, c, value, op);
      const a = fresh(), i = fresh(), v = fresh(), h = hold(to.a, c, () => val("V::Map(map_new(4))", T.map(to, [], null, "held"))), k = h.t.k & (LST | MAP | OPEN), box = val(a, { ...h.t, k: k || h.t.k });
      const iv = placing(k, to.i, index(to.i, box, c), c), key = isNeg(to.i) ? null : fixed(to.i), at = { ...iv, s: i, sure: undefined }, l = k === LST && isNum(iv) && T.find(h.t.l), flags = l && slim(h.t), only = h.t.k === LST || h.t.k === MAP, j = typeof key === "string" ? T.slot(box.t, key) : -1;
      const held = l && steady(box.t); if (held && (h.r === "l" || close(h.t))) { box.r = "l"; if (isNeg(to.i)) iv.s = index(to.i, box, c).s; } const first = `let ${a} = ${only ? (flags ? L0(h) : held ? L(h) : V(h)) : `holder(${V(h)})`}; let ${i} = ${iv.s};`, spot = fresh("s"); let mid;
      if (op) { if (k === MAP && j < 0) { const x = op(val(`${spot}.0`, T.at(box.t, key, iv.t))); T.put(box.t, key, iv.t, x.t); T.join(T.cell(to), T.read(box.t)); return `{ ${first} let ${spot} = map_spot(${a}, ${V(at)}); let ${v} = ${V(x)}; map_put(${a}, ${V(at)}, ${spot}, ${v}); }`; } mid = op(look(box, at, key)); } else mid = value();
      T.put(box.t, key, iv.t, mid.t); T.join(T.cell(to), T.read(box.t));
      const put = flags ? `flag_put(${a}, ${N(at)}, ${v});` : j >= 0 ? `slot_put(${a}, ${j}, ${v});` : l && (typeof key === "number" ? l.tuple && key < l.min : inside(iv.t, l)) ? `item_put(${a}, ${N(at)}, ${v});` : l ? `${held ? "place_put" : "list_put"}(${a}, ${N(at)}, ${v});` : `${near && !T.anyList.moves && !(k & LST && !(k & OPEN)) ? "set_there" : (T.move(h.t), "set_at")}(${a}, ${V(at)}, ${v});`;
      return `{ ${first} let ${v} = ${V(mid)}; ${put} }`;
    }
    /** Takes a value apart into the names of a pattern. */
    function bind(p, x, set) {
      if (!p.xs) return set(p.n, x); const t = fresh(); let k = x.t.k, s = V(x), ty = x.t;
      // A value of the input taken apart: a list, as good as always.
      if (GUESS && k & OPEN && !(k & ~(OPEN | MISS))) { guesses++; T.note(ty, "l"); s = `a_list(${s})`; ty = type(LST, { l: T.anyList, path: ty.path }); } else if (GUESS && k === (LST | MISS)) { guesses++; s = `there(${s})`; ty = { ...ty, k: LST }; } else if (k !== LST) { s = `parts(${s})`; if (!(k & OPEN)) ty = { ...ty, k: k & (LST | TXT | NUL | MISS) }; }
      return `let ${t} = ${s}; ${pieces(p, val(t, ty), set)}`;
    }
    /** The names of a pattern from the places of a list or text. Places that may not be there are looked for all at once. `all` is Rust for them, if they were never put into a list. */
    function pieces(p, x, set, all) {
      const xs = p.xs.map((_, j) => look(x, num(`${j}`, number(j, false)), j)); if (!all && (x.t.k !== LST || !xs.some((y) => y.listed))) return p.xs.map((q, j) => bind(q, xs[j], set)).join(" ");
      const r = fresh("r"); return `let ${r} = ${all ?? `first::<${xs.length}>(${x.s})`}; ${p.xs.map((q, j) => bind(q, { ...xs[j], s: `${r}[${j}]`, r: "v", sure: undefined }, set)).join(" ")}`;
    }

    // ---- functions
    /** Whether a function is called from one place only: it is then made part of that one. */
    const sites = new Map(); (function go(o) { if (!o || typeof o !== "object") return; if (Array.isArray(o)) return o.forEach(go); if (o.k === "call") sites.set(o.f, (sites.get(o.f) ?? 0) + 1); Object.values(o).forEach(go); })([fns, globals]); const once = (n) => n !== "main" && sites.get(n) === 1 && !loose.has(n);
    const calls = circular(), heads = new Map(), lams = new Map(); let lamKeys = 0, lamCount = 0;
    const locals = (fr) => [...fr.vars.values()].filter((v) => !v.arg).map((v) => (captured.has(v.key) ? `let ${v.id}: *mut V = cell(V::Unset);` : `let mut ${v.id} = ${{ n: "0i64", b: "false", v: "V::Unset", l: "L::NONE" }[shapeOf(v)]};${flats.has(v.key) ? ` let mut ${v.id}_at = [V::Unset; ${flats.get(v.key)}];` : ""}`)).join(" ");
    /** Gives the names of one pass or one call their first values. */
    const setter = (fr) => (n, x) => { const v = fr.vars.get(n), first = !v.bound, s = give(v, x); v.bound = true; return captured.has(v.key) ? (first ? `let ${v.id}: *mut V = cell(${s});` : `*${v.id} = ${s};`) : first ? `let mut ${v.id} = ${s};` : `${v.id} = ${s};`; };
    function functionFrame(args, b, up, key) { const an = args.flatMap(names), fr = frame("fun", up, [...new Set([...an, ...declared(b)])], key); for (const n of an) fr.vars.get(n).arg = true; return fr; }
    /** A function's statements, and what it gives when it ends without `return`. */
    function body(w, fr, b, sure, gives, boxed, first = 0) {
      const c = { w, fr, sure, gives, boxed }, code = (b) => { const [s, k] = seg(w, () => block(b, c, false)); return `${k ? `w += ${k}; ` : ""}${s}`; }, end = (b) => (falls(b) ? ` ${leave(c, val("V::Null", type(NUL)))}` : ` stop("no end")`);
      if (first) return [`let mut w = 0i64; ${code(b.slice(0, first))}`, `${code(b.slice(first))}${end(b.slice(first))}`];
      return `let mut w = 0i64; ${code(b)}${end(b)}`;
    }
    /** How many statements at the start of a function that calls itself only ask whether to go on. They are put where the function is called, so that a call that ends at once is none. */
    const starts = new Map();
    function asks(n) {
      if (starts.has(n)) return starts.get(n); const f = fns[n], own = declared(f.body).filter((x) => !f.args.flatMap(names).includes(x)), plain = f.args.every((p) => !p.xs), seen = new Set();
      const calls = (o, g) => { if (!o || typeof o !== "object") return; if (Array.isArray(o)) return o.forEach((x) => calls(x, g)); if (o.k === "call" && has(o.f)) g(o.f); Object.values(o).forEach((x) => calls(x, g)); }, go = (m) => calls(fns[m].body, (g) => { if (!seen.has(g)) { seen.add(g); go(g); } }); go(n);
      const simple = (o) => !o || typeof o !== "object" || (Array.isArray(o) ? o.every(simple) : !["let", "for", "while", "lam", "do"].includes(o.k) && !(o.k === "set" && o.to.k !== "at") && !(o.k === "call" && (has(o.f) || variables.has(o.f))) && !(o.k === "var" && own.includes(o.n)) && Object.values(o).every(simple));
      let k = 0; if (n !== "main" && plain && seen.has(n)) while (k < f.body.length - 1 && k < 6 && f.body[k].k === "if" && simple(f.body[k])) k++; starts.set(n, k); return k;
    }
    const leave = (c, x) => { T.join(c.gives, x.t); return `${c.boxed ? "done" : "gives"}(w, ${c.boxed ? V(x) : put(x, shape(c.gives))})`; };
    /** Whether the end of a statement list may be reached. */
    const falls = (b) => !b.some((x) => ["return", "break", "continue"].includes(x.k) || (x.k === "if" && x.b.length && !falls(x.a) && !falls(x.b)));
    /** Each function in place is compiled into the built-in that calls it. Rust follows such calls into each other only so deep, so a program with very many hands them over by their address. */
    const many = (function count(o) { return !o || typeof o !== "object" ? 0 : Object.values(o).reduce((n, x) => n + count(x), o.k === "lam" ? 1 : 0); })([fns, globals]) > 60;
    /** A function in place. `given` are the types of its values when a built-in is known to call it, and nothing else is. */
    function lambda(e, c, given) {
      if (!lams.has(e)) lams.set(e, { key: `lam${lamKeys++}` });
      const n = `l${m}_${lamCount++}`, key = lams.get(e).key, w = writer(c.w), fr = functionFrame(e.args, e.body, c.fr, key); fr.writer = w; const gives = T.cell(key + " gives");
      const start = e.args.map((p, j) => bind(p, val(`(if a.len() > ${j} { a[${j}] } else { V::Null })`, given ? given[j] ?? type(NUL) : open()), setter(fr))).join(" "), s = body(w, fr, e.body, new Set(c.sure), gives, true); if (!given) T.escape(gives);
      emit(`fn ${n}(env: Env, a: &[V]) -> V { unsafe { let _ = env; ${calls ? "let d = DEPTH; " : ""}${start} ${locals(fr)} ${s} } }`);
      const cells = [...w.env.values()].map((x) => c.w.outer(x.v, x.fr));
      const env = cells.length ? `envs(&[${cells.join(", ")}])` : "std::ptr::null()"; return { ...val(`lambda(${n}, ${env}, ${e.args.length})`, type(FUN)), direct: `direct(${n}${many ? " as fn(Env, &[V]) -> V" : ""}, ${env}, ${calls})` };
    }

    // ---- statements. Each stretch pays for its steps before it runs. What follows something that may leave starts a new stretch.
    const leaves = (b) => b.some((x) => ["return", "break", "continue"].includes(x.k) || (x.k === "if" && (leaves(x.a) || leaves(x.b))) || ((x.k === "for" || x.k === "while") && returns(x.b)));
    const returns = (b) => b.some((x) => x.k === "return" || (x.k === "if" && (returns(x.a) || returns(x.b))) || ((x.k === "for" || x.k === "while") && returns(x.b)));
    /** The lists by name that every pass of a loop puts an item into, but for one that ends the loop: Rust for each. */
    const filled = (b, place) => {
      const own = writes(b), out = new Set(), turns = (b) => b.some((x) => x.k === "continue" || (x.k === "if" && (turns(x.a) || turns(x.b)))), look = (o) => {
        if (!o || typeof o !== "object") return; if (Array.isArray(o)) return o.forEach(look); if (["lam", "for", "while", "cond", "if"].includes(o.k) || ["&&", "||", "??"].includes(o.op)) return;
        if (o.k === "call" && nativeOf(o.f) === "push" && !has(o.f) && o.xs.length === 2 && o.xs[0].k === "var" && !own.has(o.xs[0].n)) out.add(o.xs[0].n); Object.values(o).forEach(look);
      }; for (const x of b) { look(x); if (turns([x])) break; } return [...out].map(place).filter(Boolean);
    };
    /** `while len(xs) < n`, where n is a name, a number or the length of a name, and the loop puts items into xs: room for that many. */
    function goal(x, c) {
      const q = x.c, len = (e) => e.k === "call" && !has(e.f) && nativeOf(e.f) === "len" && !homes(e.f, c.fr, c.sure).length && e.xs.length === 1 && e.xs[0].k === "var"; if (q.k !== "chain" || q.rest.length !== 1 || q.rest[0][0] !== "<" || !len(q.a)) return "";
      const n = q.a.xs[0].n, to = q.rest[0][1], sure = (n) => homes(n, c.fr, c.sure)[0]?.set, puts = (o) => !!o && typeof o === "object" && (Array.isArray(o) ? o.some(puts) : o.k === "call" && nativeOf(o.f) === "push" && !has(o.f) && o.xs[0]?.k === "var" && o.xs[0].n === n || Object.values(o).some(puts));
      if (!sure(n) || !(len(to) && sure(to.xs[0].n) || to.k === "var" && sure(to.n) || to.k === "lit") || !puts(x.b)) return "";
      const [[l, m]] = seg(c.w, () => [read(n, c), ex(to, c)]); return l.t.k === LST && isNum(m) ? `room(${V0(l)}, (${N(m)} - list_len(${L0(l)})).min(4096)); ` : "";
    }
    /** Whether a loop may end before its time, or the function around it, from inside this. */
    const ends = (b) => b.some((x) => ["return", "break"].includes(x.k) || (x.k === "if" && (ends(x.a) || ends(x.b))) || ((x.k === "for" || x.k === "while") && returns(x.b)));
    // A `for` goes over a list that is there already, or a range. Its length is paid for or was, so it ends, and its steps are taken from the fuel at its end. A `while` takes them at each pass.
    // One over a few numbers written out leaves them to what is around it.
    const steps = ([a, b, s = 1]) => (b === undefined ? a : s ? (b - a) / s : 0);
    /** Whether there is no loop in this. */
    const short = (b) => !b.some((x) => x.k === "for" || x.k === "while" || (x.k === "if" && (!short(x.a) || !short(x.b))));
    /** Places of one value that two statements of a list look at, looked at once when nothing in the list changes them. */
    function shared(code, b) {
      const plain = code.replace(/"(?:[^"\\]|\\[^])*"/g, (t) => " ".repeat(t.length)), all = [...plain.matchAll(/let (h\d+) = ((?:places|sure_places|row_places)::<\d+>\((v\d+_\w+), \d+\)); /g)]; if (all.length < 2) return code;
      let deep = 0, at = 0; const first = new Map(), out = []; for (const x of all) { for (; at < x.index; at++) deep += plain[at] === "{" ? 1 : plain[at] === "}" ? -1 : 0; if (deep) continue; const had = first.get(x[2]); if (had && !new RegExp(`\\b${x[3]} = |raw mut ${x[3]}\\b`).test(plain.slice(had.at, at)) && still(x[3], b)) out.push([x[0], x[1], had.h]); else first.set(x[2], { h: x[1], at }); }
      for (const [s, h, had] of out) code = code.replace(s, "").replace(new RegExp(`\\b${h}\\b`, "g"), had); return code;
    }
    const block = (b, c, loop) => shared(listing(b, c, loop), b);
    function listing(b, c, loop) {
      let s = "";
      for (let j = 0; j < b.length; j++) {
        const x = b[j]; c.w.cost++; s += statement(x, c, loop) + "\n";
        if (["return", "break", "continue"].includes(x.k)) return s;
        if (leaves([x])) { const [t, k] = seg(c.w, () => block(b.slice(j + 1), c, loop)); return s + (k ? `w += ${k};\n` : "") + t; }
      }
      return s;
    }
    const inner = (c, fr = c.fr) => ({ ...c, fr, sure: new Set(c.sure) });
    const within = (b, c, loop) => paid(c.w, () => `${block(b, c, loop)}`).replace(/^(?!\{ w \+=)([\s\S]*)$/, "{ $1 }");
    /** How often each name is given a value in a loop's body. A function in it that does so makes the name a shared one, which `tallied` never takes. */
    const writes = (b, m = new Map()) => { const one = (n) => m.set(n, (m.get(n) ?? 0) + 1), to = (t) => (t.k === "list" ? t.xs.forEach(to) : t.k === "var" && one(t.n)); for (const x of b) { if (x.k === "let") names(x.p).forEach(one); else if (x.k === "set") to(x.to); else if (x.k === "if") writes(x.b, writes(x.a, m)); } return m; };
    /** All names that get a value anywhere in this. */
    const changed = (o, ns = new Set()) => { const to = (t) => (t.k === "list" ? t.xs.forEach(to) : t.k === "var" && ns.add(t.n)); if (!o || typeof o !== "object") return ns; if (Array.isArray(o)) { o.forEach((x) => changed(x, ns)); return ns; } if (o.k === "let" || o.k === "for") names(o.p).forEach((n) => ns.add(n)); if (o.k === "for" && o.at) ns.add(o.at); if (o.k === "set") to(o.to); Object.values(o).forEach((x) => changed(x, ns)); return ns; };
    /** `if test { x += 1 }` where nothing else in the loop changes x: the sum is made without a branch, which a processor cannot foresee, and the steps of that branch are paid after the loop, from how far x came. */
    const tallied = (x, q, code, c) => { const to = x.a.length === 1 && !x.b.length && x.a[0].k === "set" && x.a[0].to, v = to && c.tally?.once(to.n) && code.match(/^\{ w \+= (\d+); \{ let n = plus\((v\d+_\w+), 1i64\); \2 = n; \}\s*\}$/); if (!v) return null; c.tally.paid.push([v[2], v[1]]); return `${v[2]} += (${q}) as i64;`; };
    /** A value that a loop never changes, and looks into at places: if it is a text, where its letters are and how many is found once, before the loop, and so before the loops around it that do not change it either. */
    const kinds = (code) => {
      const same = (v) => !new RegExp(`\\b${v} = |raw mut ${v}\\b`).test(code), vs = new Set([...code.matchAll(/\b(?:at\((v\d+_\w+), V::Num\(|letters_of\(&c_(v\d+_\w+)\))/g)].map((x) => x[1] ?? x[2]).filter(same));
      code = code.replace(/let c_(v\d+_\w+) = \1; let u_\1 = letters_of\(&c_\1\); /g, (all, v) => (vs.has(v) ? "" : all)).replace(/\bat\((v\d+_\w+), V::Num\(/g, (all, v) => (vs.has(v) ? `at_known(${v}, u_${v}, V::Num(` : all)).replace(/\blen\((v\d+_\w+)\)\.n\(\)/g, (all, v) => (vs.has(v) ? `len_known(${v}, u_${v})` : all));
      return [[...vs].map((v) => `let c_${v} = ${v}; let u_${v} = letters_of(&c_${v}); `).join(""), code];
    };
    /** Places of a value that the loop never changes, each written out or gone over by a loop further in, are looked at once, before the loop. What is looked at so may turn out not to be needed: looking never stops and costs no steps. */
    function lifted(code, parts) {
      const free = (v) => !new RegExp(`\\b${v} = |raw mut ${v}\\b`).test(code), out = [], held = new Map();
      code = code.replace(/let (h\d+) = (?:places|sure_places|row_places)::<\d+>\((v\d+_\w+), \d+\); /g, (all, h, v) => (free(v) && still(v, parts) ? (out.push(all), "") : all));
      const looks = /\b(at|at_known|item|list_at|list_up)\((v\d+_\w+), (?:u_\w+, )?(?:V::Num\((v\d+_\w+)\)|(v\d+_\w+))\)/g;
      for (const [, f, v, a, b] of code.matchAll(looks)) { const i = a ?? b, q = spans.get(i); if (q && !held.has(`${v} ${i}`) && free(v) && still(v, parts)) { const same = [...held.values()].find((x) => x.v === v && x.q[0] === q[0] && x.q[1] === q[1]); held.set(`${v} ${i}`, same ?? { v, q, h: fresh("h"), sure: f === "item" }); } }
      for (const { v, q, h, sure } of new Set(held.values())) out.push(`let ${h} = ${sure ? "sure_" : shapeOf(owners.get(v)) === "l" ? "row_" : ""}places::<${q[1] - q[0]}>(${v}, ${q[0]}); `);
      return [out.join(""), held.size ? code.replace(looks, (all, f, v, a, b) => { const x = held.get(`${v} ${a ?? b}`); return x ? `${x.h}[(${a ?? b} - ${x.q[0]}) as usize]` : all; }) : code];
    }
    /** Whether nothing in a loop can change what this name's value holds. */
    const still = (id, parts) => { const v = owners.get(id), t = v && T.read(cellOf(v)); return !!t && t.k !== 0 && (!(t.k & (LST | MAP | OPEN)) || quiet(parts, t, true)); };
    function statement(x, c, loop) {
      switch (x.k) {
        case "let": {
          if (x.p.xs && x.e.k === "list" && x.e.xs.length === x.p.xs.length && x.p.xs.every((p) => !p.xs)) { c.w.cost++; const ts = x.e.xs.map((e) => { const t = fresh(), y = ex(e, c); return [t, `let ${t} = ${y.s};`, { ...y, s: t, sure: undefined, lit: undefined }]; }); return `${ts.map((t) => t[1]).join(" ")} ${x.p.xs.map((p, j) => declare(p.n, c, ts[j][2])).join(" ")}`; }
          if (!x.p.xs) { const y = ex(x.e, c); return declare(x.p.n, c, y); }
          if (x.e.k === "call" && x.e.xs.length === 2 && !has(x.e.f) && nativeOf(x.e.f) === "split" && !homes(x.e.f, c.fr, c.sure).length) { c.w.cost++; const [a, b] = x.e.xs.map((y) => ex(y, c)); return pieces(x.p, val("", T.list(x.e, null, type(TXT))), (n, v) => declare(n, c, v), `split_first::<${x.p.xs.length}>(${V(a)}, ${V(b)})`); }
          const t = fresh(), y = ex(x.e, c); return `let ${t} = ${V(y)}; ${bind(x.p, val(t, y.t), (n, v) => declare(n, c, v))}`;
        }
        case "do": {
          const t = fresh(), v = ex(x.e, c), n = x.e.k === "call" && !has(x.e.f) ? nativeOf(x.e.f) : null;
          if ((n === "sort" || n === "reverse") && x.e.xs.length) { const go = `if ${t}.is_list() { ${paid(c.w, () => { const l = ex(x.e.xs[0], c); T.drop(l.t); if (v.t.l && l.t.k & (LST | OPEN)) T.put(l.t, null, number(), T.all(v.t.l)); return `in_place(${V(l)}, ${t})`; })}; }`, hs = homes(x.e.f, c.fr, c.sure); return `let ${t} = ${V(v)}; ${hs.length ? `if !(${V(found(hs, c, val("V::Null", type(NUL))))}).is_fun() { ${go} }` : go}`; }
          return `let _ = ${v.s};`;
        }
        case "return": return `{ return ${leave(c, ex(x.e, c))}; }`;
        case "break": case "continue": return loop ? `${x.k};` : `return ${leave(c, val("V::Null", type(NUL)))};`;
        case "if": { const q = is(x.c, c); return deeper(c, () => { const a = within(x.a, inner(c), loop); return tallied(x, q, a, c) ?? `if ${q} ${a}${x.b.length ? ` else ${within(x.b, inner(c), loop)}` : ""}`; }); }
        case "while": { const rooms = goal(x, c); const [t, k] = seg(c.w, () => is(x.c, c)); const [before, body] = lifted(`w += ${k}; tick(&mut w); if !(${t}) { break; } ${within(x.b, { ...inner(c), nest: (c.nest ?? 0) + 1 }, true)}`, [x.c, x.b]); const [known, code] = kinds(body); return `${rooms}${before}${known}loop { ${code} }`; }
        case "set": {
          if (x.to.k === "list") {
            if (x.e.k === "list" && x.e.xs.length === x.to.xs.length && x.to.xs.every((t) => t.k !== "list")) { c.w.cost++; const ts = x.e.xs.map((e) => { const t = fresh(), y = ex(e, c); return [`let ${t} = ${y.s};`, { ...y, s: t, sure: undefined }]; }); return `${ts.map((t) => t[0]).join(" ")} ${x.to.xs.map((t, j) => store(t, c, () => ts[j][1])).join(" ")}`; }
            const t = fresh(), u = fresh(), y = ex(x.e, c), part = (q, ty, j) => look(val(q, ty), num(`${j}`, number(j, false)), j), spread = (to, v) => { if (to.k !== "list") return store(to, c, () => v); const q = fresh(); return `let ${q} = ${V(v)}; ${to.xs.map((z, j) => spread(z, part(q, v.t, j))).join(" ")}`; };
            return `let ${t} = ${V(y)}; let ${u} = if ${t}.is_list() { add(${t}, V::Null) } else { stop("expected list") }; ${x.to.xs.map((z, j) => spread(z, part(u, y.t.k & OPEN ? y.t : { ...y.t, k: y.t.k & LST || y.t.k }, j))).join(" ")}`;
          }
          if (x.op) return store(x.to, c, null, (old) => { const y = ex(x.e, c), r = arith(x.op, { ...old, sure: undefined }, y, null, c, x); if (x.to.k === "var" ? old.t.hard : old.t.k === NUM) ask(x.e, c); if (y.t.k === NUM && y.t.hard && x.to.k === "var" || x.op !== "+") { ask(x.to, c); ask(x.e, c); } return r; });
          return store(x.to, c, () => ex(x.e, c));
        }
        case "for": {
          const ns = [...new Set([...names(x.p), ...(x.at ? [x.at] : [])])], key = `loop${++loops}`, simple = !x.p.xs, e = x.e, few = short(x.b), wide = x.p.xs?.length ?? 1;
          const range = simple && e.k === "call" && !has(e.f) && nativeOf(e.f) === "range" && !homes(e.f, c.fr, c.sure).length && e.xs.length > 0;
          const some = range && [0, 1, 2].every((j) => !e.xs[j] || isNeg(e.xs[j]) || typeof fixed(e.xs[j]) === "number") && steps(e.xs.map((y) => (isNeg(y) ? -y.a.v : y.v))), untold = few && some !== false && some <= 16;
          const it = fresh("it"), j = fresh("j"); let head, get, end, both, rows, share, from = "0";
          if (range) {
            c.w.cost++; const xs = e.xs.map((y) => ex(y, c)), ns = xs.length <= 3 && xs.map(guessed), up = e.xs.length < 3 || (e.xs[2].k === "lit" && e.xs[2].v > 0), last = e.xs[1], down = !up && isNeg(e.xs[2]); e.xs.forEach((y) => ask(y, c));
            if (ns && ns.every(Boolean)) {
              const [p, q, s] = ns, a = fresh(), lo = q ? p : num("0i64", number(0, false)), hi = q ?? p, floor = down && last && ((last.k === "lit" && last.v >= 0) || (isNeg(last) && last.a.v === 1));
              const known = (z) => Math.min(z.t.mag, TOP), upto = (z) => Math.min(known(z), z.top ?? TOP), t = up && !s ? number(Math.min(Math.max(known(lo), upto(hi) - (hi.t.mag < TOP && !hi.t.neg ? 1 : 0), 0), known(lo) + 2 ** 23), lo.t.neg) : up ? number(Math.max(known(lo), Math.max(upto(hi) - (hi.t.mag < TOP && !hi.t.neg ? 1 : 0), 0)), lo.t.neg) : floor ? number(upto(lo), false) : number(Math.max(known(lo), known(hi)));
              // Counting from 0 or more to no more than x / v.
              const goes = (e) => (e.k === "bin" && e.op === "/" ? [one(e.a, c), one(e.b, c)] : e.k === "call" && e.xs.length === 2 && !has(e.f) && nativeOf(e.f) === "min" && !homes(e.f, c.fr, c.sure).length ? e.xs.map(goes).find((x) => x?.every(Boolean)) : null), most = floor ? e.xs[0] : up && (!q || !lo.t.neg) && (e.xs[1] ?? e.xs[0]), g = most && goes(up && most.k === "bin" && most.op === "+" && most.b.k === "lit" && most.b.v === 1 ? most.a : most), ws = g && changed(x.b);
              if (g && g.every(Boolean) && ![g[0].n, g[1].n, x.p.n].some((n) => ws.has(n))) share = { x: g[0].key, v: g[1].key };
              if (up && !s) { head = `let ${a} = ${N(lo)}; let ${it} = ${N(hi)}; ahead(${a}, ${it}, &mut w);`; get = num(j, t); } else { head = `let ${it} = span_n(${N(lo)}, ${N(hi)}, ${N(s)}, &mut w);`; get = num(`(${it}.0 + ${j} as i64 * ${it}.1)`, t); }
              end = up && !s ? it : `${it}.2`; if (up && !s) from = a;
            } else { head = `let ${it} = span(&[${xs.map(V).join(", ")}]);`; end = `${it}.2 as usize`; get = num(`(${it}.0 + ${j} as i64 * ${it}.1)`, number()); }
          } else {
            const o = ex(e, c), still = quiet(x.b, o.t); if (o.flat) keep(o.flat); ask(e, c, "c"); let t = o.t, s = V(o); if (GUESS && wide > 2 && t.k === OPEN) { guesses++; T.note(t, "l"); s = `a_list(${s})`; t = type(LST, { l: T.anyList, path: t.path }); }
            // With two names it may be a list of pairs, a map, or a place and an item: nothing is learned of the input from that.
            const pairs = wide === 2 && !x.at, items = pairs ? T.each(t) : T.items(t);
            if (t.k === LST && still && (!pairs || items.k === LST || !(items.k & (LST | OPEN)))) {
              const w1 = written(e, o.t, c, x.p), table = fresh("rows"); if (w1) { head = `const ${table}: ${w1[0]} = ${w1[1]}; ${w1[2] ? `w += ${w1[2]};` : ""}`; end = `${table}.len()`; }
              else { head = `let ${it} = items_in(${o.t.k === LST ? L(o) : s}, &mut w);`; end = `${it}.1`; }
              get = { ...val(`*${it}.0.add(${j})`, items), from: T.find(t.l).any ? undefined : cells(T.find(t.l), null) }; if (pairs && items.k !== LST) both = [num(`(${j} as i64)`, number(T.passes, false)), get];
              if (w1) { if (simple) get.s = `${table}[${j}]`; else rows = `${table}[${j}]`; }
            } else {
              const all = simple && t.k === NUM; head = all ? `let ${it} = times(${N(o)});` : simple ? `let ${it} = over(${s}, ${still}, &mut w);` : pairs ? `let ${it} = over_pairs(${s}, ${still});` : `let ${it} = over_parts(${s}, ${still});`; end = all ? it : simple ? `${it}.1` : `${it}.len()`; get = all ? num(`(${j} as i64)`, number(Math.min(t.mag, T.passes), false)) : val(simple ? `*${it}.0.add(${j})` : `${it}.get(${j})`, items);
              if (pairs) { // entries of a map, pairs, or a place and an item, as the value turns out
                const pair = fresh("q"), first = [], second = []; if (t.k & (OPEN | LST | TXT | NUM) && items.k !== LST && items.k) first.push(number(T.passes, false, false)), second.push(items); if (t.m) first.push(T.keys(t)), second.push(T.all(t.m)); if (items.k & (LST | OPEN | TXT)) { first.push(T.at(items, 0, number(0, false))); second.push(T.at(items, 1, number(1, false))); }
                both = [val(`${pair}.0`, t.k === MAP ? T.keys(t) : T.either(...first)), val(`${pair}.1`, t.k === MAP ? T.all(t.m) : T.either(...second))]; both.head = `let ${pair} = ${it}.two(${j});`;
              }
            }
          }
          const fr = frame("for", c.fr, ns, x.key ??= key); fr.writer = c.w; const cc = { ...inner(c, fr), nest: (c.nest ?? 0) + 1 }, set = setter(fr), many = few && !returns(x.b) && writes(x.b); if (untold) cc.few = 16; cc.tally = many ? { once: (n) => many.get(n) === 1 && !ns.includes(n), paid: [] } : null; fr.vars.forEach((v) => define(v, cc)); if (share) shares.set(fr.vars.get(x.p.n).key, share); else if (simple) shares.delete(fr.vars.get(x.p.n).key);
          const b = rows ? pieces(x.p, get, set, rows) : both && x.p.xs.every((p) => !p.xs) ? `${both.head ?? ""} ${set(x.p.xs[0].n, both[0])} ${set(x.p.xs[1].n, both[1])}` : both ? `${both.head ?? ""} ${bind(x.p.xs[0], both[0], set)} ${bind(x.p.xs[1], both[1], set)}` : bind(x.p, get, set);
          const at = x.at ? set(x.at, num(`(${j} as i64)`, number(T.passes, false))) : "";
          // What every pass costs is paid at once for all of them, if that is all they cost and none of them can end the loop.
          let mine = within(x.b, cc, true), each = 0; if (!ends(x.b) && !/\bw\b/.test(mine.replace(/^\{ w \+= \d+; /, ""))) mine = mine.replace(/^\{ w \+= (\d+); /, (all, k) => { each = +k; return "{ "; });
          const [before, body] = lifted(`${b} ${at} ${mine}`, x.b), [known, code] = kinds(body), paid = cc.tally?.paid ?? [];
          if (some > 0 && some <= 8 && e.xs.length < 3 && !(isNeg(e.xs[0])) && !writes(x.b).has(x.p.n)) { const [p, q] = e.xs; spans.set(fr.vars.get(x.p.n).id, q ? [p.v, q.v] : [0, p.v]); }
          // A list made since the loop around this one began, that every pass of this one brings an item to, gets room for all of them before it.
          const rooms = filled(x.b, (n) => { const hs = homes(n, c.fr, c.sure), h = hs[0]; if (!h?.set || ns.includes(n) || (nests.get(h.v.key) ?? 0) < (c.nest ?? 0)) return null; const y = read(n, c); return y.t.k === LST ? V0(y) : null; }).map((v) => `room(${v}, passes(${from}, ${end}).min(1 << 20)); `).join("");
          return `${paid.map(([v]) => `let s_${v} = ${v}; `).join("")}${head} ${each ? `w += ${each} * passes(${from}, ${end}); ` : ""}${rooms}${before}${known}for ${j} in ${from}..${end} { ${code} }${paid.map(([v, k]) => ` w += ${k} * (${v} - s_${v});`).join("")}${untold ? "" : " tick(&mut w);"}`;
        }
      }
      throw new Error(`no statement ${x.k}`);
    }

    // ---- the whole attempt, over and over: until nothing more is learned about its values, and then with what was learned about how they are used
    const start = id; let result, entry;
    /** `turned` takes the functions from last to first: what a long line of calls gives back then goes all the way up in one pass, not one call a pass. */
    const pass = (turned) => {
      id = start; lamCount = 0; guesses = 0; words = 0; flows = []; T.changed = false; const lines = []; emit = (s) => lines.push(s);
      const top = frame("top", null, declared(globals), "top"), gw = writer(null, true); top.writer = gw;
      // The frames of all functions first, since a call gives its values to the names of the one called.
      for (const [n, f] of Object.entries(fns)) { const fr = functionFrame(f.args, f.body, top, fnName(n)); fr.writer = writer(null); heads.set(n, f.args.map((p, j) => (p.xs ? { key: `${fnName(n)} takes ${j}` } : { v: fr.vars.get(p.n) }))); heads.get(n).fr = fr; }
      for (const n of top.vars.keys()) lines.push(`static mut G${m}_${n}: V = V::Unset;`);
      const g = body(gw, top, globals, new Set(), T.cell("top gives"), true);
      // A name given its value by the globals themselves has one in every function, unless a function runs before that.
      const ready = new Set(calm(globals) && !leaves(globals) ? globals.filter((x) => x.k === "let").flatMap((x) => names(x.p)).map((n) => top.vars.get(n).key) : []);
      const main = fns.main, mainArgs = main.args.length, from = (x) => heads.get("main").map((p, j) => { const y = val(x(j), shaped && !j ? T.input() : T.any()); return p.v ? give(p.v, y, taken(p.v)) : (T.join(T.cell(p.key), y.t), V(y)); }).join(", ");
      const [spread, alone] = [mainArgs > 1 ? from((j) => `at(x, V::Num(${j}))`) : "", from((j) => (j ? "V::Null" : "x"))], out = (T.widen(T.read(back("main"))), T.read(back("main"))), all = Object.entries(fns);
      for (const [n, f] of turned ? all.reverse() : all) {
        const ps = heads.get(n), fr = ps.fr, w = fr.writer; if (loose.has(n)) { for (const p of ps) { if (p.v) whole(p.v); T.join(T.cell(p.v ? p.v.key : p.key), open()); } T.escape(back(n)); }
        const shapes = ps.map((p) => (p.v ? taken(p.v) : "v"));
        const s = f.args.map((p, j) => (p.xs ? bind(p, val(`a${j}`, T.read(T.cell(ps[j].key))), setter(fr)) : setter(fr)(p.n, val(`a${j}`, T.read(cellOf(ps[j].v)), shapes[j])))).join(" "), first = f.args.some((p) => p.xs || captured.has(fr.vars.get(p.n).key)) ? 0 : asks(n), t = body(w, fr, f.body, new Set(ready), back(n), false, first), r = RUST[shape(back(n))];
        const names = ps.map((_, j) => `a${j}`), down = calls ? ["d"] : [], takes = [...ps.map((_, j) => `a${j}: ${RUST[shapes[j]]}`), ...(calls ? ["d: i32"] : [])].join(", "), kept = calls && tells(f), go = `${fnName(n)}_in(${[...names, ...down].join(", ")})`;
        lines.push(calls ? `${first ? "#[inline(always)] " : ""}fn ${fnName(n)}(${takes}) -> (${r}, i64) { let d = deeper(d); ${kept ? `let was = tell(d); let r = ${go}; tell(was); r` : go} }` : `${once(n) ? "#[inline(always)]" : "#[inline]"} fn ${fnName(n)}(${takes}) -> (${r}, i64) { ${go} }`, ...(first ? [`#[inline(always)] fn ${fnName(n)}_in(${takes}) -> (${r}, i64) { unsafe { ${s} ${t[0]} ${fnName(n)}_on(${["w", ...names, ...down].join(", ")}) } }`, `#[inline(never)] fn ${fnName(n)}_on(mut w: i64, ${takes}) -> (${r}, i64) { unsafe { ${s} ${locals(fr)} ${t[1]} } }`] : [`${!calls && once(n) ? "#[inline(always)] " : ""}fn ${fnName(n)}_in(${takes}) -> (${r}, i64) { unsafe { ${s} ${locals(fr)} ${t} } }`]));
        if (loose.has(n)) lines.push(`static F${m}_${n}: FnObj = FnObj { code: |_, a| { let g = ${fnName(n)}_in(${[...ps.map((_, j) => `if a.len() > ${j} { a[${j}] } else { V::Null }`), ...(calls ? ["unsafe { DEPTH }"] : [])].join(", ")}); spend(g.1); ${V(val("g.0", null, shape(back(n))))} }, env: std::ptr::null(), args: ${ps.length}, nat: -1 };`);
      }
      const go = (s) => V(val(called("main", s ? [s] : [], "", "0"), null, shape(out)));
      lines.push(`fn main${m}(x: V) -> V { unsafe { ${[...top.vars.keys()].map((n) => `G${m}_${n} = V::Unset;`).join(" ")} ${globals.length ? `globals${m}(); ` : ""}${mainArgs > 1 ? `if x.is_list() { return ${go(spread)}; }` : ""} ${go(alone)} } }`, `fn globals${m}() -> V { unsafe { ${calls ? "let d = 0; " : ""}${g} } }`.slice(0, globals.length ? undefined : 0));
      result = lines.join("\n"); entry = out;
    };
    /** Whether calls may be too deep and have to be counted. They need not be when no function can be running twice at once and the longest way down, functions in place included, stays within the interpreter's
     * limit. A function kept as a value may be called from anywhere, so one is enough to say yes. Only one written in the call of a built-in that runs it is not kept: what it calls is called from there. */
    function circular() {
      const DEEPEST = 400, down = new Map(), state = new Map(); let kept = false;
      /** How many calls are open at once at most while this runs, beside the one it is in. */
      const scan = (o) => {
        if (kept || !o || typeof o !== "object") return 0; const most = (xs) => xs.reduce((n, x) => Math.max(n, scan(x)), 0); if (Array.isArray(o)) return most(o);
        if (o.k === "lam" || (o.k === "var" && has(o.n)) || (o.k === "call" && variables.has(o.f))) { kept = true; return 0; }
        if (o.k === "call") { const own = !has(o.f) && INNER.has(nativeOf(o.f)), n = o.xs.reduce((n, x, j) => Math.max(n, own && j === 1 && x.k === "lam" ? 1 + most(Object.values(x)) : scan(x)), 0); return has(o.f) ? Math.max(n, 1 + depth(o.f)) : n; }
        return most(Object.values(o));
      };
      const depth = (n) => { if (state.get(n) === 1) kept = true; if (state.has(n)) return down.get(n) ?? 0; state.set(n, 1); const d = Math.max(scan(fns[n].args), scan(fns[n].body)); state.set(n, 2); down.set(n, d); return d; };
      return Math.max(scan(globals), ...Object.keys(fns).map((n) => 1 + depth(n))) > DEEPEST || kept;
    }
    /** Whether a function may have others called by a built-in or through a value: those learn from DEPTH how deep they are. */
    const lent = values.length > 0, tells = (f) => lent && (function go(o) { return !!o && typeof o === "object" && (Array.isArray(o) ? o.some(go) : o.k === "lam" || (o.k === "var" && has(o.n)) || (o.k === "call" && (variables.has(o.f) || (!has(o.f) && o.xs.slice(1).some((x) => !(["lit", "neg", "not", "list", "map"].includes(x.k) || x.k === "bin" && "+-*/%".includes(x.op))) && CALLS.has(nativeOf(o.f))))) || Object.values(o).some(go)); })(f.body);
    /** Whether the globals call no function of the program, and no function given as a value. */
    const calm = (o) => !o || typeof o !== "object" || (Array.isArray(o) ? o.every(calm) : o.k !== "lam" && !(o.k === "call" && (has(o.f) || variables.has(o.f))) && !(o.k === "var" && has(o.n)) && Object.values(o).every(calm));
    for (let round = 0; ; round++) {
      flatting = false; flats.clear(); taking.clear(); kept.clear(); writers.clear();
      given = seen?.copy(); T = new Types(near ? NEAR : TOP, passesOf(allowed), given, seen); let n = 0; const settle = () => { do { pass(n > 20 && n % 2 === 1); if (++n > 2000) throw new Error("the types do not settle"); } while (T.changed); }; settle();
      // Which lists may be a byte an item is asked once all types are known: before that, much looks as if it could be anything.
      if (near && T.flagged) { T.slims = true; settle(); }
      // So is which lists need not be made at all.
      if (near) { flatting = true; for (const [key, ws] of writers) { const [e] = ws, t = e && ws.size === 1 && T.read(T.cell(key)); if (t && !kept.has(key) && e.xs.length && e.xs.length <= 8 && t.k === LST && steady(t) && !slim(t)) flats.set(key, e.xs.length); } settle(); }
      // What the program wants from a list it made, it wants from what it puts there.
      for (const [e, c, l, j] of flows) { const r = T.find(l); if (!r.any && cells(r, j).some((q) => q.want)) { learned.p.add(e); ask(e, c); } if (!r.any && cells(r, j).some((q) => q.word)) ask(e, c, "t"); }
      const size = () => (seen?.size ?? 0) + Object.values(learned).reduce((n, x) => n + x.size, 0), was = (given?.size ?? 0) + wary.size + Object.values(asked).reduce((n, x) => n + x.size, 0); asked = Object.fromEntries(["n", "w", "c", "l", "p", "t"].map((k) => [k, new Set(learned[k])])); wary = new Set(learned.wary);
      if (!GUESS || size() === was || round > 8) break;
    }
    if (GUESS === 1 || !guess) { const vs = [...T.cells].filter(([k]) => typeof k === "string" && k.includes("/")); report.names += vs.length; for (const [, x] of vs) report[x.k === NUM ? "numbers" : x.k === BOO ? "bools" : x.k === LST || x.k === MAP || isText(x) ? "lists" : "boxed"]++; report.guesses += guesses; }
    const fits = given?.rust(); if (fits) result += `\npub fn fits(x: V) -> bool { ${fits} }`;
    return { code: result, name: `main${m}`, guesses, near, fits: fits && "fits", plain: !T.mixed && T.plain(entry) };
  }
}
