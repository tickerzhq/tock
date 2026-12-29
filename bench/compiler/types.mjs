// What the compiler can prove about the values of a program before it runs.
//
// A type says which kinds a value may have, and for lists and maps which *region* it belongs to: every list that may ever be in the same place as another
// shares a region with it, so a write through one name is seen through all of them. A region of lists knows the kind of its items, place by place while
// nothing moves them (`[n, price]` stays a pair), and how short its lists can be. A region of maps knows the kind behind each key written out in the program,
// and the order those keys were written in. Types only ever grow, so going over the program until nothing changes ends, and what is left is proven.
//
// Input is OPEN: any JSON value. So is all that the rules here do not follow. Whatever is put where OPEN values live is OPEN from then on (`escape`).
export const NUL = 1, BOO = 2, NUM = 4, LST = 16, MAP = 32, FUN = 64, DSC = 128;
/** A text that lies in its word (see rt.rs), as every single letter does, and one that may not. Two values are the same exactly when their words are if one of them is surely no other text, no list and no map. */
export const LET = 8, TXT = LET | 1024;
export const isText = (t) => t.k !== 0 && !(t.k & ~TXT);
/** null because there was nothing at that place, not because the program wrote null. */
export const MISS = 256, OPEN = 512;
export const TOP = 2 ** 53 - 1;
/** Counters: a name that only gets numbers written out, or itself and a small number more or less, stays below this in any run the step limit allows. */
const COUNTED = 2 ** 49, SMALL = 1024;
export const type = (k, more) => ({ k, l: null, m: null, mag: 0, neg: false, hard: false, ...more });
/** A number: no further from 0 than `mag`, and maybe below 0 if `neg`. `hard` says the program itself makes it one, which is evidence for what it is held against. */
export const number = (mag = TOP, neg = true, hard = true) => type(NUM, { mag: Math.min(mag, TOP), neg, hard });
export const open = () => type(OPEN, { mag: TOP, neg: true });
/** Whether adding this much to a name keeps it a counter. */
export const small = (t) => t.k === NUM && t.mag <= SMALL;

export class Types {
  changed = false; cells = new Map(); sites = new Map();
  /** Set once something the program made, or a function, may be among OPEN values: then an answer is searched for functions and for lists inside themselves. */
  mixed = false;
  /** Calls of built-ins that may be given a function that is not written there. */
  handed = new Set();
  anyList = { any: true, f: new Map(), r: open(), tuple: false, min: 0 };
  anyMap = { any: true, f: new Map(), r: open(), need: new Set(), order: null };
  cell(key) { let c = this.cells.get(key); if (!c) this.cells.set(key, c = type(0)); return c; }
  find(r) { while (r.up) r = r.up; return r; }
  mix() { if (!this.mixed) { this.mixed = true; this.changed = true; } }
  /** A type as it is now, to pass on. */
  read(c) { return { k: c.k, l: c.l && this.find(c.l), m: c.m && this.find(c.m), mag: c.counts ? Math.min(TOP, c.mag + COUNTED) : c.mag, neg: c.neg, hard: c.hard }; }
  /** `c` may from now on also be what `t` is. `kept` is false for a type that is only being put together. */
  join(c, t, kept = true) {
    const grew = () => { if (kept) this.changed = true; }, k = c.k | t.k;
    if (k & OPEN) { if (c.l || c.m) { this.escape(c); c.l = c.m = null; grew(); } this.escape(t); if (k & (FUN | DSC)) this.mix(); }
    else { if (t.l) { if (!c.l) { c.l = this.find(t.l); grew(); } else this.unify(c.l, t.l, "list"); } if (t.m) { if (!c.m) { c.m = this.find(t.m); grew(); } else this.unify(c.m, t.m, "map"); } }
    if (k !== c.k) { c.k = k; grew(); }
    if (t.counts) { if (!c.counts) { c.counts = true; grew(); } } else if (t.mag > c.mag) { c.grew = (c.grew ?? 0) + 1; c.mag = c.grew > 6 ? TOP : t.mag; grew(); }
    if (t.neg && !c.neg) { c.neg = true; grew(); }
    if (t.hard && !c.hard) { c.hard = true; grew(); }
    if (t.word) c.word = true; if (t.want) c.want = true; // the program was seen to use this place as a number
    return c;
  }
  either(...ts) { const out = type(0); for (const t of ts) this.join(out, t, false); return this.read(out); }
  unify(a, b, what) {
    a = this.find(a); b = this.find(b); if (a === b) return; if (b.any) [a, b] = [b, a];
    b.up = a; this.changed = true; if (a.any) this.mix();
    if (what === "list") {
      const min = a.any ? 0 : Math.min(a.min, b.min), f = [...b.f];
      if (a.tuple && b.tuple) { a.min = min; for (const [i, c] of f) this.join(this.field(a, i), this.whole(c)); } else { this.spread(a); for (const [, c] of f) this.join(this.find(a).r, this.whole(c)); }
    } else {
      a.need = new Set([...a.need].filter((k) => b.need.has(k))); if (a.order !== b.order) a.order = null;
      for (const [i, c] of [...b.f]) this.join(a.any ? a.r : this.field(a, i), this.whole(c));
    }
    this.join(this.find(a).r, this.whole(b.r));
  }
  field(r, i) { let c = r.f.get(i); if (!c) r.f.set(i, c = type(0)); return c; }
  /** Items of this region may move, or its lists get shorter: every item may be at every place. */
  spread(l) { l = this.find(l); if (!l.tuple && !l.f.size && !l.min) return; l.tuple = false; l.min = 0; this.changed = true; const f = [...l.f.values()]; l.f = new Map(); for (const c of f) this.join(this.find(l).r, this.whole(c)); }
  /** What this holds may now be reached, and changed, by code that is not followed. */
  escape(t) { if (t.k & (FUN | DSC)) this.mix(); if (t.l) this.unify(t.l, this.anyList, "list"); if (t.m) this.unify(t.m, this.anyMap, "map"); }
  /** A kept type as it is, to go into another: what it was seen to be used as goes along, and a counter's reach goes in with the rest. */
  whole(c) { return { ...this.read(c), want: c.want, word: c.word }; }
  /** Whether everything that `at` finds at this index is in the one place that `put` writes to. A number there that only ever grows by a little from what it was is then a counter, as a name would be. */
  alone(t, i) {
    if (t.k === LST) { const l = this.find(t.l); return !l.any && (l.tuple ? typeof i === "number" && i >= 0 && i < l.min && l.r.k === 0 : l.f.size === 0); }
    if (t.k === MAP) { const m = this.find(t.m); return !m.any && (typeof i === "string" ? m.r.k === 0 : m.f.size === 0); } return false;
  }
  // ---- regions, one for each place in the program that makes a list or a map
  site(node, tag, make) { let s = this.sites.get(node); if (!s) this.sites.set(node, s = {}); return this.find(s[tag] ??= make()); }
  /** A new list: `items` as they are written, or `item` for a list of any length. */
  list(node, items, item, tag = "list") {
    const fixed = !!items && items.length <= 8; this.site(node, tag, () => ({ f: new Map(), r: type(0), tuple: fixed, min: fixed ? items.length : 0 })); const r = () => this.site(node, tag);
    (items ?? []).forEach((t, i) => this.join(r().tuple ? this.field(r(), i) : r().r, t)); if (item) this.join(r().r, item); return type(LST, { l: r() });
  }
  /** A new map: `entries` with the keys written out (null for one that is not), or `item` for the values of any keys. */
  map(node, entries = [], item, tag = "map") {
    const ks = entries.map(([k]) => k), fixed = ks.length > 0 && ks.every((k) => typeof k === "string") && new Set(ks).size === ks.length;
    this.site(node, tag, () => ({ f: new Map(), r: type(0), need: new Set(fixed ? ks : []), order: fixed ? JSON.stringify(ks) : null })); const r = () => this.site(node, tag);
    for (const [k, t] of entries) this.join(typeof k === "string" && !r().any ? this.field(r(), k) : r().r, t); if (item) this.join(r().r, item); return type(MAP, { m: r() });
  }
  all(r) { r = this.find(r); return this.either(...[...r.f.values(), r.r].map((c) => this.read(c))); }
  // ---- what comes out of a value
  /** The kinds behind an index. `i` is a number or a text written out, or null when it is only known while running; `it` is the type of the index. */
  at(t, i, it) {
    if (t.k & OPEN) return open(); const out = [];
    if (t.k & LST) {
      const l = this.find(t.l), known = typeof i === "number" && l.tuple;
      if (known) { if (l.f.has(i)) out.push(this.read(l.f.get(i))); out.push(this.read(l.r)); } else out.push(this.all(l));
      if (!(known ? i >= 0 && i < l.min : inside(it, l))) out.push(type(MISS)); if (typeof i !== "number" && it?.k !== NUM) out.push(number());
    }
    if (t.k & MAP) { const m = this.find(t.m); if (typeof i === "string" && !m.any) { if (m.f.has(i)) out.push(this.read(m.f.get(i))); out.push(this.read(m.r)); if (!m.need.has(i)) out.push(type(MISS)); } else out.push(this.all(m), type(MISS)); }
    if (t.k & TXT) { out.push(type(LET | MISS)); if (typeof i !== "number" && it?.k !== NUM) out.push(number()); }
    if (t.k & ~(LST | MAP | TXT)) out.push(type(MISS));
    return this.either(...out);
  }
  /** What a loop over a value gives. */
  items(t) {
    if (t.k & OPEN) return open(); const out = [];
    if (t.k & LST) out.push(this.all(t.l)); if (t.k & TXT) out.push(type(LET)); if (t.k & MAP) out.push(open()); if (t.k & NUM) out.push(number(t.mag, false)); return this.either(...out);
  }
  /** A value is written at an index. */
  put(t, i, it, v) {
    const loose = () => { this.escape(v); if (v.k & (OPEN | LST | MAP)) this.mix(); };
    if (t.k & OPEN) loose();
    if (t.l) { const l = this.find(t.l); if (l.any) loose(); else if (l.tuple && typeof i === "number" && i >= 0 && i < l.min) this.join(this.field(l, i), v); else if (l.tuple && inside(it, l)) { for (const c of [...l.f.values()]) this.join(c, v); } else { this.spread(l); this.join(this.find(l).r, v); } }
    if (t.m) { const m = this.find(t.m); if (m.any) loose(); else this.join(typeof i === "string" ? this.field(m, i) : m.r, v); if (typeof i !== "string" && (!it || it.k & LST)) this.mix(); }
  }
  /** Something is taken out of a list or a map. */
  drop(t) { if (t.l) this.spread(t.l); if (t.m) { const m = this.find(t.m); if (m.need.size || m.order !== null) { m.need = new Set(); m.order = null; this.changed = true; } } }
  /** The place of a key among a map's entries, when every map of the region was written out with the same keys in the same order. */
  slot(t, key) { if (t.k !== MAP) return -1; const m = this.find(t.m); return m.any || m.order === null || !m.need.has(key) ? -1 : JSON.parse(m.order).indexOf(key); }
  /** Whether a value of this type surely holds no function and is not inside itself. Each region is gone over once: `over` are those on the way here, `done` those found to be plain. */
  plain(t, over = new Set(), done = new Set()) {
    if (t.k & (FUN | DSC)) return false;
    for (const x of [t.l, t.m]) if (x) {
      const r = this.find(x); if (r.any || done.has(r)) continue; if (over.has(r)) return false;
      over.add(r); for (const c of [...r.f.values(), r.r]) if (!this.plain(c, over, done)) return false; over.delete(r); done.add(r);
    }
    return true;
  }
}
/** Whether an index of this type is always inside the lists of a region. */
export const inside = (it, l) => !!it && it.k === NUM && !it.neg && it.mag < l.min;
