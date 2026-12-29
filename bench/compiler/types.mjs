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
/** How far a number goes: no further from 0 than `base`, and for each place of the program in `adds`, which adds to a number or takes away from it, as much as that place adds at most, times how often a run may come by it. So a number may go
 * round in a loop, by way of other names, lists and calls, and stay known. No place is come by more than `passes` times: each time takes a step, a run has 3,000,000 unless it is given more, and what the count is behind by is the loops that go on, whose lengths were paid
 * for, an eighth of a step a pass, before they began (lean/Ranges.lean has the sums). */
export const STEPS = 3_000_000, passesOf = (steps) => 2 ** Math.ceil(Math.log2(9 * steps + 400 * 9000));
/** No number of an input is further from 0 than this in the copy of a program that counts on it (rt.rs, `FAR`). Two such numbers multiplied, or one added in each step there is, stay under 2^53. */
export const NEAR = 2 ** 26;
export const type = (k, more) => ({ k, l: null, m: null, mag: 0, neg: false, hard: false, ...more });
/** A number: no further from 0 than `mag`, and maybe below 0 if `neg`. `hard` says the program itself makes it one, which is evidence for what it is held against. */
export const number = (mag = TOP, neg = true, hard = true) => type(NUM, { mag: Math.min(mag, TOP), neg, hard });
export const open = (mag = TOP) => type(OPEN, { mag, neg: true });
export class Types {
  /** `flagged`: some list here might be a byte an item. `slims`: which ones is being asked. */
  slims = false; flagged = false;
  changed = false; cells = new Map(); sites = new Map(); steps = new Map();
  /** Set once something the program made, or a function, may be among OPEN values: then an answer is searched for functions and for lists inside themselves. */
  mixed = false;
  /** Calls of built-ins that may be given a function that is not written there. */
  handed = new Set();
  /** `far`: no number among OPEN values is further from 0. */
  further = 0;
  constructor(far = TOP, passes = passesOf(STEPS)) { this.passes = passes; this.far = far; this.anyList = { any: true, loose: true, wide: true, f: new Map(), r: open(far), tuple: false, min: 0 }; this.anyMap = { any: true, f: new Map(), r: open(far), need: new Set(), order: null, far: 0, further: 0 }; }
  /** Any value of the input, or that the program put among them. */
  any() { return open(this.far); }
  cell(key) { let c = this.cells.get(key); if (!c) this.cells.set(key, c = type(0)); return c; }
  find(r) { while (r.up) r = r.up; return r; }
  mix() { if (!this.mixed) { this.mixed = true; this.changed = true; } }
  /** How far a number goes that starts within `base` and has come by the places `adds`. */
  reaches(base, adds) { if (!adds?.size) return base; let m = base; for (const s of adds) m += this.steps.get(s).by * this.passes; return Math.max(base, Math.min(TOP, m)); }
  /** What a place makes that adds no more than `by` to a number, or takes it away. As long as that number is not seen to go further each time the types are gone over, this is one sum. `few`: how often it may happen each time a loop asks after its steps. */
  step(place, t, by, few, neg, hard) {
    let s = this.steps.get(place); if (!s) this.steps.set(place, s = { seen: -1, times: 0, by: 0, grew: 0, round: false });
    if (by * few > s.by) { s.by = ++s.grew > 8 ? Infinity : by * few; if (s.round) this.changed = true; }
    if (!s.round) { if (t.mag > s.seen) { s.seen = t.mag; s.times++; } if (s.times <= 3) return number(t.mag + by, neg, hard); s.round = true; this.changed = true; }
    const base = t.adds ? t.base : t.mag, adds = new Set([...(t.adds ?? []), place]); return { ...number(this.reaches(base, adds), neg, hard), base, adds };
  }
  /** A type as it is now, to pass on. */
  read(c) { return { k: c.k, l: c.l && this.find(c.l), m: c.m && this.find(c.m), mag: this.reaches(c.mag, c.adds), base: c.mag, adds: c.adds && new Set(c.adds), neg: c.neg, hard: c.hard }; }
  /** `c` may from now on also be what `t` is. `kept` is false for a type that is only being put together. */
  join(c, t, kept = true) {
    const grew = () => { if (kept) this.changed = true; }, k = c.k | t.k;
    if (k & OPEN) { if (c.l || c.m) { this.escape(c, false); c.l = c.m = null; grew(); } this.escape(t, false); if (k & (FUN | DSC)) this.mix(); }
    else { if (t.l) { if (!c.l) { c.l = this.find(t.l); grew(); } else this.unify(c.l, t.l, "list"); } if (t.m) { if (!c.m) { c.m = this.find(t.m); grew(); } else this.unify(c.m, t.m, "map"); } }
    if (k !== c.k) { c.k = k; grew(); }
    const base = t.adds?.size ? t.base : t.mag; if (base > c.mag) { c.grew = (c.grew ?? 0) + 1; c.mag = c.grew > 12 ? Math.max(TOP, base) : base; grew(); }
    if (t.adds) for (const s of t.adds) if (!c.adds?.has(s)) { (c.adds ??= new Set()).add(s); grew(); }
    if (t.neg && !c.neg) { c.neg = true; grew(); }
    if (t.hard && !c.hard) { c.hard = true; grew(); }
    if (t.word) c.word = true; if (t.want) c.want = true; // the program was seen to use this place as a number
    return c;
  }
  either(...ts) { const out = type(0); for (const t of ts) this.join(out, t, false); return this.read(out); }
  unify(a, b, what) {
    a = this.find(a); b = this.find(b); if (a === b) return; if (b.any) [a, b] = [b, a];
    b.up = a; this.changed = true; if (b.moves) a.moves = true; if (b.loose) a.loose = true; if (b.wide) a.wide = true; if (a.any) { this.mix(); for (const c of [...b.f.values(), b.r]) this.reach(this.read(c)); }
    if (what === "list") {
      const min = a.any ? 0 : Math.min(a.min, b.min), f = [...b.f];
      if (a.tuple && b.tuple) { a.min = min; for (const [i, c] of f) this.join(this.field(a, i), this.whole(c)); } else { this.spread(a); for (const [, c] of f) this.join(this.find(a).r, this.whole(c)); }
    } else {
      if (a.any) this.reach({ mag: b.far }); else if (b.far > a.far) a.far = b.far;
      a.need = new Set([...a.need].filter((k) => b.need.has(k))); if (a.order !== b.order) a.order = null;
      for (const [i, c] of [...b.f]) this.join(a.any ? a.r : this.field(a, i), this.whole(c));
    }
    this.join(this.find(a).r, this.whole(b.r));
  }
  field(r, i) { let c = r.f.get(i); if (!c) r.f.set(i, c = type(0)); return c; }
  /** Items of this region may move, or its lists get shorter: every item may be at every place. */
  spread(l) { l = this.find(l); if (!l.tuple && !l.f.size && !l.min) return; l.tuple = false; l.min = 0; this.changed = true; const f = [...l.f.values()]; l.f = new Map(); for (const c of f) this.join(this.find(l).r, this.whole(c)); }
  /** Something that knows lists only as words may look at this, and at all the lists in it. */
  widen(t, seen = new Set()) { if (!t || !this.slims) return; for (let g of [t.l, t.m]) if (g && !seen.has(g = this.find(g))) { seen.add(g); if (!g.wide) { g.wide = true; this.changed = true; } for (const c of [...g.f.values(), g.r]) this.widen(c, seen); } }
  /** Numbers of this type may now lie among OPEN values. */
  reach(t) { if (t.mag > this.far) { this.far = ++this.further > 3 ? TOP : t.mag; this.changed = true; } }
  /** What this holds may now be reached, and changed, by code that is not followed. */
  escape(t, placed = true) { if (placed) this.reach(t); if (t.k & (FUN | DSC)) this.mix(); if (t.l) this.unify(t.l, this.anyList, "list"); if (t.m) this.unify(t.m, this.anyMap, "map"); }
  /** A kept type as it is, to go into another: what it was seen to be used as goes along. */
  whole(c) { return { ...this.read(c), want: c.want, word: c.word }; }
  // ---- regions, one for each place in the program that makes a list or a map
  site(node, tag, make) { let s = this.sites.get(node); if (!s) this.sites.set(node, s = {}); return this.find(s[tag] ??= make()); }
  /** A new list: `items` as they are written, or `item` for a list of any length. `close`: it is made with all its room at once, so its items come right after it (`H` in rt.rs). */
  list(node, items, item, tag = "list", close = tag === "list" && !!items) {
    const fixed = !!items && items.length <= 8; this.site(node, tag, () => ({ f: new Map(), r: type(0), tuple: fixed, min: fixed ? items.length : 0, loose: !close, wide: tag !== "flags" })); if (tag === "flags") this.flagged = true; const r = () => this.site(node, tag); if (!close && !r().loose) { r().loose = true; this.changed = true; }
    (items ?? []).forEach((t, i) => this.join(r().tuple ? this.field(r(), i) : r().r, t)); if (item) this.join(r().r, item); return type(LST, { l: r() });
  }
  /** A new map: `entries` with the keys written out (null for one that is not), or `item` for the values of any keys. */
  map(node, entries = [], item, tag = "map") {
    const ks = entries.map(([k]) => k), fixed = ks.length > 0 && ks.every((k) => typeof k === "string") && new Set(ks).size === ks.length;
    this.site(node, tag, () => ({ f: new Map(), r: type(0), need: new Set(fixed ? ks : []), order: fixed ? JSON.stringify(ks) : null, far: item || ks.some((k) => typeof k !== "string") ? TOP : 0, further: 0 })); const r = () => this.site(node, tag);
    for (const [k, t] of entries) this.join(typeof k === "string" && !r().any ? this.field(r(), k) : r().r, t); if (item) this.join(r().r, item); return type(MAP, { m: r() });
  }
  all(r) { r = this.find(r); return this.either(...[...r.f.values(), r.r].map((c) => this.read(c)), ...(r.any ? [this.any()] : [])); }
  // ---- what comes out of a value
  /** The kinds behind an index. `i` is a number or a text written out, or null when it is only known while running; `it` is the type of the index. */
  at(t, i, it) {
    if (t.k & OPEN) return this.any(); const out = [];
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
    if (t.k & OPEN) return this.any(); const out = [];
    if (t.k & LST) out.push(this.all(t.l)); if (t.k & TXT) out.push(type(LET)); if (t.k & MAP) out.push(this.keys(t)); if (t.k & NUM) out.push(number(t.mag, false)); return this.either(...out);
  }
  /** The keys of a map: texts, and numbers that go no further than what the program wrote at. An input's own are all texts. */
  keys(t) { return t.k & OPEN || !t.m ? this.any() : open(this.find(t.m).any ? this.far : this.find(t.m).far); }
  key(m, it) { const mag = !it || it.k & ~(TXT | BOO) ? it?.mag ?? TOP : 0, far = it && it.k & LST ? TOP : mag; if (m.any) this.reach({ mag: far }); else if (far > m.far) { m.far = ++m.further > 6 ? Math.max(TOP, far) : far; this.changed = true; } }
  /** A value is written at an index. */
  put(t, i, it, v) {
    const loose = () => { this.escape(v); if (v.k & (OPEN | LST | MAP)) this.mix(); };
    if (t.k & OPEN) { loose(); if (typeof i !== "string") this.key(this.anyMap, it); }
    if (t.l) { const l = this.find(t.l); if (l.any) loose(); else if (l.tuple && typeof i === "number" && i >= 0 && i < l.min) this.join(this.field(l, i), v); else if (l.tuple && inside(it, l)) { for (const c of [...l.f.values()]) this.join(c, v); } else { this.spread(l); this.join(this.find(l).r, v); } }
    if (t.m) { const m = this.find(t.m); if (m.any) loose(); else this.join(typeof i === "string" ? this.field(m, i) : m.r, v); if (typeof i !== "string") this.key(this.find(t.m), it); if (typeof i !== "string" && (!it || it.k & LST)) this.mix(); }
  }
  /** Lists of this value may get longer or shorter after they are made. While none of a region ever does, where its items are and how many is looked up once for each name. */
  move(t) { for (const l of [t.l && this.find(t.l), t.k & OPEN && this.anyList]) if (l && !l.moves) { l.moves = true; this.changed = true; } }
  /** Something is taken out of a list or a map. */
  drop(t) { this.move(t); if (t.l) this.spread(t.l); if (t.m) { const m = this.find(t.m); if (m.need.size || m.order !== null) { m.need = new Set(); m.order = null; this.changed = true; } } }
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
