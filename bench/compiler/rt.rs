//! What a compiled tock program runs on. Values are 16 bytes and are copied, never counted: everything a run makes lives in one arena
//! that is thrown away whole at the end. Texts are UTF-16 units as in the interpreter, one byte each while they all fit in one.
//! Every rule here is the interpreter's. Any stop is a panic with a message, and the program's next `main` is then tried.
//! Functions that say "only for" trust what types.mjs proved about their values and do not look again.
#![allow(static_mut_refs, clippy::missing_safety_doc)]
use std::cmp::Ordering;
use std::ptr::{copy, copy_nonoverlapping};
pub use std::sync::atomic::AtomicBool as Flag;
use std::sync::atomic::Ordering::Relaxed;

/// A value: what it is in the low byte of `t`, with a text's width in the second byte and its length in the upper half, and the rest in `p`.
/// Two whole words, so that a value stays in registers. `k` gives it as a `K`, to match on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct V { t: u64, p: u64 }
#[derive(Clone, Copy)]
pub enum K { Unset, Null, Bool(bool), Num(i64), Text(bool, u32, *const u8), List(*mut ListObj), Map(*mut MapObj), Fun(*const FnObj), Desc(*const V) }
use K::*;
const NUM: u64 = 3;
const TEXT: u64 = 4;
const TEXT1: u64 = TEXT | 1 << 32;
const LIST: u64 = 5;
#[allow(non_snake_case, non_upper_case_globals)]
impl V {
    pub const Unset: V = V { t: 0, p: 0 };
    pub const Null: V = V { t: 1, p: 0 };
    #[inline(always)] pub const fn Bool(b: bool) -> V { V { t: 2, p: b as u64 } }
    #[inline(always)] pub const fn Num(n: i64) -> V { V { t: NUM, p: n as u64 } }
    /// A text of one letter always points into `ONE`, so two of them are the same when their two words are.
    #[inline(always)] fn Text(wide: bool, n: u32, p: *const u8) -> V { let p = if n == 1 && !wide { unsafe { ONE.as_ptr().add(*p as usize) } } else { p }; V { t: TEXT | (wide as u64) << 8 | (n as u64) << 32, p: p as u64 } }
    #[inline(always)] pub fn List(l: *mut ListObj) -> V { V { t: LIST, p: l as u64 } }
    #[inline(always)] pub fn Map(m: *mut MapObj) -> V { V { t: 6, p: m as u64 } }
    #[inline(always)] pub fn Fun(f: *const FnObj) -> V { V { t: 7, p: f as u64 } }
    #[inline(always)] fn Desc(v: *const V) -> V { V { t: 8, p: v as u64 } }
    #[inline(always)]
    pub fn k(self) -> K {
        let p = self.p;
        match self.t as u8 { 0 => Unset, 1 => Null, 2 => Bool(p != 0), 3 => Num(p as i64), 4 => Text(self.t & 256 != 0, (self.t >> 32) as u32, p as *const u8), 5 => List(p as *mut ListObj), 6 => Map(p as *mut MapObj), 7 => Fun(p as *const FnObj), _ => Desc(p as *const V) }
    }
    #[inline(always)] pub fn is_fun(self) -> bool { self.t == 7 }
    #[inline(always)] pub fn is_list(self) -> bool { self.t == LIST }
    #[inline(always)] fn is_text(self) -> bool { self.t as u8 == TEXT as u8 }
    #[inline(always)] pub fn is_null(self) -> bool { self.t == 1 }
    /// Only for a number, or a null, which holds 0.
    #[inline(always)] pub fn n(self) -> i64 { self.p as i64 }
    /// Only for a bool.
    #[inline(always)] pub fn b(self) -> bool { self.p != 0 }
    #[inline(always)] fn list_at(self) -> *mut ListObj { self.p as *mut ListObj }
}
/// Whether both are numbers, in one comparison.
#[inline(always)]
fn nums(a: V, b: V) -> bool { (a.t ^ NUM) | (b.t ^ NUM) == 0 }
pub struct ListObj { ptr: *mut V, len: u32, cap: u32 }
#[derive(Clone, Copy)]
pub struct Ent { k: V, v: V }
/// `mask` is 0 while there is no index.
pub struct MapObj { ents: *mut Ent, used: u32, cap: u32, live: u32, idx: *mut u32, mask: u32 }
pub type Env = *const *mut V;
pub struct FnObj { pub code: fn(Env, &[V]) -> V, pub env: Env, pub args: u32, pub nat: i32 }
unsafe impl Sync for FnObj {}

pub static mut FUEL: i64 = 0;
pub static mut DEPTH: i32 = 0;
/// Whether any input so far went deeper than 1,000 levels.
static mut DEEP: bool = false;
/// Something the interpreter does that compiled code does not. It is reported as such and never taken for a stop.
pub struct Unsupported(pub &'static str);
#[cold] #[inline(never)]
pub fn stop(why: &'static str) -> ! { std::panic::resume_unwind(Box::new(why)) }
/// `stop` where a value is wanted.
#[inline(always)]
pub fn never(why: &'static str) -> V { stop(why) }
#[cold] #[inline(never)]
pub fn unsupported(why: &'static str) -> ! { std::panic::resume_unwind(Box::new(Unsupported(why))) }
/// The input is not what the code guessed. The run starts again in code that guesses nothing.
struct Wrong;
#[cold] #[inline(never)]
fn wrong() -> ! { std::panic::resume_unwind(Box::new(Wrong)) }
#[inline(always)] pub fn a_number(v: V) -> i64 { if v.t == NUM { v.p as i64 } else { wrong() } }
/// Null holds 0, and is 0 in arithmetic.
#[inline(always)] pub fn number_or_null(v: V) -> V { if v.t == NUM || v.t == 1 { v } else { wrong() } }
#[inline(always)] pub fn a_list(v: V) -> V { if v.t == LIST { v } else { wrong() } }
/// Something, not nothing.
#[inline(always)] pub fn there(v: V) -> V { if v.t != 1 { v } else { wrong() } }
#[inline(always)]
pub fn spend(n: i64) { unsafe { FUEL -= n; if FUEL < 0 { stop("too long") } } }
/// Compiled code adds up its own steps in `w` and takes them from the fuel now and then: here at each pass of a loop, and in `done` when a function ends.
/// So a program that runs out stops a little later than it would step by step, and one that does not run out is never stopped.
#[inline(always)]
pub fn tick(w: &mut i64) { if *w > 1000 { spend(*w); *w = 0 } }
#[inline(always)]
pub fn done<T>(w: i64, v: T) -> T { spend(w); v }
#[inline(always)]
pub fn enter() { unsafe { DEPTH += 1; if DEPTH > 400 { stop("too deep") } } }
#[inline(always)]
pub fn leave() { unsafe { DEPTH -= 1 } }

// ---- the arena
// Before the first use the arena is an empty one here, so its two ends always point at something.
static mut NONE: [u128; 1] = [0];
static mut CUR: *mut u8 = &raw mut NONE as *mut u8;
static mut END: *mut u8 = &raw mut NONE as *mut u8;
static mut CHUNKS: Vec<(*mut u8, usize)> = Vec::new();
const LIMIT: usize = 3 << 30;
#[cold] #[inline(never)]
fn more(size: usize) -> *mut u8 {
    unsafe {
        let total: usize = CHUNKS.iter().map(|c| c.1).sum();
        let n = (size + 64).max(1 << 20).max(total.min(1 << 28));
        if total + n > LIMIT { stop("out of memory") }
        let p = std::alloc::alloc(std::alloc::Layout::from_size_align_unchecked(n, 16));
        if p.is_null() { stop("out of memory") }
        CHUNKS.push((p, n)); CUR = p.add((size + 15) & !15); END = p.add(n); p
    }
}
#[inline(always)]
fn raw(size: usize) -> *mut u8 {
    unsafe { let gap = (CUR as usize).wrapping_neg() & 15; if (END as usize - CUR as usize) < gap + size { return more(size) } let p = CUR.add(gap); CUR = p.add(size); p }
}
/// Room for bytes, not aligned, so that texts can grow in place at the end of the arena.
#[inline(always)]
fn raw_bytes(size: usize) -> *mut u8 { unsafe { let p = CUR; if (END as usize - p as usize) < size { let q = more(size); CUR = q.add(size); return q } CUR = p.add(size); p } }
#[inline(always)]
fn put<T>(x: T) -> *mut T { let p = raw(std::mem::size_of::<T>()) as *mut T; unsafe { p.write(x) }; p }
/// Everything made so far is gone. Nothing may be used after this.
pub unsafe fn reset() {
    unsafe {
        while CHUNKS.len() > 1 { let (p, n) = if CHUNKS[0].1 < CHUNKS[1].1 { CHUNKS.remove(0) } else { CHUNKS.pop().unwrap() }; std::alloc::dealloc(p, std::alloc::Layout::from_size_align_unchecked(n, 16)); }
        if let Some(&(p, n)) = CHUNKS.first() { CUR = p; END = p.add(n) }
    }
}
#[inline(always)]
pub fn cell(v: V) -> *mut V { put(v) }
pub fn envs(cells: &[*mut V]) -> Env { let p = raw(cells.len() * 8) as *mut *mut V; unsafe { copy_nonoverlapping(cells.as_ptr(), p, cells.len()) }; p }
#[inline]
pub fn lambda(code: fn(Env, &[V]) -> V, env: Env, args: u32) -> V { V::Fun(put(FnObj { code, env, args, nat: -1 })) }

// ---- texts
static ONE: [u8; 256] = { let mut a = [0u8; 256]; let mut i = 0; while i < 256 { a[i] = i as u8; i += 1 } a };
#[inline(always)]
pub fn lit(s: &'static [u8]) -> V { V::Text(false, s.len() as u32, s.as_ptr()) }
#[inline(always)]
unsafe fn b8<'a>(n: u32, p: *const u8) -> &'a [u8] { unsafe { std::slice::from_raw_parts(p, n as usize) } }
#[inline(always)]
unsafe fn unit(w: bool, p: *const u8, i: usize) -> u16 { unsafe { if w { (p as *const u16).add(i).read_unaligned() } else { *p.add(i) as u16 } } }
fn units(v: V) -> Vec<u16> { match v.k() { Text(w, n, p) => (0..n as usize).map(|i| unsafe { unit(w, p, i) }).collect(), _ => unreachable!() } }
fn bytes(s: &[u8]) -> V { let p = raw_bytes(s.len()); unsafe { copy_nonoverlapping(s.as_ptr(), p, s.len()) }; V::Text(false, s.len() as u32, p) }
pub fn from_units(u: &[u16]) -> V {
    if u.iter().all(|&x| x < 256) { let p = raw_bytes(u.len()); for (i, &x) in u.iter().enumerate() { unsafe { *p.add(i) = x as u8 } } return V::Text(false, u.len() as u32, p) }
    let p = raw_bytes(u.len() * 2); unsafe { copy_nonoverlapping(u.as_ptr() as *const u8, p, u.len() * 2) }; V::Text(true, u.len() as u32, p)
}
pub fn from_str(s: &str) -> V { if s.is_ascii() { bytes(s.as_bytes()) } else { from_units(&s.encode_utf16().collect::<Vec<_>>()) } }
#[inline(always)]
pub fn one(u: u8) -> V { V { t: TEXT1, p: unsafe { ONE.as_ptr().add(u as usize) } as u64 } }
#[inline(always)]
fn chr1(u: u16) -> V { if u < 256 { V::Text(false, 1, unsafe { ONE.as_ptr().add(u as usize) }) } else { from_units(&[u]) } }
/// Units a to b of a text. No copy: texts never change. A part of a wide text that fits in bytes becomes one of bytes.
#[inline]
fn part(v: V, a: usize, b: usize) -> V {
    match v.k() { Text(false, _, p) => V::Text(false, (b - a) as u32, unsafe { p.add(a) }), Text(true, _, _) => from_units(&units(v)[a..b]), _ => unreachable!() }
}
pub fn concat(a: V, b: V) -> V {
    let (Text(wa, na, pa), Text(wb, nb, pb)) = (a.k(), b.k()) else { unreachable!() };
    if na == 0 { return b } if nb == 0 { return a }
    if wa || wb { let mut u = units(a); u.extend(units(b)); return from_units(&u) }
    let (x, y) = (na as usize, nb as usize);
    unsafe {
        // a text at the end of the arena grows where it is
        if pa.add(x) == CUR as *const u8 && (END as usize - CUR as usize) >= y { copy_nonoverlapping(pb, CUR, y); CUR = CUR.add(y); return V::Text(false, na + nb, pa) }
        let p = raw_bytes(x + y); copy_nonoverlapping(pa, p, x); copy_nonoverlapping(pb, p.add(x), y); V::Text(false, na + nb, p)
    }
}
fn num_text(n: i64) -> V {
    if (0..10).contains(&n) { return chr1(48 + n as u16) }
    let mut b = [0u8; 20]; let (mut i, mut m) = (20, n.unsigned_abs());
    while m > 0 { i -= 1; b[i] = 48 + (m % 10) as u8; m /= 10 } if n < 0 { i -= 1; b[i] = b'-' }
    bytes(&b[i..])
}
/// Most texts are short, and are held against each other in two overlapping words without a call.
#[inline(always)]
unsafe fn same_bytes(p: *const u8, q: *const u8, n: usize) -> bool {
    unsafe {
        let w8 = |i: usize| (p.add(i) as *const u64).read_unaligned() ^ (q.add(i) as *const u64).read_unaligned();
        let w4 = |i: usize| (p.add(i) as *const u32).read_unaligned() ^ (q.add(i) as *const u32).read_unaligned();
        if n == 0 { return true } if *p != *q { return false }
        if n > 16 { return b8(n as u32, p) == b8(n as u32, q) }
        if n >= 8 { return w8(0) | w8(n - 8) == 0 }
        if n >= 4 { return w4(0) | w4(n - 4) == 0 }
        (*p.add(n / 2) ^ *q.add(n / 2)) | (*p.add(n - 1) ^ *q.add(n - 1)) == 0
    }
}
#[inline(always)]
fn teq(w: bool, n: u32, p: *const u8, x: bool, m: u32, q: *const u8) -> bool {
    if n != m || w != x { return false }
    if p == q { return true }
    unsafe { if !w { if n == 1 { return *p == *q } return b8(n, p) == b8(m, q) } b8(n * 2, p) == b8(m * 2, q) }
}
fn tcmp(a: V, b: V) -> Ordering { match (a.k(), b.k()) { (Text(false, n, p), Text(false, m, q)) => unsafe { b8(n, p).cmp(b8(m, q)) }, _ => units(a).cmp(&units(b)) } }

// ---- lists
#[inline(always)]
fn items_of<'a>(l: *mut ListObj) -> &'a [V] { unsafe { std::slice::from_raw_parts((*l).ptr, (*l).len as usize) } }
#[inline(always)]
pub fn list_cap(cap: usize) -> *mut ListObj { let cap = if cap == 0 { 4 } else { cap }; unsafe { let l = raw(16 + cap * 16) as *mut ListObj; l.write(ListObj { ptr: (l as *mut V).add(1), len: 0, cap: cap as u32 }); l } }
#[inline(always)]
pub fn list(xs: &[V]) -> V { let l = list_cap(xs.len()); unsafe { copy_nonoverlapping(xs.as_ptr(), (*l).ptr, xs.len()); (*l).len = xs.len() as u32 } V::List(l) }
#[inline(always)]
fn append(l: *mut ListObj, v: V) { unsafe { if (*l).len == (*l).cap { grow(l) } (*l).ptr.add((*l).len as usize).write(v); (*l).len += 1 } }
#[cold] #[inline(never)]
fn grow(l: *mut ListObj) { unsafe { let cap = ((*l).cap as usize * 2).max(4); let p = raw(cap * 16) as *mut V; copy_nonoverlapping((*l).ptr, p, (*l).len as usize); (*l).ptr = p; (*l).cap = cap as u32 } }
fn take(l: *mut ListObj, i: usize) -> V { unsafe { let v = items_of(l)[i]; let p = (*l).ptr.add(i); copy(p.add(1), p, (*l).len as usize - i - 1); (*l).len -= 1; v } }

// ---- maps: entries in the order they came, with an index once there are more than eight
fn hash(k: V) -> u64 {
    const M: u64 = 0x517c_c1b7_2722_0a95; let mix = |h: u64, x: u64| (h.rotate_left(5) ^ x).wrapping_mul(M);
    match k.k() {
        Num(n) => mix(1, n as u64), Bool(b) => mix(2, b as u64), Null => 3,
        Text(w, n, p) => unsafe { let s = b8(if w { n * 2 } else { n }, p); let mut h = mix(4, n as u64); let mut c = s.chunks_exact(8); for x in &mut c { h = mix(h, u64::from_le_bytes(x.try_into().unwrap())) } for &x in c.remainder() { h = mix(h, x as u64) } h },
        List(l) => items_of(l).iter().fold(5, |h, &x| mix(h, hash(x))), _ => unreachable!(),
    }
}
#[inline(always)]
fn place_of(h: u64, mask: u32) -> usize { ((h >> 32) as u32 ^ h as u32) as usize & mask as usize }
#[inline]
pub fn map_new(cap: usize) -> *mut MapObj { let cap = cap.max(4); let ents = raw(cap * 32) as *mut Ent;
    let (idx, mask) = if cap > 8 { let size = (cap * 2).next_power_of_two(); let idx = raw(size * 4) as *mut u32; unsafe { std::ptr::write_bytes(idx, 0, size) } (idx, size as u32 - 1) } else { (&raw mut NONE as *mut u32, 0) };
    put(MapObj { ents, used: 0, cap: cap as u32, live: 0, idx, mask }) }
/// A map written out with at most eight keys, all texts and all different.
#[inline(always)]
pub fn map_of<const N: usize>(all: [(V, V); N]) -> V {
    let m = map_new(N); for (i, (k, v)) in all.into_iter().enumerate() { unsafe { (*m).ents.add(i).write(Ent { k, v }) } } unsafe { (*m).used = N as u32; (*m).live = N as u32 } V::Map(m)
}
#[inline(always)]
fn ents<'a>(m: *mut MapObj) -> &'a [Ent] { unsafe { std::slice::from_raw_parts((*m).ents, (*m).used as usize) } }
#[inline(always)]
fn seek(m: *mut MapObj, k: V) -> Option<usize> { let i = place(m, k); if i < 0 { None } else { Some(i as usize) } }
/// Where a key is among the entries, or -1.
#[inline(never)]
fn place(m: *mut MapObj, k: V) -> isize {
    unsafe {
        if (*m).mask == 0 { let (e, n) = ((*m).ents, (*m).used as usize); let mut i = 0; while i < n { if key_same((*e.add(i)).k, k) { return i as isize } i += 1 } return -1 }
        let mut at = place_of(hash(k), (*m).mask);
        loop { let i = *(*m).idx.add(at); if i == 0 { return -1 } if key_same((*(*m).ents.add(i as usize - 1)).k, k) { return i as isize - 1 } at = (at + 1) & (*m).mask as usize }
    }
}
#[inline(always)]
fn key_same(a: V, b: V) -> bool { a.t == b.t && (a.p == b.p || (a.t >= TEXT && a.t != TEXT1 && if a.t == LIST { key_lists(a.list_at(), b.list_at()) } else if let Text(w, n, p) = a.k() { unsafe { same_bytes(p, b.p as *const u8, if w { n as usize * 2 } else { n as usize }) } } else { false })) }
#[inline]
fn key_lists(x: *mut ListObj, y: *mut ListObj) -> bool {
    let (s, t) = (items_of(x), items_of(y)); if s.len() != t.len() { return false }
    for (&p, &q) in s.iter().zip(t.iter()) { if let (Num(a), Num(b)) = (p.k(), q.k()) { if a != b { return false } } else if !same(p, q) { return false } } true
}
#[inline(never)]
fn rebuild(m: *mut MapObj) {
    unsafe {
        let cap = if (*m).live * 2 > (*m).cap || (*m).cap <= 8 { (*m).cap * 2 } else { (*m).cap } as usize;
        let p = raw(cap * 32) as *mut Ent; let mut n = 0;
        for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { p.add(n).write(*e); n += 1 } }
        (*m).ents = p; (*m).used = n as u32; (*m).cap = cap as u32;
        if cap > 8 { let size = cap * 2; let size = size.next_power_of_two(); let idx = raw(size * 4) as *mut u32; std::ptr::write_bytes(idx, 0, size); (*m).idx = idx; (*m).mask = size as u32 - 1; for i in 0..n { note(m, i) } } else { (*m).mask = 0 }
    }
}
fn note(m: *mut MapObj, i: usize) { unsafe { let mut at = place_of(hash((*(*m).ents.add(i)).k), (*m).mask); while *(*m).idx.add(at) != 0 { at = (at + 1) & (*m).mask as usize } *(*m).idx.add(at) = i as u32 + 1 } }
/// `k` is a key already. A list is stored as a copy, so that later changes to it do not reach the map.
#[inline]
pub fn map_set(m: *mut MapObj, k: V, v: V) {
    if let Some(i) = seek(m, k) { unsafe { (*(*m).ents.add(i)).v = v } return }
    unsafe { if (*m).used == (*m).cap { rebuild(m) } let i = (*m).used; (*m).ents.add(i as usize).write(Ent { k: if let List(_) = k.k() { clone(k, 0) } else { k }, v }); (*m).used += 1; (*m).live += 1; if (*m).mask != 0 { note(m, i as usize) } }
}
// A removed entry stays in its place without a key, and so in the index: a search goes past it.
fn map_del(m: *mut MapObj, k: V) { if let Some(i) = seek(m, k) { unsafe { (*m).ents.add(i).write(Ent { k: V::Unset, v: V::Null }); (*m).live -= 1 } } }
/// A value as a key, or None if it cannot be one.
#[inline(always)]
fn key(v: V) -> Option<V> {
    match v.k() { Num(_) | Text(..) => Some(v), Bool(b) => Some(if b { lit(b"true") } else { lit(b"false") }), List(l) => { key_list(l, 0); Some(v) } _ => None }
}
#[inline]
fn key_list(l: *mut ListObj, d: u32) { if !items_of(l).iter().all(|x| matches!(x.k(), Num(_))) { key_list_slow(l, d) } }
fn key_list_slow(l: *mut ListObj, d: u32) { if d > 2000 { stop("too deep") } for &x in items_of(l).iter() { match x.k() { List(m) => key_list(m, d + 1), Map(_) => unsupported("a map inside a key"), Fun(_) | Desc(_) => stop("a function is not an answer"), _ => {} } } }
#[inline(always)]
pub fn real_key(v: V) -> V { match key(v) { Some(k) => k, None => stop("that cannot be a key") } }
#[inline(always)]
fn unkey(k: V) -> V { if let List(_) = k.k() { clone(k, 0) } else { k } }
fn clone(v: V, d: u32) -> V { if d > 2000 { stop("too deep") } if let List(l) = v.k() { let s = items_of(l); if !s.iter().any(|x| matches!(x.k(), List(_))) { return list(s) } let r = list_cap(s.len()); for &x in items_of(l).iter() { append(r, clone(x, d + 1)) } V::List(r) } else { v } }

// ---- the rules
fn kind_of(v: V) -> &'static str { match v.k() { Unset => unreachable!(), Null => "null", Bool(_) => "bool", Num(_) => "number", Text(..) => "text", List(_) => "list", Map(_) => "map", Fun(_) => "function", Desc(_) => "desc" } }
#[inline(always)]
pub fn whole(n: i64) -> V { const S: i64 = 9007199254740991; if n.wrapping_add(S) as u64 > 2 * S as u64 { stop("not a whole number") } V::Num(n) }
#[inline(always)]
pub fn truth(v: V) -> bool { if v.t == 2 { v.p != 0 } else { truth_slow(v) } }
#[inline]
fn truth_slow(v: V) -> bool { match v.k() { Bool(b) => b, Null | Unset => false, Num(n) => n != 0, Text(_, n, _) => n != 0, List(l) => unsafe { (*l).len != 0 }, Map(m) => unsafe { (*m).live != 0 }, Fun(_) | Desc(_) => true } }
#[inline(always)]
pub fn same(a: V, b: V) -> bool {
    if a.t >= TEXT && a.t != TEXT1 && a.t == b.t && a.p != b.p {
        if a.is_text() && a.t >> 32 != 0 && unsafe { *(a.p as *const u8) != *(b.p as *const u8) } { return false } // most texts that differ do so at once
        return same_slow(a, b)
    }
    (a.t ^ b.t) | (a.p ^ b.p) == 0 // numbers, bools, null and texts of one letter are their two words
}
/// Whether a value is this number, or this text of one byte a letter.
#[inline(always)] pub fn is_num(a: V, n: i64) -> bool { (a.t ^ NUM) | (a.p ^ n as u64) == 0 }
#[inline(always)] pub fn is_text<const N: usize>(a: V, s: &'static [u8; N]) -> bool { a.t == TEXT | (N as u64) << 32 && unsafe { *(a.p as *const [u8; N]) == *s } }
/// Two values of one kind, and two texts of one length and width, that are not the same bits. Lists and maps are held against each other item by item.
#[inline(never)]
fn same_slow(a: V, b: V) -> bool {
    if let Text(w, n, p) = a.k() { return unsafe { same_bytes(p, b.p as *const u8, if w { n as usize * 2 } else { n as usize }) } }
    a.t <= 6 && same_deep(a, b, 0)
}
#[inline(never)]
fn same_deep(a: V, b: V, d: u32) -> bool {
    if d > 5000 { stop("too deep") }
    match (a.k(), b.k()) {
        (List(x), List(y)) => x == y || { let (s, t) = (items_of(x), items_of(y)); s.len() == t.len() && s.iter().zip(t.iter()).all(|(&p, &q)| same_deep(p, q, d + 1)) },
        (Map(x), Map(y)) => x == y || unsafe { (*x).live == (*y).live && ents(x).iter().all(|e| matches!(e.k.k(), Unset) || seek(y, e.k).is_some_and(|i| same_deep(e.v, ents(y)[i].v, d + 1))) },
        _ => same(a, b),
    }
}
fn rank(v: V) -> i32 { match v.k() { Null => 0, Bool(_) => 1, Num(_) => 2, Text(..) => 3, List(_) => 4, _ => stop("cannot order those") } }
#[inline]
pub fn compare(a: V, b: V) -> Ordering { if nums(a, b) { (a.p as i64).cmp(&(b.p as i64)) } else if a.is_text() && b.is_text() { tcmp(a, b) } else { compare_deep(a, b, 0) } }
fn compare_deep(a: V, b: V, d: u32) -> Ordering {
    if d > 5000 { stop("too deep") }
    if let (Desc(x), Desc(y)) = (a.k(), b.k()) { return unsafe { compare_deep(*y, *x, d + 1) } }
    let (x, y) = (rank(a), rank(b)); if x != y { return x.cmp(&y) }
    match (a.k(), b.k()) {
        (Num(x), Num(y)) => x.cmp(&y), (Bool(x), Bool(y)) => x.cmp(&y), (Text(..), Text(..)) => tcmp(a, b),
        (List(x), List(y)) => { let (s, t) = (items_of(x), items_of(y)); for (&p, &q) in s.iter().zip(t.iter()) { let c = if nums(p, q) { (p.p as i64).cmp(&(q.p as i64)) } else if p.is_text() && q.is_text() { tcmp(p, q) } else { compare_deep(p, q, d + 1) }; if c != Ordering::Equal { return c } } s.len().cmp(&t.len()) }
        _ => Ordering::Equal,
    }
}
#[inline(always)]
fn order(a: V, b: V) -> Option<Ordering> {
    match (a.k(), b.k()) { (Num(x), Num(y)) => Some(x.cmp(&y)), (Null, _) | (_, Null) => None, _ => Some(order_slow(a, b)) }
}
#[inline(never)]
fn order_slow(a: V, b: V) -> Ordering { if a.t as u8 != b.t as u8 { stop("those are of different kinds") } compare_deep(a, b, 0) }
#[inline(always)] pub fn lt(a: V, b: V) -> bool { if nums(a, b) { return (a.p as i64) < b.p as i64 } order(a, b) == Some(Ordering::Less) }
#[inline(always)] pub fn le(a: V, b: V) -> bool { if nums(a, b) { return (a.p as i64) <= b.p as i64 } matches!(order(a, b), Some(Ordering::Less | Ordering::Equal)) }
#[inline(always)] pub fn gt(a: V, b: V) -> bool { lt(b, a) }
#[inline(always)] pub fn ge(a: V, b: V) -> bool { le(b, a) }
#[inline(always)]
pub fn at(a: V, i: V) -> V {
    if i.t == NUM {
        if a.t == LIST { let l = a.list_at(); return unsafe { if i.p < (*l).len as u64 { *(*l).ptr.add(i.p as usize) } else { V::Null } } }
        if a.t & 511 == TEXT { return if i.p < a.t >> 32 { unsafe { one(*((a.p + i.p) as *const u8)) } } else { V::Null } }
    }
    at_map(a, i)
}
// ---- places in lists and maps whose kind is known
/// Whether a value is a text of one byte a letter. A loop asks this once, of a value it does not change, and gives the answer to `at_known`.
#[inline(always)] pub fn is_text1(a: V) -> bool { a.t & 511 == TEXT }
#[inline(always)] pub fn at_known(a: V, text: bool, i: V) -> V { if text && i.t == NUM { if i.p < a.t >> 32 { unsafe { one(*((a.p + i.p) as *const u8)) } } else { V::Null } } else { at(a, i) } }
/// Only for a list.
#[inline(always)] pub fn list_len(l: V) -> i64 { unsafe { (*l.list_at()).len as i64 } }
/// Only for a list.
#[inline(always)] pub fn list_at(l: V, i: i64) -> V { let l = l.list_at(); unsafe { if (i as u64) < (*l).len as u64 { *(*l).ptr.add(i as usize) } else { V::Null } } }
/// Only for a list of numbers.
#[inline(always)] pub fn number_at(l: V, i: i64) -> i64 { let l = l.list_at(); unsafe { if (i as u64) < (*l).len as u64 { (*(*l).ptr.add(i as usize)).p as i64 } else { wrong() } } }
/// Only for a list longer than `i`.
#[inline(always)] pub fn item(l: V, i: i64) -> V { unsafe { *(*l.list_at()).ptr.add(i as usize) } }
#[inline(always)] pub fn item_put(l: V, i: i64, v: V) { unsafe { *(*l.list_at()).ptr.add(i as usize) = v } }
/// Only for a list.
#[inline(always)] pub fn list_put(l: V, i: i64, v: V) { let l = l.list_at(); unsafe { if (i as u64) < (*l).len as u64 { *(*l).ptr.add(i as usize) = v } else if i == (*l).len as i64 { append(l, v) } else { stop("no such place in the list") } } }
#[inline(always)] pub fn list_push(l: V, x: V) -> V { append(l.list_at(), x); l }
/// Only for a map that was written out with more than `i` keys and never lost one.
#[inline(always)] pub fn slot(m: V, i: usize) -> V { unsafe { (*(*(m.p as *mut MapObj)).ents.add(i)).v } }
#[inline(always)] pub fn slot_put(m: V, i: usize, v: V) { unsafe { (*(*(m.p as *mut MapObj)).ents.add(i)).v = v } }
/// `at` for a text written in the program. `hint` is where that key was the last time this place looked, and is tried before searching.
#[inline(always)]
pub fn at_key(a: V, k: V, hint: *mut u32) -> V {
    if a.t != 6 { return at(a, k) } let m = a.p as *mut MapObj;
    unsafe { let h = *hint as usize; if h < (*m).used as usize { let e = *(*m).ents.add(h); if e.k.t == k.t && (e.k.p == k.p || same_bytes(e.k.p as *const u8, k.p as *const u8, (k.t >> 32) as usize)) { return e.v } } }
    let i = place(m, k); if i < 0 { V::Null } else { unsafe { *hint = i as u32; (*(*m).ents.add(i as usize)).v } }
}
/// Only for a map: what a key holds, and where, to write there after.
#[inline(always)]
pub fn map_spot(m: V, k: V) -> (V, usize, V) { let m = m.p as *mut MapObj; match key(k).and_then(|k| seek(m, k)) { Some(i) => unsafe { let e = *(*m).ents.add(i); (e.v, i, e.k) } None => (V::Null, usize::MAX, V::Unset) } }
/// Writes where `map_spot` looked, if that key is still there.
#[inline(always)]
pub fn map_put(m: V, k: V, s: (V, usize, V), v: V) { let m = m.p as *mut MapObj; unsafe { if s.1 < (*m).used as usize && (*(*m).ents.add(s.1)).k == s.2 { (*(*m).ents.add(s.1)).v = v } else { map_set(m, real_key(k), v) } } }
#[inline]
fn at_map(a: V, i: V) -> V {
    match (a.k(), i.k()) { (Map(m), Num(_) | Text(..)) => match seek(m, i) { Some(j) => unsafe { (*(*m).ents.add(j)).v }, None => V::Null }, _ => at_slow(a, i) }
}
#[inline(never)]
fn at_slow(a: V, i: V) -> V {
    match (a.k(), i.k()) {
        (Map(m), _) => key(i).and_then(|k| seek(m, k)).map_or(V::Null, |j| ents(m)[j].v),
        (Text(w, n, p), Num(j)) => if (j as u64) < n as u64 { unsafe { chr1(unit(w, p, j as usize)) } } else { V::Null },
        (Text(_, n, _), Text(..)) => if same(i, lit(b"length")) { V::Num(n as i64) } else { V::Null },
        (List(l), Text(..)) => if same(i, lit(b"length")) { V::Num(items_of(l).len() as i64) } else { V::Null },
        _ => V::Null,
    }
}
#[inline(always)]
pub fn holder(a: V) -> V { if a.t == LIST || a.t == 6 { a } else { stop("expected list or map") } }
#[inline(always)]
pub fn set_at(a: V, i: V, v: V) {
    if a.t == LIST && i.t == NUM { let l = a.list_at(); unsafe { if i.p < (*l).len as u64 { *(*l).ptr.add(i.p as usize) = v } else if i.p == (*l).len as u64 { append(l, v) } else { stop("no such place in the list") } } return }
    if let Map(m) = a.k() { map_set(m, real_key(i), v) } else { stop("expected number") }
}
/// A negative number written out counts from the end of a list or text.
#[inline(always)]
pub fn from_end(a: V, n: i64) -> V { match a.k() { Text(_, l, _) => V::Num(l as i64 - n), List(l) => unsafe { V::Num((*l).len as i64 - n) }, _ => { spend(2); V::Num(-n) } } }
/// What `let a, b = v` may take apart.
#[inline(always)]
pub fn parts(v: V) -> V { if v.t == LIST || v.t == 1 || v.is_text() { v } else { stop("expected list or text") } }
#[inline(always)]
fn number(v: V) -> i64 { if v.t == NUM { v.p as i64 } else { stop("expected number") } }
#[inline(always)]
fn or0(v: V) -> i64 { if v.t == NUM { v.p as i64 } else if v.t == 1 { 0 } else { stop("expected number") } }
#[inline(always)] pub fn add(a: V, b: V) -> V { if nums(a, b) { whole(a.p.wrapping_add(b.p) as i64) } else { add_slow(a, b) } }
#[inline(never)]
fn add_slow(a: V, b: V) -> V {
    match (a.k(), b.k()) {
        (Text(..), Text(..)) => concat(a, b),
        (Null, List(l)) | (List(l), Null) => list(items_of(l)),
        (Null, _) => b, (_, Null) => a,
        (Text(..), _) | (_, Text(..)) => concat(str(a), str(b)),
        (List(x), List(y)) => { let (s, t) = (items_of(x), items_of(y)); spend((s.len() + t.len()) as i64 >> 3); let r = list_cap(s.len() + t.len()); unsafe { copy_nonoverlapping(s.as_ptr(), (*r).ptr, s.len()); copy_nonoverlapping(t.as_ptr(), (*r).ptr.add(s.len()), t.len()); (*r).len = (s.len() + t.len()) as u32 } V::List(r) }
        _ => whole(number(a) + number(b)),
    }
}
#[inline(always)] pub fn whole_n(n: i64) -> i64 { whole(n).p as i64 }
#[inline(always)] pub fn add_n(a: i64, b: i64) -> i64 { whole_n(a.wrapping_add(b)) }
#[inline(always)] pub fn sub_n(a: i64, b: i64) -> i64 { whole_n(a.wrapping_sub(b)) }
#[inline(always)] pub fn mul_n(a: i64, b: i64) -> i64 { match a.checked_mul(b) { Some(n) => whole_n(n), None => stop("not a whole number") } }
#[inline(always)] pub fn div_n(a: i64, b: i64) -> i64 { whole_n(floor_div(a, b)) }
#[inline(always)] pub fn rem_n(a: i64, b: i64) -> i64 { rem(V::Num(a), V::Num(b)).p as i64 }
#[inline(always)] pub fn sub(a: V, b: V) -> V { whole(or0(a).wrapping_sub(or0(b))) }
#[inline(always)] pub fn mul(a: V, b: V) -> V { match or0(a).checked_mul(or0(b)) { Some(n) => whole(n), None => stop("not a whole number") } }
/// The interpreter divides as doubles do, which matters only for very large numbers.
#[inline(always)]
pub fn floor_div(a: i64, b: i64) -> i64 {
    if b == 0 { stop("division by zero") }
    if a.unsigned_abs() < 1 << 31 && b.unsigned_abs() < 1 << 31 { let (x, y) = (a as i32, b as i32); let q = x.wrapping_div(y); return (q - ((x % y != 0) && ((x < 0) != (y < 0))) as i32) as i64 }
    (a as f64 / b as f64).floor() as i64
}
#[inline(always)] pub fn div(a: V, b: V) -> V { whole(floor_div(or0(a), or0(b))) }
#[inline(always)] pub fn rem(a: V, b: V) -> V { let (x, y) = (or0(a), or0(b)); let q = floor_div(x, y); if x.unsigned_abs() < 1 << 31 && y.unsigned_abs() < 1 << 31 { V::Num(x - y * q) } else { whole((x as f64 - y as f64 * q as f64) as i64) } }
#[inline(always)] pub fn neg(a: V) -> V { match a.k() { Num(n) => whole(-n), Null => V::Num(0), Text(..) => V::Desc(put(a)), _ => stop("expected number") } }

// ---- going over things
pub enum Iter { Entries(*const Ent, usize), Count(i64), Chars(*const u8, usize), Items(*const V, usize), Pairs(*const V, usize), Numbered(*const V, usize) }
fn chars(v: V) -> *mut ListObj {
    let Text(w, n, p) = v.k() else { unreachable!() };
    let r = list_cap(n as usize);
    if !w { for i in 0..n as usize { append(r, V::Text(false, 1, unsafe { p.add(i) })) } return r }
    let u = units(v); let mut i = 0;
    while i < u.len() { let two = (0xd800..0xdc00).contains(&u[i]) && i + 1 < u.len() && (0xdc00..0xe000).contains(&u[i + 1]); append(r, from_units(&u[i..i + 1 + two as usize])); i += 1 + two as usize } r
}
fn steps(a: i64, b: i64, step: i64) -> i64 { if step == 0 { stop("range step is 0") } let d = b as i128 - a as i128; let n = if step > 0 { (d + step as i128 - 1).div_euclid(step as i128) } else { (-d - step as i128 - 1).div_euclid(-step as i128) }; let n = n.max(0) as i64; spend(n / 2); n }
/// The list a value stands for when something goes over it. A list is itself, not a copy.
fn items(v: V) -> *mut ListObj {
    let l = match v.k() {
        List(l) => l, Null => list_cap(0), Text(..) => chars(v),
        Map(m) => { let r = list_cap(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { append(r, unkey(e.k)) } } r }
        Num(n) => { let n = steps(0, n, 1); let r = list_cap(n as usize); for i in 0..n { append(r, V::Num(i)) } r }
        _ => stop("expected list"),
    };
    spend(unsafe { (*l).len } as i64 >> 3); l
}
/// `still` says that nothing in the loop can change a list in place, so no copy is needed.
#[inline]
pub fn over(v: V, still: bool) -> Iter {
    if let Num(n) = v.k() { let n = steps(0, n, 1); spend(n >> 3); return Iter::Count(n) }
    if let Text(false, n, p) = v.k() { spend(n as i64 >> 3); return Iter::Chars(p, n as usize) }
    let l = items(v); let l = if still || !matches!(v.k(), List(_)) { l } else { let List(c) = list(items_of(l)).k() else { unreachable!() }; c };
    unsafe { Iter::Items((*l).ptr, (*l).len as usize) }
}
/// For two or more names: the entries of a map, or items to take apart, or position and item when no item can be.
pub fn over_parts(v: V, still: bool, names: usize, at: bool) -> Iter {
    if let Map(m) = v.k() && still && unsafe { (*m).live == (*m).used } { spend(ents(m).len() as i64); return Iter::Entries(ents(m).as_ptr(), ents(m).len()) }
    if let Map(m) = v.k() { let r = list_cap(ents(m).len() * 2); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { spend(1); append(r, unkey(e.k)); append(r, e.v) } } return unsafe { Iter::Pairs((*r).ptr, (*r).len as usize / 2) } }
    let it = over(v, still); if names != 2 || at { return it }
    let it = if let Iter::Chars(p, n) = it { let l = chars(V::Text(false, n as u32, p)); unsafe { Iter::Items((*l).ptr, n) } } else { it };
    match it { Iter::Items(p, n) if !unsafe { std::slice::from_raw_parts(p, n) }.iter().any(|x| matches!(x.k(), List(_))) => Iter::Numbered(p, n), _ => it }
}
impl Iter {
    #[inline(always)] pub fn len(&self) -> usize { match *self { Iter::Count(n) => n as usize, Iter::Entries(_, n) | Iter::Chars(_, n) | Iter::Items(_, n) | Iter::Pairs(_, n) | Iter::Numbered(_, n) => n } }
    #[inline(always)] pub fn is_empty(&self) -> bool { self.len() == 0 }
    #[inline(always)]
    pub fn get(&self, j: usize) -> V { unsafe { match *self { Iter::Count(_) => V::Num(j as i64), Iter::Entries(p, _) => { let e = *p.add(j); list(&[unkey(e.k), e.v]) } Iter::Chars(p, _) => V::Text(false, 1, p.add(j)), Iter::Items(p, _) => *p.add(j), Iter::Pairs(p, _) => list(&[*p.add(j * 2), *p.add(j * 2 + 1)]), Iter::Numbered(p, _) => list(&[V::Num(j as i64), *p.add(j)]) } } }
    #[inline(always)]
    pub fn two(&self, j: usize) -> (V, V) { unsafe { match *self { Iter::Count(_) => (V::Num(j as i64), V::Num(j as i64)), Iter::Entries(p, _) => { let e = *p.add(j); (unkey(e.k), e.v) } Iter::Chars(..) | Iter::Items(..) => { let v = parts(self.get(j)); (at(v, V::Num(0)), at(v, V::Num(1))) } Iter::Pairs(p, _) => (*p.add(j * 2), *p.add(j * 2 + 1)), Iter::Numbered(p, _) => (V::Num(j as i64), *p.add(j)) } } }
}
/// Only for a list that nothing changes while the loop runs: its items, and how many.
#[inline(always)] pub fn items_in(v: V, w: &mut i64) -> (*const V, usize) { let l = v.list_at(); unsafe { *w += (*l).len as i64 >> 3; ((*l).ptr, (*l).len as usize) } }
/// How many numbers from `a` to before `b`, paid for as `span` does.
#[inline(always)] pub fn ahead(a: i64, b: i64, w: &mut i64) -> i64 { let n = if b > a { b - a } else { 0 }; let c = n / 2 + (n >> 3); if n > 1000 { spend(c) } else { *w += c } n }
#[inline(always)] pub fn span_n(a: i64, b: i64, step: i64, w: &mut i64) -> (i64, i64, i64) {
    if step == 0 { stop("range step is 0") } let (d, s) = if step > 0 { (b - a, step) } else { (a - b, -step) };
    let n = if d <= 0 { 0 } else if s == 1 { d } else if d < 1 << 31 && s < 1 << 31 { ((d as u32 + s as u32 - 1) / s as u32) as i64 } else { (d - 1) / s + 1 }; let c = n / 2 + (n >> 3); if n > 1000 { spend(c) } else { *w += c } (a, step, n)
}
/// The start, step and length of a range that a loop goes over without making it.
#[inline(always)]
pub fn span(a: &[V]) -> (i64, i64, i64) { let (s, e, t) = range_of(a); let n = steps(s, e, t); spend(n >> 3); (s, t, n) }
#[inline(always)]
fn range_of(a: &[V]) -> (i64, i64, i64) { let st = if a.len() > 2 { a[2] } else { V::Num(1) }; if a.len() < 2 || matches!(a[1].k(), Null) { (0, number(a[0]), 1) } else { (number(a[0]), number(a[1]), number(st)) } }

// ---- functions as values
pub fn apply(f: V, xs: &[V]) -> V {
    let Fun(p) = f.k() else { stop("expected a function") }; let f = unsafe { &*p };
    if f.nat >= 0 { if xs.len() < NAT[f.nat as usize].1 { stop("a built-in takes more values") } return (NAT[f.nat as usize].2)(xs) }
    enter(); let r = (f.code)(f.env, xs); leave(); r
}
/// A call through a name that holds a function. push and slice look at how their first value is written, which is gone here.
pub fn apply_named(f: V, xs: &[V], special: bool) -> V { if let Fun(p) = f.k() && special && unsafe { (*p).nat } >= 0 && matches!(NAT[unsafe { (*p).nat } as usize].0, "push" | "slice" | "sort" | "reverse") { unsupported("push, slice, sort or reverse under another name") } apply(f, xs) }
fn back(f: V, xs: &[V]) -> V { if let Fun(p) = f.k() { let n = unsafe { (*p).nat }; if n >= 0 { let k = NAT[n as usize].1.max(1); return apply(f, &xs[..k.min(xs.len())]) } } apply(f, xs) }
/// A function written in the call of a built-in, called without going through a value. `deep` says whether calls are counted in this program.
#[inline(always)]
pub fn direct(code: fn(Env, &[V]) -> V, env: Env, deep: bool) -> impl Fn(&[V]) -> V { move |xs| { if deep { enter() } let r = code(env, xs); if deep { leave() } r } }
#[inline(always)] pub fn map_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let r = list_cap(if xs.t == LIST { items_of(xs.list_at()).len() } else { 4 }); each(xs, |x, j| { append(r, f(&[x, V::Num(j as i64)])); true }); V::List(r) }
#[inline(always)] pub fn filter_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let r = list_cap(4); each(xs, |x, j| { if truth(f(&[x, V::Num(j as i64)])) { append(r, x) } true }); V::List(r) }
#[inline(always)] pub fn count_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut n = 0; each(xs, |x, j| { n += truth(f(&[x, V::Num(j as i64)])) as i64; true }); V::Num(n) }
#[inline(always)] pub fn find_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut at = -1; each(xs, |x, j| { if truth(f(&[x, V::Num(j as i64)])) { at = j as i64; false } else { true } }); V::Num(at) }
#[inline(always)] pub fn any_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut r = false; each(xs, |x, _| { r = truth(f(&[x])); !r }); V::Bool(r) }
#[inline(always)] pub fn all_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut r = true; each(xs, |x, _| { r = truth(f(&[x])); r }); V::Bool(r) }
#[inline(always)] pub fn sum_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut t = 0; each(xs, |x, _| { t = whole_n(t + or0(f(&[x]))); true }); V::Num(t) }
#[inline(always)] pub fn sort_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let v = aside(xs); for x in v.iter_mut() { x.0 = f(&[x.1]) } merge_sort(v, &mut |x, y| compare(x, y) == Ordering::Less); firsts(v) }
#[inline(always)] pub fn order_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let v = aside(xs); merge_sort(v, &mut |x, y| { let r = f(&[x, y]); match r.k() { Bool(b) => b, Null => false, _ => number(r) < 0 } }); firsts(v) }
/// The items of a list next to themselves, to be sorted: a function given may change the list.
fn aside<'a>(xs: V) -> &'a mut [(V, V)] { let xs = items_of(items(xs)); spend(xs.len() as i64); unsafe { let p = raw(xs.len() * 32) as *mut (V, V); for (i, &x) in xs.iter().enumerate() { p.add(i).write((x, x)) } std::slice::from_raw_parts_mut(p, xs.len()) } }
fn firsts(v: &[(V, V)]) -> V { let r = list_cap(v.len()); for x in v.iter() { append(r, x.1) } V::List(r) }
fn no_code(_: Env, _: &[V]) -> V { unreachable!() }
pub fn native(id: usize) -> V { static mut F: Vec<*const FnObj> = Vec::new(); unsafe { if F.is_empty() { for i in 0..NAT.len() { F.push(Box::leak(Box::new(FnObj { code: no_code, env: std::ptr::null(), args: 0, nat: i as i32 }))) } } V::Fun(F[id]) } }

// ---- JSON, with JavaScript's order of keys: whole numbers first and rising
fn index_key(k: V) -> Option<u32> {
    match k.k() {
        Num(n) => if (0..4294967295).contains(&n) { Some(n as u32) } else { None },
        Text(false, n, p) => { let s = unsafe { b8(n, p) }; if s.is_empty() || s.len() > 10 || (s[0] == b'0' && s.len() > 1) || !s.iter().all(u8::is_ascii_digit) { return None } let v = s.iter().fold(0u64, |a, c| a * 10 + (c - 48) as u64); if v < 4294967295 { Some(v as u32) } else { None } }
        _ => None,
    }
}
fn quote(v: V, o: &mut Vec<u8>) {
    o.push(b'"');
    for c in char::decode_utf16(units(v)) { match c {
        Ok('"') => o.extend(b"\\\""), Ok('\\') => o.extend(b"\\\\"), Ok('\n') => o.extend(b"\\n"), Ok('\r') => o.extend(b"\\r"), Ok('\t') => o.extend(b"\\t"), Ok('\u{8}') => o.extend(b"\\b"), Ok('\u{c}') => o.extend(b"\\f"),
        Ok(c) if (c as u32) < 32 => o.extend(format!("\\u{:04x}", c as u32).bytes()), Ok(c) => o.extend(c.encode_utf8(&mut [0; 4]).bytes()), Err(e) => o.extend(format!("\\u{:04x}", e.unpaired_surrogate()).bytes()),
    } }
    o.push(b'"');
}
fn json(v: V, o: &mut Vec<u8>, d: u32) {
    if d > 3000 { stop("too deep") }
    match v.k() {
        Null | Unset => o.extend(b"null"), Bool(b) => o.extend(if b { &b"true"[..] } else { b"false" }), Num(n) => o.extend(n.to_string().bytes()), Text(..) => quote(v, o),
        List(l) => { o.push(b'['); for (i, &x) in items_of(l).iter().enumerate() { if i > 0 { o.push(b',') } json(x, o, d + 1) } o.push(b']') }
        Map(m) => {
            let mut nums: Vec<(u32, V)> = Vec::new(); let mut rest: Vec<(V, V)> = Vec::new();
            for e in ents(m).iter() { if matches!(e.k.k(), Unset) { continue } if let Some(i) = index_key(e.k) { match nums.iter_mut().find(|x| x.0 == i) { Some(x) => x.1 = e.v, None => nums.push((i, e.v)) } } else {
                let k = match e.k.k() { Num(n) => num_text(n), List(_) => { let mut b = Vec::new(); json(e.k, &mut b, d + 1); from_str(std::str::from_utf8(&b).unwrap()) } _ => e.k };
                match rest.iter_mut().find(|x| same(x.0, k)) { Some(x) => x.1 = e.v, None => rest.push((k, e.v)) } } }
            nums.sort_by_key(|x| x.0); o.push(b'{'); let mut first = true;
            for (i, x) in nums { if !first { o.push(b',') } first = false; o.extend(format!("\"{i}\":").bytes()); json(x, o, d + 1) }
            for (k, x) in rest { if !first { o.push(b',') } first = false; quote(k, o); o.push(b':'); json(x, o, d + 1) }
            o.push(b'}')
        }
        Fun(_) | Desc(_) => stop("a function is not an answer"),
    }
}
pub fn to_json(v: V) -> Vec<u8> { let mut o = Vec::new(); json(v, &mut o, 0); o }
/// An answer may hold no function.
pub fn answer(v: V) -> V { fn go(v: V, d: u32) { if d > 3000 { stop("too deep") } match v.k() { List(l) => for &x in items_of(l).iter() { if x.t >= LIST && !x.is_text() { go(x, d + 1) } }, Map(m) => for e in ents(m).iter() { if e.v.t < LIST || e.v.is_text() || e.k.t == LIST { continue } go(e.v, d + 1) }, Fun(_) | Desc(_) => stop("a function is not an answer"), _ => {} } } go(v, 0); v }
pub fn from_json(s: &[u8]) -> V {
    // How deep the input goes is seen here once, so that an answer made of its parts need not be searched for it.
    fn ws(s: &[u8], i: &mut usize) { while *i < s.len() && s[*i].is_ascii_whitespace() { *i += 1 } }
    fn text(s: &[u8], i: &mut usize) -> V {
        *i += 1; let from = *i; while s[*i] != b'"' && s[*i] != b'\\' && s[*i] < 128 { *i += 1 } if s[*i] == b'"' { *i += 1; return bytes(&s[from..*i - 1]) }
        let mut u: Vec<u16> = s[from..*i].iter().map(|&b| b as u16).collect();
        loop { match s[*i] {
            b'"' => { *i += 1; return from_units(&u) }
            b'\\' => { let c = s[*i + 1]; *i += 2; u.push(match c { b'n' => 10, b't' => 9, b'r' => 13, b'b' => 8, b'f' => 12, b'u' => { *i += 4; u16::from_str_radix(std::str::from_utf8(&s[*i - 4..*i]).unwrap(), 16).unwrap() } c => c as u16 }) }
            _ => { let a = *i; *i += 1; while s[*i] != b'"' && s[*i] != b'\\' { *i += 1 } u.extend(std::str::from_utf8(&s[a..*i]).unwrap().encode_utf16()) }
        } }
    }
    fn go(s: &[u8], i: &mut usize, d: u32) -> V {
        if d > 1000 { unsafe { DEEP = true } } ws(s, i);
        let v = match s[*i] {
            b'"' => text(s, i), b'n' => { *i += 4; V::Null } b't' => { *i += 4; V::Bool(true) } b'f' => { *i += 5; V::Bool(false) }
            b'[' => { *i += 1; let l = list_cap(4); ws(s, i); while s[*i] != b']' { append(l, go(s, i, d + 1)); if s[*i] == b',' { *i += 1 } } *i += 1; V::List(l) }
            b'{' => { *i += 1; let mut all = Vec::new(); ws(s, i); while s[*i] != b'}' { ws(s, i); let k = text(s, i); ws(s, i); *i += 1; all.push((k, go(s, i, d + 1))); if s[*i] == b',' { *i += 1 } } *i += 1; all.sort_by_key(|x| index_key(x.0).map_or(u64::MAX, |n| n as u64)); let m = map_new(all.len()); for (k, v) in all { map_set(m, k, v) } V::Map(m) }
            _ => { let a = *i; while *i < s.len() && !matches!(s[*i], b',' | b']' | b'}') && !s[*i].is_ascii_whitespace() { *i += 1 } match std::str::from_utf8(&s[a..*i]).unwrap().parse() { Ok(n) => V::Num(n), Err(_) => unsupported("a number that is not whole") } }
        };
        ws(s, i); v
    }
    go(s, &mut 0, 0)
}

// ---- the built-ins
fn str(v: V) -> V { match v.k() { Text(..) => v, Null | Unset => lit(b""), Num(n) => num_text(n), Bool(b) => if b { lit(b"true") } else { lit(b"false") }, _ => from_str(std::str::from_utf8(&to_json(v)).unwrap()) } }
#[inline(always)] fn text(v: V) -> V { match v.k() { Text(..) => v, _ => stop("expected text") } }
#[inline(always)] fn lst(v: V) -> *mut ListObj { if v.t == LIST { v.list_at() } else { stop("expected list") } }
#[inline(always)] fn arg(a: &[V], i: usize, or: V) -> V { if i < a.len() { a[i] } else { or } }
fn spot(l: *mut ListObj, i: V) -> usize { let n = number(i); if n < 0 || n >= items_of(l).len() as i64 { stop("no such place in the list") } n as usize }
#[inline(always)] pub fn len(v: V) -> V { if v.t == LIST { return V::Num(unsafe { (*v.list_at()).len } as i64) } if v.is_text() { return V::Num((v.t >> 32) as i64) } len_slow(v) }
#[inline] fn len_slow(v: V) -> V { V::Num(match v.k() { Null => 0, Map(m) => unsafe { (*m).live as i64 }, _ => stop("expected list or text or map") }) }
#[inline(always)] pub fn push(l: V, x: V) -> V { append(lst(l), x); l }
#[inline(always)] pub fn min2(a: V, b: V) -> V { if nums(a, b) { V::Num((a.p as i64).min(b.p as i64)) } else { extreme(&[a, b], Ordering::Less) } }
#[inline(always)] pub fn max2(a: V, b: V) -> V { if nums(a, b) { V::Num((a.p as i64).max(b.p as i64)) } else { extreme(&[a, b], Ordering::Greater) } }
fn extreme(a: &[V], want: Ordering) -> V {
    let (xs, f) = match (a.first().map(|x| x.k()), a.get(1)) { (Some(List(l)), None) => (l, None), (Some(List(l)), Some(f)) if f.is_fun() => (l, Some(*f)), _ => (lst(list(a)), None) };
    spend(items_of(xs).len() as i64 >> 3); let (mut best, mut top) = (V::Null, V::Null); let mut i = 0;
    while i < items_of(xs).len() { let x = items_of(xs)[i]; i += 1; let k = if let Some(f) = f { back(f, &[x]) } else { x }; if matches!(k.k(), Null) { continue } if matches!(top.k(), Null) || compare(k, top) == want { best = x; top = k } }
    best
}
#[inline] pub fn has(x: V, v: V) -> bool {
    match (x.k(), v.k()) { (Null, _) => false, (Map(m), _) => key(v).is_some_and(|k| seek(m, k).is_some()), (Text(..), Text(..)) => index_of(x, v, 0).is_some(), (Text(..), _) => false, (List(l), _) => { let s = items_of(l); spend(s.len() as i64 >> 3); s.iter().any(|&y| same(y, v)) } _ => stop("expected list or text or map") }
}
fn index_of(x: V, v: V, from: usize) -> Option<usize> {
    let (Text(wa, n, p), Text(wb, m, q)) = (x.k(), v.k()) else { unreachable!() }; let (n, m) = (n as usize, m as usize); if m == 0 { return (from <= n).then_some(from) } if n < m { return None }
    if !wa && !wb { let (s, t) = unsafe { (b8(n as u32, p), b8(m as u32, q)) }; return (from..=n - m).find(|&i| s[i] == t[0] && &s[i..i + m] == t) }
    let (s, t) = (units(x), units(v)); (from..=n - m).find(|&i| s[i..i + m] == t[..])
}
fn cut(x: V, a: V, b: V) -> V {
    let n = match x.k() { List(l) => items_of(l).len() as i64, Text(_, n, _) => n as i64, _ => stop("expected list or text") };
    let from = if let Null = a.k() { 0 } else { number(a).max(0) }.min(n); let to = if let Null = b.k() { n } else { number(b).max(0) }.min(n).max(from);
    spend((to - from) >> 3); match x.k() { List(l) => list(&items_of(l)[from as usize..to as usize]), _ => part(x, from as usize, to as usize) }
}
pub fn slice(a: &[V]) -> V { cut(a[0], arg(a, 1, V::Null), arg(a, 2, V::Null)) }
fn split_by(s: V, sep: V) -> *mut ListObj {
    let (Text(w, n, p), Text(_, m, _)) = (text(s).k(), text(sep).k()) else { unreachable!() }; let r = list_cap(4);
    if m == 0 { for i in 0..n as usize { append(r, unsafe { chr1(unit(w, p, i)) }) } return r }
    if sep.t == TEXT1 && !w { unsafe { let c = *(sep.p as *const u8); let mut from = 0; for i in 0..n as usize { if *p.add(i) == c { append(r, V::Text(false, (i - from) as u32, p.add(from))); from = i + 1 } } append(r, V::Text(false, n - from as u32, p.add(from))) } return r }
    let mut from = 0; while let Some(i) = index_of(s, sep, from) { append(r, part(s, from, i)); from = i + m as usize } append(r, part(s, from, n as usize)); r
}
fn space(u: u16) -> bool { matches!(u, 9..=13 | 32 | 160 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff) }
fn trim(s: V) -> V { let Text(w, n, p) = text(s).k() else { unreachable!() }; let (mut a, mut b) = (0, n as usize); unsafe { while a < b && space(unit(w, p, a)) { a += 1 } while b > a && space(unit(w, p, b - 1)) { b -= 1 } } part(s, a, b) }
fn digits(s: &[u16]) -> i64 { s.iter().fold(0i64, |a, &c| { let n = a.saturating_mul(10).saturating_add(c as i64 - 48); if n > 9007199254740991 { stop("not a whole number") } n }) }
fn is_d(u: u16) -> bool { (48..58).contains(&u) }
fn is_a(u: u16) -> bool { (65..91).contains(&u) || (97..123).contains(&u) }
fn fits(v: V, f: fn(u16) -> bool) -> V { V::Bool(if let Text(w, n, p) = v.k() { n > 0 && (0..n as usize).all(|i| f(unsafe { unit(w, p, i) })) } else { false }) }
fn int(s: V) -> V {
    if s.t & 511 == TEXT && s.t >> 32 <= 15 { // the usual: a few digits, maybe after a minus
        let b = unsafe { b8((s.t >> 32) as u32, s.p as *const u8) }; let (minus, d) = if let [b'-', d @ ..] = b { (true, d) } else { (false, b) };
        let mut n = 0i64; let mut ok = !d.is_empty(); for &c in d { ok &= c.is_ascii_digit(); n = n * 10 + (c as i64 - 48) } if ok { return V::Num(if minus { -n } else { n }) }
    }
    if let Null | Num(_) = s.k() { return s } let Text(w, n, p) = trim(s).k() else { unreachable!() }; let n = n as usize; let u = |i| unsafe { unit(w, p, i) };
    let minus = n > 0 && u(0) == 45; let from = (minus || (n > 0 && u(0) == 43)) as usize; if from == n || !(from..n).all(|i| is_d(u(i))) { return V::Null }
    let mut t = 0i64; for i in from..n { t = t.saturating_mul(10).saturating_add(u(i) as i64 - 48); if t > 9007199254740991 { stop("not a whole number") } } V::Num(if minus { -t } else { t })
}
fn joined(l: *mut ListObj, sep: V) -> V {
    let thin = |v: V| v.t & 511 == TEXT;
    if thin(sep) && items_of(l).iter().all(|&x| thin(x)) {
        let xs = items_of(l); let gap = (sep.t >> 32) as usize; let size = xs.iter().map(|x| (x.t >> 32) as usize).sum::<usize>() + gap * xs.len().saturating_sub(1); let p = raw_bytes(size); let mut o = p;
        for (i, x) in xs.iter().enumerate() { unsafe { if i > 0 { copy_nonoverlapping(sep.p as *const u8, o, gap); o = o.add(gap) } let n = (x.t >> 32) as usize; copy_nonoverlapping(x.p as *const u8, o, n); o = o.add(n) } } return V::Text(false, size as u32, p)
    }
    let all: Vec<V> = items_of(l).iter().map(|&x| str(x)).collect(); let sep = text(sep); let wide = |v: &V| matches!(v.k(), Text(true, ..));
    if wide(&sep) || all.iter().any(wide) { let mut u = Vec::new(); for (i, &x) in all.iter().enumerate() { if i > 0 { u.extend(units(sep)) } u.extend(units(x)) } return from_units(&u) }
    let n = |v: V| if let Text(_, n, _) = v.k() { n as usize } else { 0 }; let size = all.iter().map(|&x| n(x)).sum::<usize>() + n(sep) * all.len().saturating_sub(1); let p = raw_bytes(size); let mut o = 0;
    let mut w = |v: V| { let Text(_, n, q) = v.k() else { unreachable!() }; unsafe { copy_nonoverlapping(q, p.add(o), n as usize) } o += n as usize };
    for (i, &x) in all.iter().enumerate() { if i > 0 { w(sep) } w(x) } V::Text(false, size as u32, p)
}
fn cased(s: V, up: bool) -> V {
    let Text(w, n, p) = text(s).k() else { unreachable!() };
    if !w && unsafe { b8(n, p) }.is_ascii() { let b = unsafe { b8(n, p) }; return bytes(&if up { b.to_ascii_uppercase() } else { b.to_ascii_lowercase() }) }
    let mut out = Vec::new(); let mut run = String::new(); let turn = |r: &mut String, out: &mut Vec<u16>| { out.extend(if up { r.to_uppercase() } else { r.to_lowercase() }.encode_utf16()); r.clear() };
    for c in char::decode_utf16(units(s)) { match c { Ok(c) => run.push(c), Err(e) => { turn(&mut run, &mut out); out.push(e.unpaired_surrogate()) } } } turn(&mut run, &mut out); from_units(&out)
}
fn deep(v: V, d: u32) -> V {
    spend(1); if d > 5000 { stop("too deep") }
    match v.k() { List(l) if items_of(l).iter().all(|x| x.t < LIST || x.is_text()) => { spend(items_of(l).len() as i64); list(items_of(l)) } List(l) => { let n = items_of(l).len(); let r = list_cap(n); for i in 0..n { append(r, deep(items_of(l)[i], d + 1)) } V::List(r) } Map(m) => { let r = map_new(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { map_set(r, e.k, deep(e.v, d + 1)) } } V::Map(r) } _ => v }
}
fn padded(a: &[V], left: bool, c: V) -> V {
    let w = number(a[1]); spend(w.max(0)); let (s, c) = (str(a[0]), text(arg(a, 2, c))); let (Text(_, n, _), Text(_, m, _)) = (s.k(), c.k()) else { unreachable!() }; if w <= n as i64 || m == 0 { return s }
    let u = units(c); let fill = from_units(&(0..w as usize - n as usize).map(|i| u[i % u.len()]).collect::<Vec<_>>()); if left { concat(fill, s) } else { concat(s, fill) }
}
/// A stable merge sort. What the order function costs is counted per comparison, as in the interpreter, but not in the same number of comparisons.
fn merge_sort<F: FnMut(V, V) -> bool>(a: &mut [(V, V)], less: &mut F) {
    let n = a.len(); if n < 2 { return }
    if n <= 16 { for i in 1..n { let x = a[i]; let mut j = i; while j > 0 && less(x.0, a[j - 1].0) { a[j] = a[j - 1]; j -= 1 } a[j] = x } return }
    let h = n / 2; merge_sort(&mut a[..h], less); merge_sort(&mut a[h..], less); let l = a[..h].to_vec(); let (mut i, mut j, mut o) = (0, h, 0);
    while i < h && j < n { if less(a[j].0, l[i].0) { a[o] = a[j]; j += 1 } else { a[o] = l[i]; i += 1 } o += 1 } a[o..o + h - i].copy_from_slice(&l[i..]);
}
pub fn sort(a: &[V]) -> V {
    let xs = items_of(items(a[0])); spend(xs.len() as i64); let f = arg(a, 1, V::Null); let n = xs.len();
    let own = f.is_fun() && unsafe { let p = f.p as *const FnObj; (*p).nat < 0 && (*p).args == 2 };
    if let Null = f.k() && xs.iter().all(|x| x.t == NUM) { let r = lst(list(xs)); unsafe { std::slice::from_raw_parts_mut((*r).ptr, n) }.sort_unstable_by_key(|x| x.p as i64); return V::List(r) }
    // The items are set aside first: a function given may change the list.
    let v = unsafe { let p = raw(n * 32) as *mut (V, V); for (i, &x) in xs.iter().enumerate() { p.add(i).write((x, x)) } std::slice::from_raw_parts_mut(p, n) };
    if own { merge_sort(v, &mut |x, y| { let r = apply(f, &[x, y]); match r.k() { Bool(b) => b, Null => false, _ => number(r) < 0 } }) }
    else { if truthy_fn(f) { for x in v.iter_mut() { x.0 = back(f, &[x.1]) } } merge_sort(v, &mut |x, y| compare(x, y) == Ordering::Less) }
    let r = list_cap(n); for x in v.iter() { append(r, x.1) } V::List(r)
}
// `f ? back(f, x) : x` in the interpreter: any value JavaScript holds true is taken for a function, and stops if it is none.
fn truthy_fn(f: V) -> bool { match f.k() { Null | Unset | Bool(false) | Num(0) | Text(_, 0, _) => false, _ => true } }
pub fn reverse(a: &[V]) -> V { let l = items_of(items(a[0])); let r = list_cap(l.len()); for &x in l.iter().rev() { append(r, x) } if let Text(..) = a[0].k() { joined(r, lit(b"")) } else { V::List(r) } }
/// `sort(xs)` or `reverse(xs)` as a whole statement changes the list itself.
pub fn in_place(l: V, v: V) { if let (List(l), List(v)) = (l.k(), v.k()) { for i in 0..items_of(v).len() { set_at(V::List(l), V::Num(i as i64), items_of(v)[i]) } } }
fn leap(y: i64) -> bool { (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 }
fn monthdays(y: i64, m: i64) -> i64 { if m == 2 && leap(y) { 29 } else { [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1] } }
fn day_number(y: i64, m: i64, d: i64) -> i64 { let p = y - 1; p * 365 + p.div_euclid(4) - p.div_euclid(100) + p.div_euclid(400) + d + (1..m).map(|k| monthdays(y, k)).sum::<i64>() }
pub fn days(a: &[V]) -> V {
    let (y, m, d) = match a[0].k() {
        Text(..) => { let u = units(a[0]); if u.len() != 10 || u[4] != 45 || u[7] != 45 || !u.iter().enumerate().all(|(i, &c)| i == 4 || i == 7 || is_d(c)) { return V::Null } (V::Num(digits(&u[..4])), V::Num(digits(&u[5..7])), V::Num(digits(&u[8..]))) }
        List(_) => (at(a[0], V::Num(0)), at(a[0], V::Num(1)), at(a[0], V::Num(2))), _ => (a[0], arg(a, 1, V::Null), arg(a, 2, V::Null)),
    };
    if let (Null, _, _) | (_, Null, _) | (_, _, Null) = (y.k(), m.k(), d.k()) { return V::Null } let (y, m, d) = (number(y), number(m), number(d));
    if y > 20_000_000_000_000 { stop("not a whole number") } if y < 1 || !(1..=12).contains(&m) || d < 1 || d > monthdays(y, m) { V::Null } else { whole(day_number(y, m, d)) }
}
fn ymd3(v: V) -> Option<(i64, i64, i64)> {
    let n = match v.k() { Num(n) => n, _ => match days(&[v]).k() { Num(n) => n, _ => return None } }; if !(1..=4000000).contains(&n) { stop("day number out of range") }
    let (mut y, mut m) = (n / 366 + 1, 1); while day_number(y + 1, 1, 1) <= n { y += 1 } let mut n = n - day_number(y, 1, 1) + 1; while n > monthdays(y, m) { n -= monthdays(y, m); m += 1 } Some((y, m, n))
}
pub fn enumerate(a: &[V]) -> V { let l = items_of(items(a[0])); let r = list_cap(l.len()); for (i, &x) in l.iter().enumerate() { spend(1); append(r, list(&[V::Num(i as i64), x])) } V::List(r) }
/// Goes over the items as JavaScript does: as many as there were at the start, each read when its turn comes.
fn each(xs: V, mut f: impl FnMut(V, usize) -> bool) { let l = items(xs); let n = items_of(l).len(); for i in 0..n { let s = items_of(l); if i >= s.len() || !f(s[i], i) { break } } }
fn first(xs: V, v: V) -> V { let mut at = -1; each(xs, |x, j| { if if let Fun(_) = v.k() { truth(back(v, &[x, V::Num(j as i64)])) } else { same(x, v) } { at = j as i64; false } else { true } }); V::Num(at) }
fn entries(v: V) -> V { let Map(m) = v.k() else { if let Null = v.k() { return list(&[]) } stop("expected map") }; let r = list_cap(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { spend(1); append(r, list(&[unkey(e.k), e.v])) } } V::List(r) }
fn keep(xs: V, f: V) -> *mut ListObj { let r = list_cap(4); each(xs, |x, j| { if truth(back(f, &[x, V::Num(j as i64)])) { append(r, x) } true }); r }
pub fn grid(a: &[V]) -> V { let (h, w, v) = (number(a[0]).max(0), number(a[1]).max(0), arg(a, 2, V::Null)); spend(h.saturating_add(h.saturating_mul(w))); let r = list_cap(h as usize); let plain = !matches!(v.k(), List(_) | Map(_)); if plain { spend(h.saturating_mul(w)) } for _ in 0..h { let row = list_cap(w as usize); if plain { unsafe { std::slice::from_raw_parts_mut((*row).ptr, w as usize).fill(v); (*row).len = w as u32 } } else { for _ in 0..w { append(row, deep(v, 0)) } } append(r, V::List(row)) } V::List(r) }
fn tokens(s: V) -> V {
    let u = units(text(s)); let r = list_cap(8); let mut i = 0;
    while i < u.len() { let a = i; if is_d(u[i]) { while i < u.len() && is_d(u[i]) { i += 1 } spend(1); append(r, V::Num(digits(&u[a..i]))) } else if is_a(u[i]) { while i < u.len() && is_a(u[i]) { i += 1 } spend(1); append(r, from_units(&u[a..i])) } else { i += 1; if !space(u[a]) { spend(1); append(r, chr1(u[a])) } } } V::List(r)
}
fn words(s: V) -> V { let u = units(text(s)); let r = list_cap(4); let mut i = 0; while i < u.len() { if space(u[i]) { i += 1; continue } let a = i; while i < u.len() && !space(u[i]) { i += 1 } append(r, part(s, a, i)) } V::List(r) }
fn two(n: i64) -> V { padded(&[V::Num(n), V::Num(2)], true, lit(b"0")) }
fn free(f: impl FnOnce() -> V) -> V { unsafe { let was = FUEL; let r = f(); FUEL = was; r } }
type Nat = (&'static str, usize, fn(&[V]) -> V);
/// Name, how many values it needs, and what it does.
pub static NAT: &[Nat] = &[
    ("len", 1, |a| len(a[0])), ("push", 2, |a| push(a[0], a[1])),
    ("pop", 1, |a| { if let Map(_) = a[0].k() { return remove(&[a[0], arg(a, 1, V::Null)]) } let l = lst(a[0]); let n = items_of(l).len(); if n == 0 { V::Null } else if let Null = arg(a, 1, V::Null).k() { take(l, n - 1) } else { take(l, spot(l, a[1])) } }),
    ("shift", 1, |a| { let l = lst(a[0]); if items_of(l).is_empty() { V::Null } else { take(l, 0) } }),
    ("insert", 3, |a| { let l = lst(a[0]); let n = items_of(l).len(); let i = number(a[1]).clamp(0, n as i64) as usize; append(l, V::Null); unsafe { let p = (*l).ptr.add(i); copy(p, p.add(1), n - i); p.write(a[2]) } a[0] }),
    ("remove", 2, remove), ("keys", 1, |a| if let Null = a[0].k() { list(&[]) } else if let Map(_) = a[0].k() { V::List(items(a[0])) } else { stop("expected map") }),
    ("values", 1, |a| match a[0].k() { Null => list(&[]), Map(m) => { let r = list_cap(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { append(r, e.v) } } V::List(r) } _ => stop("expected map") }),
    ("entries", 1, |a| entries(a[0])), ("has", 2, |a| V::Bool(has(a[0], a[1]))), ("get", 2, |a| match at(a[0], a[1]) { V::Null => arg(a, 2, V::Null), v => v }),
    ("str", 1, |a| str(a[0])), ("int", 1, |a| int(match a[0].k() { Null | Num(_) => a[0], _ => text(a[0]) })), ("kind", 1, |a| lit(kind_of(a[0]).as_bytes())),
    ("isdigit", 1, |a| fits(a[0], is_d)), ("isalpha", 1, |a| fits(a[0], is_a)), ("isalnum", 1, |a| fits(a[0], |u| is_d(u) || is_a(u))), ("isupper", 1, |a| fits(a[0], |u| (65..91).contains(&u))), ("islower", 1, |a| fits(a[0], |u| (97..123).contains(&u))), ("isspace", 1, |a| fits(a[0], space)),
    ("ord", 1, |a| if let Text(w, n, p) = text(a[0]).k() { if n == 0 { stop("ord of empty text") } V::Num(unsafe { unit(w, p, 0) } as i64) } else { V::Null }), ("chr", 1, |a| chr1(number(a[0]) as u16)),
    ("split", 1, |a| if let Null = arg(a, 1, V::Null).k() { words(a[0]) } else { V::List(split_by(a[0], a[1])) }), ("tokens", 1, |a| tokens(a[0])), ("join", 1, |a| joined(items(a[0]), arg(a, 1, lit(b"")))), ("chars", 1, |a| list(items_of(items(a[0])))),
    ("slice", 1, slice), ("replace", 3, |a| { let l = split_by(a[0], a[1]); joined(l, str(a[2])) }), ("upper", 1, |a| cased(a[0], true)), ("lower", 1, |a| cased(a[0], false)), ("trim", 1, |a| trim(a[0])),
    ("starts", 2, |a| { let (Text(_, n, _), Text(_, m, _)) = (text(a[0]).k(), text(a[1]).k()) else { unreachable!() }; V::Bool(m <= n && same(part(a[0], 0, m as usize), a[1])) }),
    ("ends", 2, |a| { let (Text(_, n, _), Text(_, m, _)) = (text(a[0]).k(), text(a[1]).k()) else { unreachable!() }; V::Bool(m <= n && same(part(a[0], (n - m) as usize, n as usize), a[1])) }),
    ("find", 2, |a| match (a[0].k(), a[1].k()) { (_, Fun(_)) => first(a[0], a[1]), (Text(..), Text(..)) => V::Num(index_of(a[0], a[1], 0).map_or(-1, |i| i as i64)), (Text(..), _) => V::Num(-1), _ => first(a[0], a[1]) }),
    ("count", 2, |a| match (a[0].k(), a[1].k()) { (_, Fun(_)) => V::Num(items_of(keep(a[0], a[1])).len() as i64), (Text(..), Text(_, n, _)) => V::Num(if n == 0 { 0 } else { items_of(split_by(a[0], a[1])).len() as i64 - 1 }), (Text(..), _) => V::Num(0), _ => { let mut n = 0; each(a[0], |x, _| { n += same(x, a[1]) as i64; true }); V::Num(n) } }),
    ("sum", 1, |a| { let f = arg(a, 1, V::Null); let g = truthy_fn(f); let mut t = V::Num(0); each(a[0], |x, _| { t = whole(or0(t) + or0(if g { back(f, &[x]) } else { x })); true }); t }),
    ("min", 0, |a| extreme(a, Ordering::Less)), ("max", 0, |a| extreme(a, Ordering::Greater)), ("abs", 1, |a| V::Num(number(a[0]).abs())),
    ("range", 1, |a| { let (s, e, t) = range_of(a); let n = steps(s, e, t); let r = list_cap(n as usize); for i in 0..n { append(r, V::Num(s + i * t)) } V::List(r) }), ("grid", 2, grid),
    ("map", 2, |a| { let r = list_cap(if a[0].t == LIST { items_of(a[0].list_at()).len() } else { 4 }); each(a[0], |x, j| { append(r, back(a[1], &[x, V::Num(j as i64)])); true }); V::List(r) }), ("filter", 2, |a| V::List(keep(a[0], a[1]))),
    ("reduce", 2, |a| { let (mut f, mut s) = (a[1], arg(a, 2, V::Null)); if let Fun(_) = s.k() { std::mem::swap(&mut f, &mut s) } let mut r = s; each(a[0], |x, j| { r = if j == 0 && matches!(s.k(), Null) { x } else { apply(f, &[r, x]) }; true }); r }),
    ("any", 1, |a| { let f = arg(a, 1, V::Null); let g = truthy_fn(f); let mut r = false; each(a[0], |x, _| { r = truth(if g { back(f, &[x]) } else { x }); !r }); V::Bool(r) }), ("all", 1, |a| { let f = arg(a, 1, V::Null); let g = truthy_fn(f); let mut r = true; each(a[0], |x, _| { r = truth(if g { back(f, &[x]) } else { x }); r }); V::Bool(r) }),
    ("unique", 1, |a| { let r = list_cap(4); each(a[0], |x, _| { let n = items_of(r); spend(1 + (n.len() as i64 >> 3)); if !n.iter().any(|&y| same(x, y)) { append(r, x) } true }); V::List(r) }), ("enumerate", 1, enumerate),
    ("zip", 2, |a| { let (x, y) = (items_of(items(a[0])), items_of(items(a[1]))); let r = list_cap(x.len()); for (&p, &q) in x.iter().zip(y.iter()) { append(r, list(&[p, q])) } V::List(r) }), ("reverse", 1, reverse), ("sort", 1, sort), ("desc", 1, |a| V::Desc(put(a[0]))),
    ("group", 2, |a| { let m = map_new(4); each(a[0], |x, _| { let k = real_key(back(a[1], &[x])); let l = match at(V::Map(m), k) { V::Null => { let l = list_cap(4); map_set(m, k, V::List(l)); l } v => lst(v) }; append(l, x); true }); V::Map(m) }),
    ("repeat", 2, |a| { let c = number(a[1]).max(0); let n = match a[0].k() { Text(_, n, _) => n as usize, List(l) => items_of(l).len(), _ => stop("expected text or list") }; spend((c as f64 * n as f64 / 8.0).min(1e18) as i64); let one = match a[0].k() { List(l) => items_of(l), _ => &[] }; if n == 0 { return if let List(_) = a[0].k() { list(&[]) } else { lit(b"") } } if let List(_) = a[0].k() { let r = list_cap(n * c as usize); for _ in 0..c { for &x in one.iter() { append(r, x) } } return V::List(r) } let l = list_cap(c as usize); for _ in 0..c { append(l, a[0]) } joined(l, lit(b"")) }),
    ("pad", 2, |a| padded(a, true, lit(b"0"))), ("padr", 2, |a| padded(a, false, lit(b" "))), ("copy", 1, |a| deep(a[0], 0)), ("days", 1, days),
    ("ymd", 1, |a| ymd3(a[0]).map_or(V::Null, |(y, m, d)| list(&[V::Num(y), V::Num(m), V::Num(d)]))), ("date", 1, |a| ymd3(a[0]).map_or(V::Null, |(y, m, d)| from_str(&format!("{y:04}-{m:02}-{d:02}")))),
    ("weekday", 1, |a| match a[0].k() { Num(n) => n, _ => match days(&[a[0]]).k() { Num(n) => n, _ => return V::Null } }.rem_euclid(7).pipe(|n| V::Num(if n == 0 { 7 } else { n }))), ("monthdays", 2, |a| { let (y, m) = (number(a[0]), number(a[1])); if !(1..=12).contains(&m) { stop("no such month") } V::Num(monthdays(y, m)) }), ("leap", 1, |a| V::Bool(leap(number(a[0])))),
    ("minutes", 1, |a| { let u = units(text(a[0])); let n = u.len(); if n < 4 || u[n - 3] != 58 || !u.iter().enumerate().all(|(i, &c)| i == n - 3 || is_d(c)) { return V::Null } let h = u[..n - 3].iter().fold(0i64, |a, &c| a.saturating_mul(10).saturating_add(c as i64 - 48)); whole(h.saturating_mul(60).saturating_add(digits(&u[n - 2..]))) }),
    ("clock", 1, |a| { let n = number(a[0]); let h = n.div_euclid(60); free(|| concat(concat(two(h), lit(b":")), two(n - 60 * h))) }),
];
trait Pipe: Sized { fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R { f(self) } }
impl Pipe for i64 {}
pub fn remove(a: &[V]) -> V { match a[0].k() { Map(m) => { let v = at(a[0], a[1]); if let Some(k) = key(a[1]) { map_del(m, k) } v } List(l) => take(l, spot(l, a[1])), _ => stop("expected list or map") } }

// ---- a whole program: its attempts, ordered once by how many of its own examples each gets right
pub type Main = &'static One;
/// One attempt, compiled twice: `fast` guesses that some of its input are numbers or lists, `slow` guesses nothing. They are the same where there was nothing to guess.
/// `wrong` is set by the first wrong guess, and from then on only `slow` runs. `plain` says of each that its answers surely hold no function and nothing inside itself.
pub struct One { pub fast: fn(V) -> V, pub slow: fn(V) -> V, pub wrong: Flag, pub plain: (bool, bool) }
pub struct Program { pub mains: &'static [Main], pub examples: &'static [(&'static str, &'static str)] }
#[inline]
fn attempt_once(main: fn(V) -> V, plain: bool, input: V, fuel: i64) -> std::thread::Result<V> {
    unsafe { FUEL = fuel; DEPTH = 0 }
    std::panic::catch_unwind(|| { let v = main(input); if plain && unsafe { !DEEP } { v } else { answer(v) } })
}
/// One attempt with its own fuel, or why it stopped. After a wrong guess the input is made again from `raw`, since the run may have changed it.
#[inline]
pub fn attempt(main: Main, input: V, raw: &[u8], fuel: i64) -> Result<V, Option<&'static str>> {
    let why = |e: Box<dyn std::any::Any + Send>| if let Some(u) = e.downcast_ref::<Unsupported>() { Some(u.0) } else { None };
    if main.wrong.load(Relaxed) { return attempt_once(main.slow, main.plain.1, input, fuel).map_err(why) }
    attempt_once(main.fast, main.plain.0, input, fuel).or_else(|e| if e.is::<Wrong>() { main.wrong.store(true, Relaxed); attempt_once(main.slow, main.plain.1, from_json(raw), fuel) } else { Err(e) }).map_err(why)
}
fn canon(v: &[u8]) -> String { // equal answers as equal text: keys in one order
    fn go(v: V) -> String { match v.k() { List(l) => format!("[{}]", items_of(l).iter().map(|&x| go(x)).collect::<Vec<_>>().join(",")), Map(m) => { let mut k: Vec<String> = ents(m).iter().filter(|e| !matches!(e.k.k(), Unset)).map(|e| go(e.k) + ":" + &go(e.v)).collect(); k.sort(); format!("{{{}}}", k.join(",")) } _ => String::from_utf8(to_json(v)).unwrap() } }
    go(from_json(v))
}
impl Program {
    pub fn order(&self) -> Result<Vec<Main>, &'static str> {
        let mut t: Vec<(usize, usize)> = (0..self.mains.len()).map(|j| (0, j)).collect();
        if t.len() > 1 { for x in &mut t { for (given, want) in self.examples { unsafe { reset() } match attempt(self.mains[x.1], from_json(given.as_bytes()), given.as_bytes(), 400_000) { Ok(v) => { let got = to_json(v); if canon(&got) == canon(want.as_bytes()) { x.0 += 1 } } Err(Some(u)) => return Err(u), _ => {} } } } }
        t.sort_by(|a, b| b.cmp(a)); Ok(t.into_iter().map(|x| self.mains[x.1]).collect())
    }
    /// The answer of the first attempt that does not stop. `input` was made from `raw`, and is made again if an attempt stops half way.
    #[inline]
    pub fn run(order: &[Main], input: V, raw: &[u8]) -> Result<V, Option<&'static str>> {
        match attempt(order[0], input, raw, 3_000_000) { Err(None) => { for m in &order[1..] { match attempt(*m, from_json(raw), raw, 3_000_000) { Err(None) => {} r => return r } } Err(None) } r => r }
    }
}
