//! What a compiled tock program runs on. Values are one word of 8 bytes and are copied, never counted: everything a run makes lives in one arena
//! that is thrown away whole at the end. Texts are UTF-16 units as in the interpreter, one byte each while they all fit in one.
//! Every rule here is the interpreter's. Any stop is a panic with a message, and the program's next `main` is then tried.
//! Functions that say "only for" trust what types.mjs proved about their values and do not look again.
#![allow(static_mut_refs, clippy::missing_safety_doc, unexpected_cfgs)]
#![cfg_attr(bare, no_std)]
#[cfg(bare)]
extern crate alloc;
#[cfg(bare)]
extern crate core as std;
#[cfg(bare)]
#[path = "bare.rs"]
pub mod sys;
#[cfg(bare)]
use sys::*;
use std::cmp::Ordering;
use std::ptr::{copy, copy_nonoverlapping};
pub use std::sync::atomic::AtomicUsize as Count;
use std::sync::atomic::Ordering::Relaxed;

/// A value, in one word. A number is itself times two and one more. Of everything else the low four bits say what it is, and the rest is where it is kept, so that a list proven to be one is reached with
/// no more than an offset. A text of up to seven letters of one byte lies in the word itself, its length in bits 4 to 7 and its letters above, and so does one of up to three letters of two bytes, from bit 16 on. Two such texts, numbers, bools or nulls are the same when their words are.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct V(u64);
/// What a value is, to match on. The letters of a text are where the value is that `k` was asked of, and no longer than it.
#[derive(Clone, Copy)]
pub enum K { Unset, Null, Bool(bool), Num(i64), Text(bool, u32, *const u8), List(*mut ListObj), Map(*mut MapObj), Fun(*const FnObj), Desc(*const V) }
use K::*;
/// The low four bits. 0 is null, not set, a bool, or what `desc` gave, which is told from them by its size. The four that end in the bits 10 only say where the value is, so that two words that differ may still be of the same value. A text of two bytes a letter is `WIDE`, and then at least one letter needs them.
const LIST: u64 = 2;
const MAP: u64 = 6;
const LONG: u64 = 10;
const WIDE: u64 = 14;
const FUN: u64 = 4;
const SHORT: u64 = 8;
const ODD: u64 = 12;
#[allow(non_snake_case, non_upper_case_globals)]
impl V {
    /// Null is all zeros, so that it is 0 where it counts as a number.
    pub const Null: V = V(0);
    pub const Unset: V = V(16);
    #[inline(always)] pub const fn Bool(b: bool) -> V { V(32 | (b as u64) << 4) }
    #[inline(always)] pub const fn Num(n: i64) -> V { V((n as u64) << 1 | 1) }
    #[inline(always)] pub fn List(l: *mut ListObj) -> V { V(l as u64 + LIST) }
    #[inline(always)] pub fn Map(m: *mut MapObj) -> V { V(m as u64 + MAP) }
    #[inline(always)] pub fn Fun(f: *const FnObj) -> V { V(f as u64 + FUN) }
    #[inline(always)] fn Desc(v: *const V) -> V { V(v as u64) }
    #[inline(always)] fn sort(self) -> u64 { self.0 & 15 }
    #[inline(always)]
    pub fn k(&self) -> K {
        let w = self.0; if w & 1 == 1 { return Num(self.n()) }
        match w & 15 {
            0 => match w { 0 => Null, 16 => Unset, 32 => Bool(false), 48 => Bool(true), _ => Desc(w as *const V) },
            LIST => List(self.list()), MAP => Map(self.map()), FUN => Fun(self.fun()),
            // The letters of a short text are the bytes of this word above the lowest.
            SHORT => Text(false, self.short_len() as u32, unsafe { (self as *const V as *const u8).add(1) }),
            ODD => Text(true, self.short_len() as u32, unsafe { (self as *const V as *const u8).add(2) }),
            s => unsafe { let o = self.long(); Text(s == WIDE, (*o).len, (*o).ptr) }
        }
    }
    #[inline(always)] pub fn is_num(self) -> bool { self.0 & 1 == 1 }
    #[inline(always)] pub fn is_fun(self) -> bool { self.sort() == FUN }
    #[inline(always)] pub fn is_list(self) -> bool { self.sort() == LIST }
    #[inline(always)] pub fn is_map(self) -> bool { self.sort() == MAP }
    #[inline(always)] pub fn is_short(self) -> bool { self.sort() == SHORT }
    #[inline(always)] fn is_text(self) -> bool { self.0 & 9 == 8 }
    /// A text of one byte a letter.
    #[inline(always)] fn is_thin(self) -> bool { self.0 & 13 == 8 }
    #[inline(always)] pub fn is_null(self) -> bool { self.0 == 0 }
    /// Whether the word only says where the value is.
    #[inline(always)] fn is_kept(self) -> bool { self.0 & 3 == 2 }
    /// Only for a number, or a null, which is 0.
    #[inline(always)] pub fn n(self) -> i64 { self.0 as i64 >> 1 }
    /// Only for a bool.
    #[inline(always)] pub fn b(self) -> bool { self.0 & 16 != 0 }
    #[inline(always)] fn list(self) -> *mut ListObj { self.0.wrapping_sub(LIST) as *mut ListObj }
    #[inline(always)] fn map(self) -> *mut MapObj { self.0.wrapping_sub(MAP) as *mut MapObj }
    #[inline(always)] fn fun(self) -> *const FnObj { self.0.wrapping_sub(FUN) as *const FnObj }
    #[inline(always)] fn long(self) -> *mut TextObj { (self.0 & !15) as *mut TextObj }
    #[inline(always)] fn short_len(self) -> usize { (self.0 >> 4 & 15) as usize }
    /// How many units a text has.
    #[inline(always)] fn units(self) -> usize { if self.0 & 11 == 8 { self.short_len() } else { unsafe { (*self.long()).len as usize } } }
}
/// Whether both are numbers, in one comparison.
#[inline(always)]
fn nums(a: V, b: V) -> bool { a.0 & b.0 & 1 == 1 }
/// A text that does not fit in a word: where its units are, how many, and how many bytes behind them nobody has used yet. The first text that goes on from this one takes those, and is not copied.
#[repr(C, align(16))]
pub struct TextObj { ptr: *const u8, len: u32, room: u32 }
unsafe impl Sync for TextObj {}
impl TextObj { pub const fn of(s: &'static [u8]) -> TextObj { TextObj { ptr: s.as_ptr(), len: s.len() as u32, room: 0 } } }
pub struct ListObj { ptr: *mut V, len: u32, cap: u32 }
#[repr(C)] #[derive(Clone, Copy)]
pub struct Ent { k: V, v: V }
/// `mask` is 0 while there is no index.
pub struct MapObj { ents: *mut Ent, used: u32, cap: u32, live: u32, idx: *mut u32, mask: u32 }
pub type Env = *const *mut V;
#[repr(align(16))]
pub struct FnObj { pub code: fn(Env, &[V]) -> V, pub env: Env, pub args: u32, pub nat: i32 }
unsafe impl Sync for FnObj {}

pub static mut FUEL: i64 = 0;
pub static mut DEPTH: i32 = 0;
/// Whether any input so far held a number further than 2^26 from 0: then no copy of a program is run that counts on there being none.
pub static mut FAR: bool = false;
/// Whether any input so far went deeper than 1,000 levels.
static mut DEEP: bool = false;
/// Why a run ended early. `Wrong`: the input is not what the code guessed, and the run starts again in code that guesses nothing. `Unsupported`: something the interpreter does that compiled code does not. It is reported as such and never taken for a stop.
#[derive(Clone, Copy)]
pub enum Halt { Stop, Wrong, Unsupported(&'static str) }
/// What the system gives a program: here through the standard library, on any platform. With `--cfg bare` it is bare.rs instead, which needs no library at all and has the same functions.
#[cfg(not(bare))]
pub mod sys {
    use super::{Halt, V};
    use std::alloc::{Layout, alloc_zeroed, dealloc};
    #[cold] #[inline(never)]
    pub fn throw(h: Halt) -> ! { std::panic::resume_unwind(Box::new(h)) }
    /// One run, or why it was stopped. A panic inside the runtime is a stop too. Where a panic ends the program, as in a page, nothing comes back from one.
    #[inline(always)]
    pub fn caught(main: fn(V) -> V, plain: bool, input: V) -> Result<V, Halt> { if cfg!(panic = "abort") { return Ok(super::one_run(main, plain, input)) } std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::one_run(main, plain, input))).map_err(|e| *e.downcast_ref::<Halt>().unwrap_or(&Halt::Stop)) }
    #[cold] #[inline(never)]
    pub fn mistake(why: &'static str) -> ! { panic!("{why}") }
    /// Memory, all zeros, or null.
    pub unsafe fn pages(n: usize) -> *mut u8 { unsafe { alloc_zeroed(Layout::from_size_align_unchecked(n, 16)) } }
    pub unsafe fn unpages(p: *mut u8, n: usize) { unsafe { dealloc(p, Layout::from_size_align_unchecked(n, 16)) } }
}
#[cfg(not(bare))]
use sys::*;
/// Stops the run. The words are for who reads the code: no part of them goes into the program.
#[inline(always)]
pub fn stop(_why: &'static str) -> ! { stopped() }
#[cold] #[inline(never)]
pub fn stopped() -> ! { throw(Halt::Stop) }
/// `stop` where a value is wanted.
#[inline(always)]
pub fn never(why: &'static str) -> V { stop(why) }
#[cold] #[inline(never)]
pub fn unsupported(why: &'static str) -> ! { throw(Halt::Unsupported(why)) }
#[cold] #[inline(never)]
fn wrong() -> ! { throw(Halt::Wrong) }
/// Sums of numbers that types.mjs has shown to stay under 2^53, which says to LLVM that they do not go round.
#[inline(always)] pub fn plus(a: i64, b: i64) -> i64 { unsafe { a.unchecked_add(b) } }
#[inline(always)] pub fn less(a: i64, b: i64) -> i64 { unsafe { a.unchecked_sub(b) } }
#[inline(always)] pub fn by(a: i64, b: i64) -> i64 { unsafe { a.unchecked_mul(b) } }
#[inline(always)] pub fn a_number(v: V) -> i64 { if v.is_num() { v.n() } else { wrong() } }
/// What `int` makes, no further from 0 than the first copy of a program counts on.
#[inline(always)] pub fn a_near(v: V) -> V { if v.is_num() && v.n().unsigned_abs() > 1 << 26 { wrong() } v }
/// Null holds 0, and is 0 in arithmetic.
#[inline(always)] pub fn number_or_null(v: V) -> V { if v.is_num() || v.is_null() { v } else { wrong() } }
#[inline(always)] pub fn a_list(v: V) -> V { if v.is_list() { v } else { wrong() } }
/// A value that is its word: no longer text, no list, no map. What it is held against is then the same only if the words are.
#[inline(always)] pub fn a_word(v: V) -> V { if v.is_kept() { wrong() } v }
/// Something, not nothing.
#[inline(always)] pub fn there(v: V) -> V { if !v.is_null() { v } else { wrong() } }
#[inline(always)]
pub fn spend(n: i64) { unsafe { FUEL -= n; if FUEL < 0 { stop("too long") } } }
/// Compiled code adds up its own steps in `w` and takes them from the fuel now and then: here at each pass of a loop, and in `done` when a function ends.
/// So a program that runs out stops a little later than it would step by step, and one that does not run out is never stopped.
#[inline(always)]
pub fn tick(w: &mut i64) { if *w > 1000 { spend(*w); *w = 0 } }
#[inline(always)]
pub fn done<T>(w: i64, v: T) -> T { spend(w); v }
/// The end of a function of the program: its steps go back with its answer to the one that called it, unless they are many.
#[inline(always)]
pub fn gives<T>(w: i64, v: T) -> (T, i64) { if w > 1000 { spend(w); (v, 0) } else { (v, w) } }
/// How deep a function is that is called from this deep. One that may have others called by a built-in, or through a value, writes it down for them (`tell`), and puts back what was there.
#[inline(always)]
pub fn deeper(d: i32) -> i32 { if d >= 400 { stop("too deep") } d + 1 }
#[inline(always)]
pub fn tell(d: i32) -> i32 { unsafe { std::mem::replace(&mut DEPTH, d) } }
#[inline(always)]
pub fn enter() { unsafe { DEPTH += 1; if DEPTH > 400 { stop("too deep") } } }
#[inline(always)]
pub fn leave() { unsafe { DEPTH -= 1 } }

// ---- the arena
// Before the first use the arena is an empty one here, so its two ends always point at something.
static mut NONE: [u128; 1] = [0];
static mut CUR: *mut u8 = &raw mut NONE as *mut u8;
static mut END: *mut u8 = &raw mut NONE as *mut u8;
/// The newest piece of the arena, and how large all of them are together. A piece starts with where the one before it is and with its own size.
static mut LAST: *mut Piece = std::ptr::null_mut();
static mut TOTAL: usize = 0;
/// Pieces that were given back by `release`, to be used before a new one is asked for: the newest, as above.
static mut SPARES: *mut Piece = std::ptr::null_mut();
type Piece = (*mut u8, usize);
const LIMIT: usize = 3 << 30;
/// What is kept free at the end of every piece of the arena, so that `run` may read and write a little too far.
const SPARE: usize = 32;
#[cold] #[inline(never)]
fn more(size: usize) -> *mut u8 {
    unsafe {
        let (mut at, mut p) = (&raw mut SPARES, SPARES);
        while !p.is_null() { let next = &raw mut (*p).0 as *mut *mut Piece; if (*p).1 >= size + 32 + SPARE { *at = *next; *next = LAST; LAST = p; let q = (p as *mut u8).add(16); CUR = q.add((size + 15) & !15); END = (p as *mut u8).add((*p).1 - SPARE); return q } at = next; p = *next }
        let n = (size + 32 + SPARE).max(1 << 20).max(TOTAL.min(1 << 28));
        if TOTAL + n > LIMIT { stop("out of memory") }
        let p = pages(n);
        if p.is_null() { stop("out of memory") }
        (p as *mut (*mut u8, usize)).write((LAST as *mut u8, n)); LAST = p as *mut _; TOTAL += n; let p = p.add(16); CUR = p.add((size + 15) & !15); END = (LAST as *mut u8).add(n - SPARE); p
    }
}
/// Room for so many bytes. Every piece starts at a multiple of 16.
#[inline(always)]
fn raw(size: usize) -> *mut u8 { unsafe { let size = (size + 15) & !15; let p = CUR; if (END as usize - p as usize) < size { return more(size) } CUR = p.add(size); p } }
#[inline(always)]
fn put<T>(x: T) -> *mut T { let p = raw(std::mem::size_of::<T>()) as *mut T; unsafe { p.write(x) }; p }
/// A list written out in the program, of what is written out too, that nothing ever changes: made once, of `size` bytes, where it outlasts the runs.
#[inline(always)] pub fn lasting(at: *mut V, size: usize, make: impl FnOnce() -> V) -> V { unsafe { if (*at).0 == V::Unset.0 { *at = beside(size, make) } *at } }
/// Where such lists go, and how far that reaches.
static mut BESIDE: (*mut u8, *mut u8) = (&raw mut NONE as *mut u8, &raw mut NONE as *mut u8);
#[cold] #[inline(never)]
fn beside(size: usize, make: impl FnOnce() -> V) -> V {
    unsafe {
        if (BESIDE.1 as usize - BESIDE.0 as usize) < size { let n = size.max(1 << 14); let p = pages(n); if p.is_null() { stop("out of memory") } BESIDE = (p, p.add(n)) }
        let was = (CUR, END); (CUR, END) = BESIDE; let v = make(); BESIDE.0 = CUR; (CUR, END) = was; v
    }
}
/// Everything made so far is gone, and the largest piece is kept for what comes. Nothing may be used after this.
pub unsafe fn reset() {
    unsafe {
        LETTERS.0 = 0; while !SPARES.is_null() { let p = SPARES; SPARES = (*p).0 as *mut Piece; (*p).0 = LAST as *mut u8; LAST = p }
        if LAST.is_null() { return } let mut keep = LAST; let mut p = (*keep).0 as *mut Piece;
        while !p.is_null() { let next = (*p).0 as *mut Piece; let less = if (*p).1 > (*keep).1 { std::mem::replace(&mut keep, p) } else { p }; unpages(less as *mut u8, (*less).1); p = next }
        (*keep).0 = std::ptr::null_mut(); LAST = keep; TOTAL = (*keep).1; CUR = (keep as *mut u8).add(16); END = (keep as *mut u8).add(TOTAL - SPARE)
    }
}
/// How far the arena is filled.
#[derive(Clone, Copy)]
pub struct Mark { cur: *mut u8, end: *mut u8, last: *mut Piece, letters: *mut ListObj }
#[inline(always)]
pub fn mark() -> Mark { unsafe { Mark { cur: CUR, end: END, last: LAST, letters: LETTERS.1 } } }
/// Everything made since the mark is gone. The compiler has proved that nothing leads there any more; the one list kept here is forgotten if it is from after the mark.
#[inline(always)]
pub unsafe fn release(m: Mark) { unsafe { if LAST != m.last { spare(m.last) } CUR = m.cur; END = m.end; if LETTERS.1 != m.letters { LETTERS.0 = 0 } } }
#[cold] #[inline(never)]
unsafe fn spare(last: *mut Piece) { unsafe { while LAST != last { let p = LAST; LAST = (*p).0 as *mut Piece; (*p).0 = SPARES as *mut u8; SPARES = p } } }
/// Copies a few values, or many, without a call when they are at most sixteen: two pieces that may overlap.
#[inline(always)]
unsafe fn words(p: *const V, to: *mut V, n: usize) {
    unsafe {
        macro_rules! ends { ($k:literal) => {{ let (a, b) = ((p as *const [V; $k]).read(), (p.add(n - $k) as *const [V; $k]).read()); (to as *mut [V; $k]).write(a); (to.add(n - $k) as *mut [V; $k]).write(b) }} }
        if n > 16 { copy_nonoverlapping(p, to, n) } else if n >= 8 { ends!(8) } else if n >= 4 { ends!(4) } else if n >= 2 { ends!(2) } else if n == 1 { to.write(*p) }
    }
}
/// Copies values from a list to the newest piece of the arena, four at a time, which is one question for up to four values and not one for each size. Up to three more are read and written than asked for: behind the newest piece
/// nothing is yet.
#[inline(always)]
unsafe fn run(p: *const V, to: *mut V, n: usize) { type Four = std::mem::MaybeUninit<[V; 4]>; let mut i = 0; while i < n { unsafe { (to.add(i) as *mut Four).write((p.add(i) as *const Four).read()) } i += 4 } }
/// The same for bytes, up to thirty-two.
#[inline(always)]
unsafe fn letters_to(p: *const u8, to: *mut u8, n: usize) {
    unsafe {
        macro_rules! ends { ($k:literal) => {{ let (a, b) = ((p as *const [u8; $k]).read(), (p.add(n - $k) as *const [u8; $k]).read()); (to as *mut [u8; $k]).write(a); (to.add(n - $k) as *mut [u8; $k]).write(b) }} }
        if n > 32 { copy_nonoverlapping(p, to, n) } else if n >= 16 { ends!(16) } else if n >= 8 { ends!(8) } else if n >= 4 { ends!(4) } else if n >= 2 { ends!(2) } else if n == 1 { to.write(*p) }
    }
}
#[inline(always)]
pub fn cell(v: V) -> *mut V { put(v) }
pub fn envs(cells: &[*mut V]) -> Env { let p = raw(cells.len() * 8) as *mut *mut V; unsafe { copy_nonoverlapping(cells.as_ptr(), p, cells.len()) }; p }
#[inline]
pub fn lambda(code: fn(Env, &[V]) -> V, env: Env, args: u32) -> V { V::Fun(put(FnObj { code, env, args, nat: -1 })) }

// ---- texts
/// A text of up to seven letters of one byte: `bits` holds them, the first one lowest, and nothing above the last.
#[inline(always)]
const fn short(n: usize, bits: u64) -> V { V(SHORT | (n as u64) << 4 | bits << 8) }
/// A text written in the program, of up to seven letters.
#[inline(always)]
pub const fn tiny(s: &[u8]) -> V { let (mut b, mut i) = (0, 0); while i < s.len() { b |= (s[i] as u64) << (8 * i); i += 1 } short(s.len(), b) }
/// A longer one.
#[inline(always)]
pub fn long(t: &'static TextObj) -> V { V(t as *const TextObj as u64 + LONG) }
#[inline(always)]
unsafe fn b8<'a>(n: u32, p: *const u8) -> &'a [u8] { unsafe { std::slice::from_raw_parts(p, n as usize) } }
#[inline(always)]
unsafe fn unit(w: bool, p: *const u8, i: usize) -> u16 { unsafe { if w { (p as *const u16).add(i).read_unaligned() } else { *p.add(i) as u16 } } }
/// Up to seven bytes as a word, the first one lowest: two reads that overlap, and none beyond the last.
#[inline(always)]
unsafe fn gather(n: usize, p: *const u8) -> u64 {
    unsafe {
        if n >= 4 { return (p as *const u32).read_unaligned() as u64 | ((p.add(n - 4) as *const u32).read_unaligned() as u64) << (8 * (n - 4)) }
        if n == 0 { 0 } else { *p as u64 | (*p.add(n / 2) as u64) << (8 * (n / 2)) | (*p.add(n - 1) as u64) << (8 * (n - 1)) }
    }
}
/// The text of the units at a place, which stay there for good if they are more than seven.
#[inline(always)]
unsafe fn seen(n: usize, p: *const u8) -> V { unsafe { if n <= 7 { short(n, gather(n, p)) } else { V(put(TextObj { ptr: p, len: n as u32, room: 0 }) as u64 + LONG) } } }
fn units(v: V) -> Vec<u16> { match v.k() { Text(w, n, p) => (0..n as usize).map(|i| unsafe { unit(w, p, i) }).collect(), _ => lost() } }
#[inline(always)]
fn bytes(s: &[u8]) -> V { if s.len() <= 7 { return unsafe { short(s.len(), gather(s.len(), s.as_ptr())) } } let p = raw(s.len()); unsafe { letters_to(s.as_ptr(), p, s.len()); seen(s.len(), p) } }
pub fn from_units(u: &[u16]) -> V {
    if u.iter().all(|&x| x < 256) { return bytes(&u.iter().map(|&x| x as u8).collect::<Vec<_>>()) }
    if u.len() <= 3 { return V(u.iter().enumerate().fold(ODD | (u.len() as u64) << 4, |b, (i, &x)| b | (x as u64) << (16 + 16 * i))) }
    let p = raw(u.len() * 2); unsafe { copy_nonoverlapping(u.as_ptr() as *const u8, p, u.len() * 2) }; V(put(TextObj { ptr: p, len: u.len() as u32, room: 0 }) as u64 + WIDE)
}
pub fn from_str(s: &str) -> V { if s.is_ascii() { bytes(s.as_bytes()) } else { from_units(&s.encode_utf16().collect::<Vec<_>>()) } }
#[inline(always)]
pub const fn one(u: u8) -> V { short(1, u as u64) }
#[inline(always)]
/// The number of the first letter. A short text has it in its word.
#[inline(always)] pub fn ord(v: V) -> V { if v.is_short() && v.short_len() > 0 { V::Num((v.0 >> 8 & 255) as i64) } else { ord_long(v) } }
#[inline(never)] fn ord_long(v: V) -> V { text(v); if let Text(w, n, p) = v.k() { if n == 0 { stop("ord of empty text") } V::Num(unsafe { unit(w, p, 0) } as i64) } else { V::Null } }
#[inline(always)] pub fn chr(v: V) -> V { chr1(number(v) as u16) }
#[inline] fn chr1(u: u16) -> V { if u < 256 { one(u as u8) } else { from_units(&[u]) } }
/// Units a to b of a text. No copy: texts never change. A part of a wide text that fits in bytes becomes one of bytes.
#[inline]
fn part(v: V, a: usize, b: usize) -> V {
    if v.is_short() { return if a == b { short(0, 0) } else { short(b - a, (v.0 >> (8 + 8 * a)) & (u64::MAX >> (64 - 8 * (b - a)))) } }
    match v.k() { Text(false, _, p) => unsafe { seen(b - a, p.add(a)) }, Text(true, _, p) => from_units(&(a..b).map(|i| unsafe { unit(true, p, i) }).collect::<Vec<_>>()), _ => lost() }
}
#[inline]
pub fn concat(a: V, b: V) -> V {
    if a.is_short() && b.is_short() { let (x, y) = (a.short_len(), b.short_len()); if x + y <= 7 { return short(x + y, a.0 >> 8 | b.0 >> 8 << (8 * x)) } }
    concat_long(a, b)
}
#[inline(never)]
fn concat_long(a: V, b: V) -> V {
    let (Text(wa, na, pa), Text(wb, nb, pb)) = (a.k(), b.k()) else { lost() };
    if na == 0 { return b } if nb == 0 { return a }
    if wa || wb { let mut u = units(a); u.extend_from_slice(&units(b)); return from_units(&u) }
    let (x, y) = (na as usize, nb as usize);
    unsafe {
        let mut room = 0;
        if a.sort() == LONG {
            // a text with room behind it grows where it is
            let o = a.long(); if (*o).room >= nb { letters_to(pb, pa.add(x) as *mut u8, y); let room = (*o).room - nb; (*o).room = 0; return V(put(TextObj { ptr: pa, len: na + nb, room }) as u64 + LONG) }
            room = (x + y).min(1 << 30);
        }
        let p = raw(x + y + room); letters_to(pa, p, x); letters_to(pb, p.add(x), y); V(put(TextObj { ptr: p, len: na + nb, room: room as u32 }) as u64 + LONG)
    }
}
fn num_text(n: i64) -> V { if (0..10).contains(&n) { return one(48 + n as u8) } let mut b = [0; 20]; bytes(written(n, &mut b)) }
/// A number in digits, at the end of a place that is long enough for any.
fn written(n: i64, b: &mut [u8; 20]) -> &[u8] {
    let (mut i, mut m) = (20, n.unsigned_abs());
    // SAFETY: a number of 64 bits has at most 19 digits and a minus, or 20 digits, so i stays above 0 until the last is written.
    unsafe { loop { i -= 1; *b.get_unchecked_mut(i) = 48 + (m % 10) as u8; m /= 10; if m == 0 { break } } if n < 0 { i -= 1; *b.get_unchecked_mut(i) = b'-' } b.get_unchecked(i..) }
}
/// Two texts of more than seven bytes: up to sixteen are held against each other in two overlapping words without a call.
#[inline(always)]
unsafe fn same_bytes(p: *const u8, q: *const u8, n: usize) -> bool {
    unsafe {
        let w8 = |i: usize| (p.add(i) as *const u64).read_unaligned() ^ (q.add(i) as *const u64).read_unaligned();
        if n < 8 { return b8(n as u32, p) == b8(n as u32, q) } if w8(0) != 0 { return false }
        if n > 16 { b8(n as u32, p) == b8(n as u32, q) } else { w8(n - 8) == 0 }
    }
}
/// Two texts that do not lie in their words, of one width.
#[inline(always)]
fn same_long(a: V, b: V) -> bool { unsafe { let (x, y) = (a.long(), b.long()); (*x).len == (*y).len && same_bytes((*x).ptr, (*y).ptr, if a.sort() == WIDE { (*x).len as usize * 2 } else { (*x).len as usize }) } }
/// The letters of a short text as a number that rises as the texts do, the length last.
#[inline(always)]
fn letters(v: V) -> u64 { (v.0 & !255).swap_bytes() << 8 | v.short_len() as u64 }
#[inline(always)]
fn tcmp(a: V, b: V) -> Ordering { if a.is_short() && b.is_short() { letters(a).cmp(&letters(b)) } else { tcmp_long(a, b) } }
#[inline(never)]
fn tcmp_long(a: V, b: V) -> Ordering { match (a.k(), b.k()) { (Text(false, n, p), Text(false, m, q)) => unsafe { b8(n, p).cmp(b8(m, q)) }, _ => units(a).cmp(&units(b)) } }
// ---- lists
#[inline(always)]
fn items_of<'a>(l: *mut ListObj) -> &'a [V] { unsafe { std::slice::from_raw_parts((*l).ptr, (*l).len as usize) } }
#[inline(always)]
pub fn list_cap(cap: usize) -> *mut ListObj { let cap = if cap == 0 { 4 } else { cap }; unsafe { let l = raw(16 + cap * 8) as *mut ListObj; l.write(ListObj { ptr: l.add(1) as *mut V, len: 0, cap: cap as u32 }); l } }
#[inline(always)]
pub fn list(xs: &[V]) -> V { let l = list_cap(xs.len()); unsafe { words(xs.as_ptr(), (*l).ptr, xs.len()); (*l).len = xs.len() as u32 } V::List(l) }
/// A new list of `n` values that follow each other in another one.
#[inline(always)]
fn copied(p: *const V, n: usize) -> V { let l = list_cap(n); unsafe { run(p, (*l).ptr, n); (*l).len = n as u32 } V::List(l) }
#[inline(always)]
fn copy_of(l: *mut ListObj) -> V { unsafe { copied((*l).ptr, (*l).len as usize) } }
#[inline(always)]
fn append(l: *mut ListObj, v: V) { unsafe { if (*l).len == (*l).cap { grow(l) } (*l).ptr.add((*l).len as usize).write(v); (*l).len += 1 } }
/// More room for a list, twice as much: right behind it if nothing was made since, so nothing has to be copied.
#[cold] #[inline(never)]
fn grow(l: *mut ListObj) { unsafe { widen(l, ((*l).cap as usize * 2).max(4)) } }
#[inline(always)]
unsafe fn widen(l: *mut ListObj, cap: usize) {
    unsafe {
        let (p, had) = ((*l).ptr as *mut u8, (*l).cap as usize); let end = p.wrapping_add((had * 8 + 15) & !15); let need = ((cap * 8 + 15) & !15) - ((had * 8 + 15) & !15);
        if end == CUR && END as usize - CUR as usize >= need { CUR = CUR.add(need) } else { let q = raw(cap * 8) as *mut V; run(p as *const V, q, (*l).len as usize); (*l).ptr = q } (*l).cap = cap as u32
    }
}
/// Only for a list: a loop is about to put up to `n` more items into it, so there is room for them from the start.
#[inline(always)] pub fn room(l: V, n: i64) { let l = l.list(); unsafe { if n > ((*l).cap - (*l).len) as i64 { room_for(l, n as usize) } } }
#[inline(never)] fn room_for(l: *mut ListObj, n: usize) { unsafe { widen(l, ((*l).cap as usize * 2).max((*l).len as usize + n)) } }
/// The item at a place that is there. Unlike `[i]` it takes no words along for when it is not.
fn nth(l: *mut ListObj, i: usize) -> V { match items_of(l).get(i) { Some(&v) => v, None => lost() } }
fn take(l: *mut ListObj, i: usize) -> V { unsafe { let v = nth(l, i); let p = (*l).ptr.add(i); copy(p.add(1), p, (*l).len as usize - i - 1); (*l).len -= 1; v } }

// ---- maps: entries in the order they came, with an index once there are more than eight
#[inline(always)]
fn hash(k: V) -> u64 { if k.is_kept() { hash_kept(k) } else { (k.0 ^ k.0 >> 32).wrapping_mul(0x517c_c1b7_2722_0a95) } }
fn hash_kept(k: V) -> u64 {
    const M: u64 = 0x517c_c1b7_2722_0a95; let mix = |h: u64, x: u64| (h.rotate_left(5) ^ x).wrapping_mul(M);
    match k.k() {
        Text(w, n, p) => unsafe { let s = b8(if w { n * 2 } else { n }, p); let mut h = mix(4, n as u64); let mut c = s.chunks_exact(8); for x in &mut c { h = mix(h, u64::from_le_bytes(x.try_into().unwrap())) } for &x in c.remainder() { h = mix(h, x as u64) } h },
        List(l) => items_of(l).iter().fold(5, |h, &x| mix(h, hash(x))), _ => lost(),
    }
}
#[inline(always)]
fn place_of(h: u64, mask: u32) -> usize { ((h >> 32) as u32 ^ h as u32) as usize & mask as usize }
#[inline]
pub fn map_new(cap: usize) -> *mut MapObj { let cap = cap.max(4); let ents = raw(cap * 16) as *mut Ent;
    let (idx, mask) = if cap > 8 { let size = (cap * 2).next_power_of_two(); let idx = raw(size * 4) as *mut u32; unsafe { std::ptr::write_bytes(idx, 0, size) } (idx, size as u32 - 1) } else { (&raw mut NONE as *mut u32, 0) };
    put(MapObj { ents, used: 0, cap: cap as u32, live: 0, idx, mask }) }
/// A map written out with at most eight keys, all texts and all different.
#[inline(always)]
pub fn map_of<const N: usize>(all: [(V, V); N]) -> V {
    let (cap, mut i) = (N.max(4), 0); let ents = raw(cap * 16) as *mut Ent; while i < N { unsafe { ents.add(i).write(Ent { k: all[i].0, v: all[i].1 }) } i += 1 }
    V::Map(put(MapObj { ents, used: N as u32, cap: cap as u32, live: N as u32, idx: &raw mut NONE as *mut u32, mask: 0 }))
}
#[inline(always)]
fn ents<'a>(m: *mut MapObj) -> &'a [Ent] { unsafe { std::slice::from_raw_parts((*m).ents, (*m).used as usize) } }
#[inline(always)]
fn seek(m: *mut MapObj, k: V) -> Option<usize> { let i = place(m, k); if i < 0 { None } else { Some(i as usize) } }
/// Where a key is among the entries, or -1. The usual search, of a word in a small map, is a function of its own that saves no registers.
#[inline(never)]
fn place(m: *mut MapObj, k: V) -> isize {
    unsafe {
        // A key that is its word is only the same as that word.
        if k.is_kept() || (*m).mask != 0 { return place_far(m, k) }
        let (e, n) = ((*m).ents, (*m).used as usize); let mut i = 0; while i < n { if (*e.add(i)).k.0 == k.0 { return i as isize } i += 1 } -1
    }
}
#[inline(never)]
fn place_far(m: *mut MapObj, k: V) -> isize {
    unsafe {
        if !k.is_kept() { let mut at = place_of(hash(k), (*m).mask); loop { let i = *(*m).idx.add(at); if i == 0 { return -1 } if (*(*m).ents.add(i as usize - 1)).k.0 == k.0 { return i as isize - 1 } at = (at + 1) & (*m).mask as usize } }
        if (*m).mask == 0 { let (e, n) = ((*m).ents, (*m).used as usize); let mut i = 0; while i < n { if key_same((*e.add(i)).k, k) { return i as isize } i += 1 } return -1 }
        let mut at = place_of(hash(k), (*m).mask);
        loop { let i = *(*m).idx.add(at); if i == 0 { return -1 } if key_same((*(*m).ents.add(i as usize - 1)).k, k) { return i as isize - 1 } at = (at + 1) & (*m).mask as usize }
    }
}
#[inline(always)]
fn key_same(a: V, b: V) -> bool { a.0 == b.0 || a.is_kept() && a.sort() == b.sort() && if a.is_list() { key_lists(a.list(), b.list()) } else { same_long(a, b) } }
#[inline]
fn key_lists(x: *mut ListObj, y: *mut ListObj) -> bool {
    let (s, t) = (items_of(x), items_of(y)); if s.len() != t.len() { return false }
    for (&p, &q) in s.iter().zip(t.iter()) { if !same(p, q) { return false } } true
}
#[inline(never)]
fn rebuild(m: *mut MapObj) {
    unsafe {
        let cap = if (*m).live * 2 > (*m).cap || (*m).cap <= 8 { (*m).cap * 2 } else { (*m).cap } as usize;
        let p = raw(cap * 16) as *mut Ent; let mut n = 0;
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
    unsafe { if (*m).used == (*m).cap { rebuild(m) } let i = (*m).used; (*m).ents.add(i as usize).write(Ent { k: if k.is_list() { clone(k, 0) } else { k }, v }); (*m).used += 1; (*m).live += 1; if (*m).mask != 0 { note(m, i as usize) } }
}
// A removed entry stays in its place without a key, and so in the index: a search goes past it.
fn map_del(m: *mut MapObj, k: V) { if let Some(i) = seek(m, k) { unsafe { (*m).ents.add(i).write(Ent { k: V::Unset, v: V::Null }); (*m).live -= 1 } } }
/// A value as a key, or None if it cannot be one.
#[inline(always)]
fn key(v: V) -> Option<V> {
    if v.is_num() || v.is_text() { return Some(v) }
    match v.k() { Bool(b) => Some(if b { tiny(b"true") } else { tiny(b"false") }), List(l) => { key_list(l, 0); Some(v) } _ => None }
}
#[inline]
fn key_list(l: *mut ListObj, d: u32) { if !items_of(l).iter().all(|x| x.is_num()) { key_list_slow(l, d) } }
fn key_list_slow(l: *mut ListObj, d: u32) { if d > 2000 { stop("too deep") } for &x in items_of(l).iter() { match x.k() { List(m) => key_list(m, d + 1), Map(_) => unsupported("a map inside a key"), Fun(_) | Desc(_) => stop("a function is not an answer"), _ => {} } } }
#[inline(always)]
pub fn real_key(v: V) -> V { match key(v) { Some(k) => k, None => stop("that cannot be a key") } }
#[inline(always)]
fn unkey(k: V) -> V { if k.is_list() { clone(k, 0) } else { k } }
fn clone(v: V, d: u32) -> V { if d > 2000 { stop("too deep") } if let List(l) = v.k() { let s = items_of(l); if !s.iter().any(|x| x.is_list()) { return list(s) } let r = list_cap(s.len()); for &x in items_of(l).iter() { append(r, clone(x, d + 1)) } V::List(r) } else { v } }

// ---- the rules
fn kind_of(v: V) -> &'static str { match v.k() { Unset => lost(), Null => "null", Bool(_) => "bool", Num(_) => "number", Text(..) => "text", List(_) => "list", Map(_) => "map", Fun(_) => "function", Desc(_) => "desc" } }
#[inline(always)]
pub fn whole(n: i64) -> V { V::Num(whole_n(n)) }
#[inline(always)]
pub fn truth(v: V) -> bool { if v.0 | 16 == 48 { v.b() } else { truth_slow(v) } }
#[inline]
/// Only for a bool or null.
#[inline(always)] pub fn is_true(v: V) -> bool { v.0 == 48 }
fn truth_slow(v: V) -> bool { match v.k() { Bool(b) => b, Null | Unset => false, Num(n) => n != 0, Text(_, n, _) => n != 0, List(l) => unsafe { (*l).len != 0 }, Map(m) => unsafe { (*m).live != 0 }, Fun(_) | Desc(_) => true } }
#[inline(always)]
pub fn same(a: V, b: V) -> bool { a.0 == b.0 || a.is_kept() && (a.0 ^ b.0) & 15 == 0 && same_slow(a, b) }
/// `same` where one of the two is surely null, a number, a bool or a short text.
#[inline(always)] pub fn is(a: V, b: V) -> bool { a.0 == b.0 }
/// Whether a value is this number.
#[inline(always)] pub fn is_num(a: V, n: i64) -> bool { a.0 == V::Num(n).0 }
/// Whether a value is this text, of more than seven letters of one byte.
#[inline(always)] pub fn is_text<const N: usize>(a: V, s: &'static [u8; N]) -> bool { a.sort() == LONG && unsafe { let o = a.long(); (*o).len as usize == N && *((*o).ptr as *const [u8; N]) == *s } }
/// Two values of one kind that are not in one place. Lists and maps are held against each other item by item.
#[inline(never)]
fn same_slow(a: V, b: V) -> bool { if a.is_text() { same_long(a, b) } else { same_deep(a, b, 0) } }
#[inline(never)]
fn same_deep(a: V, b: V, d: u32) -> bool {
    if d > 5000 { stop("too deep") }
    match (a.k(), b.k()) {
        (List(x), List(y)) => x == y || { let (s, t) = (items_of(x), items_of(y)); s.len() == t.len() && s.iter().zip(t.iter()).all(|(&p, &q)| same_deep(p, q, d + 1)) },
        (Map(x), Map(y)) => x == y || unsafe { (*x).live == (*y).live && ents(x).iter().all(|e| matches!(e.k.k(), Unset) || seek(y, e.k).is_some_and(|i| same_deep(e.v, (*(*y).ents.add(i)).v, d + 1))) },
        _ => same(a, b),
    }
}
fn rank(v: V) -> i32 { match v.k() { Null => 0, Bool(_) => 1, Num(_) => 2, Text(..) => 3, List(_) => 4, _ => stop("cannot order those") } }
#[inline]
pub fn compare(a: V, b: V) -> Ordering { if nums(a, b) { (a.0 as i64).cmp(&(b.0 as i64)) } else if a.is_list() && b.is_list() { compare_lists(a.list(), b.list(), 0) } else if a.is_text() && b.is_text() { tcmp(a, b) } else { compare_deep(a, b, 0) } }
fn compare_deep(a: V, b: V, d: u32) -> Ordering {
    if d > 5000 { stop("too deep") }
    if let (Desc(x), Desc(y)) = (a.k(), b.k()) { return unsafe { compare_deep(*y, *x, d + 1) } }
    let (x, y) = (rank(a), rank(b)); if x != y { return x.cmp(&y) }
    match (a.k(), b.k()) {
        (Num(x), Num(y)) => x.cmp(&y), (Bool(x), Bool(y)) => x.cmp(&y), (Text(..), Text(..)) => tcmp(a, b),
        (List(x), List(y)) => compare_lists(x, y, d),
        _ => Ordering::Equal,
    }
}
fn compare_lists(x: *mut ListObj, y: *mut ListObj, d: u32) -> Ordering {
    let (s, t) = (items_of(x), items_of(y));
    for (&p, &q) in s.iter().zip(t.iter()) { let c = if nums(p, q) { (p.0 as i64).cmp(&(q.0 as i64)) } else if p.is_text() && q.is_text() { tcmp(p, q) } else { compare_deep(p, q, d + 1) }; if c != Ordering::Equal { return c } } s.len().cmp(&t.len())
}
#[inline(always)]
fn order(a: V, b: V) -> Option<Ordering> {
    match (a.k(), b.k()) { (Num(x), Num(y)) => Some(x.cmp(&y)), (Null, _) | (_, Null) => None, _ => Some(order_slow(a, b)) }
}
#[inline(never)]
fn order_slow(a: V, b: V) -> Ordering { if rank(a) != rank(b) { stop("those are of different kinds") } compare_deep(a, b, 0) }
#[inline(always)] pub fn lt(a: V, b: V) -> bool { if nums(a, b) { return (a.0 as i64) < b.0 as i64 } order(a, b) == Some(Ordering::Less) }
#[inline(always)] pub fn le(a: V, b: V) -> bool { if nums(a, b) { return (a.0 as i64) <= b.0 as i64 } matches!(order(a, b), Some(Ordering::Less | Ordering::Equal)) }
#[inline(always)] pub fn gt(a: V, b: V) -> bool { lt(b, a) }
#[inline(always)] pub fn ge(a: V, b: V) -> bool { le(b, a) }
#[inline(always)]
pub fn at(a: V, i: V) -> V {
    if i.is_num() {
        if a.is_list() { return list_at(a, i.n()) }
        if a.is_short() { return letter(a, i.n()) }
    }
    at_map(a, i)
}
/// Only for a text of at most seven letters.
#[inline(always)]
pub fn letter(a: V, i: i64) -> V { if (i as u64) < a.short_len() as u64 { one((a.0 >> (8 + 8 * i)) as u8) } else { V::Null } }
// ---- places in lists and maps whose kind is known
/// What a loop finds out once about a value it does not change and looks into: where its letters are, and how many, if it is a text of one byte a letter. Those of a short one are in the value itself, which has to stay where it is. 0 for anything else.
#[derive(Clone, Copy)]
pub struct Letters { p: *const u8, n: u64 }
#[inline(always)] pub fn letters_of(a: &V) -> Letters { if a.sort() == LONG { unsafe { let o = a.long(); Letters { n: (*o).len as u64, p: (*o).ptr } } } else if a.is_short() { Letters { n: a.short_len() as u64, p: unsafe { (a as *const V as *const u8).add(1) } } } else { Letters { n: 0, p: std::ptr::null() } } }
#[inline(always)] pub fn at_known(a: V, t: Letters, i: V) -> V { if i.is_num() && (i.n() as u64) < t.n { unsafe { one(*t.p.add(i.n() as usize)) } } else { at(a, i) } }
#[inline(always)] pub fn len_known(a: V, t: Letters) -> i64 { if t.n > 0 { t.n as i64 } else { len(a).n() } }
/// What is at a few places in a row.
#[inline(always)]
pub fn places<const N: usize>(a: V, from: usize) -> [V; N] {
    if a.is_short() && from + N <= a.short_len() { return std::array::from_fn(|j| one((a.0 >> (8 + 8 * (from + j))) as u8)) }
    if a.is_list() { unsafe { let l = a.list(); if (*l).len as usize >= from + N { return *((*l).ptr.add(from) as *const [V; N]) } } }
    std::array::from_fn(|j| at_far(a, from + j)) // one at a time, so that they lie in no more memory than the others do
}
/// Only for a list with that many.
#[inline(always)] pub fn sure_places<const N: usize>(a: impl Row, from: usize) -> [V; N] { unsafe { *(a.row().0.add(from) as *const [V; N]) } }
/// `places` of a list that keeps its length.
#[inline(always)] pub fn row_places<const N: usize>(a: L, from: usize) -> [V; N] { if a.n >= from + N { sure_places(a, from) } else { std::array::from_fn(|j| list_at(a, (from + j) as i64)) } }
#[cold] #[inline(never)] fn at_far(a: V, i: usize) -> V { at(a, V::Num(i as i64)) }
/// A list no part of the program makes longer or shorter, with where its items are and how many: looked up once for each name.
#[derive(Clone, Copy)]
pub struct L { pub v: V, ptr: *mut V, n: usize }
impl L { pub const NONE: L = L { v: V::Unset, ptr: std::ptr::null_mut(), n: 0 }; }
#[inline(always)] pub fn view(v: V) -> L { let l = v.list(); unsafe { L { v, ptr: (*l).ptr, n: (*l).len as usize } } }
/// A list that is only looked into while the name that holds it does, its items among the names of the function: it has no value of its own.
#[inline(always)] pub fn flat<const N: usize>(xs: [V; N], at: *mut [V; N]) -> L { unsafe { *at = xs } L { v: V::Unset, ptr: at as *mut V, n: N } }
/// A list in either form: where its items are, and how many.
pub trait Row: Copy { fn row(self) -> (*mut V, usize); }
impl Row for V { #[inline(always)] fn row(self) -> (*mut V, usize) { let l = self.list(); unsafe { ((*l).ptr, (*l).len as usize) } } }
impl Row for L { #[inline(always)] fn row(self) -> (*mut V, usize) { (self.ptr, self.n) } }
/// A list made with all its room at once that keeps its length: its items are right after it, and it need not be asked where.
#[derive(Clone, Copy)]
pub struct H { pub v: V }
#[inline(always)] pub fn close(v: V) -> H { H { v } }
impl Row for H { #[inline(always)] fn row(self) -> (*mut V, usize) { let l = self.v.list(); unsafe { debug_assert!((*l).ptr == l.add(1) as *mut V); (l.add(1) as *mut V, (*l).len as usize) } } }
#[inline(always)] pub fn view_close(v: V) -> L { let (ptr, n) = close(v).row(); L { v, ptr, n } }
/// Only for such a list, or null.
#[inline(always)] pub fn row_close(l: V, i: i64) -> V { if l.is_null() { V::Null } else { list_at(close(l), i) } }
/// Only for a list that keeps its length: a write that would make it longer is a wrong guess.
#[inline(always)] pub fn place_put(l: impl Row, i: i64, v: V) { let (p, n) = l.row(); if (i as u64) < n as u64 { unsafe { *p.add(i as usize) = v } } else if i == n as i64 { wrong() } else { stop("no such place in the list") } }
/// A list of true and false alone, a byte for each. Only `list_len` and the three after this may see it: the compiler gives it to nothing else.
pub fn flags(b: bool, n: i64) -> V { let n = n.max(0); spend((n as f64 / 8.0).min(1e18) as i64); flags_of(b, n) }
/// `map_one` for the same.
#[inline] pub fn flags_for(xs: V, b: bool, deep: bool) -> V { let n = items_of(items(xs)).len(); if deep && n > 0 { enter(); leave() } spend(2 * n as i64); flags_of(b, n as i64) }
fn flags_of(b: bool, n: i64) -> V { let l = raw(16 + n as usize) as *mut ListObj; unsafe { let p = l.add(1) as *mut u8; l.write(ListObj { ptr: p as *mut V, len: n as u32, cap: n as u32 }); std::ptr::write_bytes(p, b as u8, n as usize) } V::List(l) }
#[inline(always)] pub fn flag(l: impl Row, i: i64) -> bool { let (p, n) = l.row(); debug_assert!((i as u64) < n as u64); unsafe { *(p as *const u8).add(i as usize) != 0 } }
#[inline(always)] pub fn flag_at(l: impl Row, i: i64) -> V { if (i as u64) < l.row().1 as u64 { V::Bool(flag(l, i)) } else { V::Null } }
#[inline(always)] pub fn flag_put(l: impl Row, i: i64, v: V) { let (p, n) = l.row(); if (i as u64) < n as u64 { unsafe { *(p as *mut u8).add(i as usize) = v.b() as u8 } } else if i == n as i64 { wrong() } else { stop("no such place in the list") } }
/// `set_at` where no list may get longer.
#[inline(always)] pub fn set_there(a: V, i: V, v: V) { if a.is_list() && i.is_num() { place_put(a, i.n(), v) } else { set_at(a, i, v) } }
/// Only for a list, or null.
#[inline(always)] pub fn row_at(l: V, i: i64) -> V { if l.is_null() { V::Null } else { list_at(l, i) } }
/// Only for a list.
#[inline(always)] pub fn list_len(l: impl Row) -> i64 { l.row().1 as i64 }
/// Only for a list.
#[inline(always)] pub fn list_at(l: impl Row, i: i64) -> V { let (p, n) = l.row(); if (i as u64) < n as u64 { unsafe { *p.add(i as usize) } } else { V::Null } }
/// Only for a list: its first items, null where there are fewer. The arena is zeros at first and has a little to spare at its end, so all may be read before it is asked how many there are: how long the lists of an input are is often hard to foresee.
#[inline(always)] pub fn first<const N: usize>(l: V) -> [V; N] {
    let l = l.list(); unsafe { let n = (*l).len as usize; if n >= N { return *((*l).ptr as *const [V; N]) } let (mut out, mut i) = ([V::Null; N], 0); if N <= 4 { let all = *((*l).ptr as *const [V; N]); while i < N { out[i] = std::hint::select_unpredictable(n > i, all[i], V::Null); i += 1 } } else { while i < N.min(n) { out[i] = *(*l).ptr.add(i); i += 1 } } out }
}
/// `list_at` for a place that is not below 0: held against the length as the program does it, so that one question is asked and not two.
#[inline(always)] pub fn list_up(l: impl Row, i: i64) -> V { let (p, n) = l.row(); if i < n as i64 { unsafe { *p.add(i as usize) } } else { V::Null } }
#[inline(always)] pub fn number_up(l: impl Row, i: i64) -> i64 { let (p, n) = l.row(); if i < n as i64 { unsafe { (*p.add(i as usize)).n() } } else { wrong() } }
/// Only for a list of numbers.
#[inline(always)] pub fn number_at(l: impl Row, i: i64) -> i64 { let (p, n) = l.row(); if (i as u64) < n as u64 { unsafe { (*p.add(i as usize)).n() } } else { wrong() } }
/// Only for a list longer than `i`.
#[inline(always)] pub fn item(l: impl Row, i: i64) -> V { unsafe { *l.row().0.add(i as usize) } }
#[inline(always)] pub fn item_put(l: impl Row, i: i64, v: V) { unsafe { *l.row().0.add(i as usize) = v } }
/// Only for a list.
#[inline(always)] pub fn list_put(l: V, i: i64, v: V) { let l = l.list(); unsafe { if (i as u64) < (*l).len as u64 { *(*l).ptr.add(i as usize) = v } else if i == (*l).len as i64 { append(l, v) } else { stop("no such place in the list") } } }
#[inline(always)] pub fn list_push(l: V, x: V) -> V { append(l.list(), x); l }
#[inline(always)] pub fn list_pop(l: V) -> V { let l = l.list(); unsafe { if (*l).len == 0 { V::Null } else { (*l).len -= 1; *(*l).ptr.add((*l).len as usize) } } }
/// Only for a map that was written out with more than `i` keys and never lost one.
#[inline(always)] pub fn slot(m: V, i: usize) -> V { unsafe { (*(*(m.map())).ents.add(i)).v } }
#[inline(always)] pub fn slot_put(m: V, i: usize, v: V) { unsafe { (*(*(m.map())).ents.add(i)).v = v } }
/// `at` for a text written in the program. `hint` is where that key was the last time this place looked, and is tried before searching.
#[inline(always)]
pub fn at_key(a: V, k: V, hint: *mut u32) -> V {
    if !a.is_map() { return at(a, k) } let m = a.map();
    unsafe { let h = *hint as usize; if h < (*m).used as usize { let e = *(*m).ents.add(h); if key_same(e.k, k) { return e.v } } }
    let i = place(m, k); if i < 0 { V::Null } else { unsafe { *hint = i as u32; (*(*m).ents.add(i as usize)).v } }
}
/// Only for a map: `at`.
#[inline(always)] pub fn map_at(m: V, k: V) -> V { if k.is_num() || k.is_short() { let m = m.map(); let i = place(m, k); if i < 0 { V::Null } else { unsafe { (*(*m).ents.add(i as usize)).v } } } else { at_slow(m, k) } }
/// Only for a map: what a key holds, and where, to write there after.
#[inline(always)]
pub fn map_spot(m: V, k: V) -> (V, usize, V) { let m = m.map(); match (if k.is_num() || k.is_short() { seek(m, k) } else { key(k).and_then(|k| seek(m, k)) }) { Some(i) => unsafe { let e = *(*m).ents.add(i); (e.v, i, e.k) } None => (V::Null, usize::MAX, V::Unset) } }
/// Writes where `map_spot` looked, if that key is still there.
#[inline(always)]
pub fn map_put(m: V, k: V, s: (V, usize, V), v: V) { let m = m.map(); unsafe { if s.1 < (*m).used as usize && (*(*m).ents.add(s.1)).k == s.2 { (*(*m).ents.add(s.1)).v = v } else { map_set(m, real_key(k), v) } } }
#[inline]
fn at_map(a: V, i: V) -> V {
    match (a.k(), i.k()) { (Map(m), Num(_) | Text(..)) => match seek(m, i) { Some(j) => unsafe { (*(*m).ents.add(j)).v }, None => V::Null }, _ => at_slow(a, i) }
}
#[inline(never)]
fn at_slow(a: V, i: V) -> V {
    match (a.k(), i.k()) {
        (Map(m), _) => key(i).and_then(|k| seek(m, k)).map_or(V::Null, |j| unsafe { (*(*m).ents.add(j)).v }),
        (Text(w, n, p), Num(j)) => if (j as u64) < n as u64 { unsafe { chr1(unit(w, p, j as usize)) } } else { V::Null },
        (Text(_, n, _), Text(..)) => if is(i, tiny(b"length")) { V::Num(n as i64) } else { V::Null },
        (List(l), Text(..)) => if is(i, tiny(b"length")) { V::Num(items_of(l).len() as i64) } else { V::Null },
        _ => V::Null,
    }
}
#[inline(always)]
pub fn holder(a: V) -> V { if a.is_list() || a.is_map() { a } else { stop("expected list or map") } }
#[inline(always)]
pub fn set_at(a: V, i: V, v: V) {
    if a.is_list() && i.is_num() { list_put(a, i.n(), v) } else if a.is_map() { map_set(a.map(), real_key(i), v) } else { stop("expected number") }
}
/// A negative number written out counts from the end of a list or text.
#[inline(always)]
pub fn from_end(a: V, n: i64) -> V { match a.k() { Text(_, l, _) => V::Num(l as i64 - n), List(l) => unsafe { V::Num((*l).len as i64 - n) }, _ => { spend(2); V::Num(-n) } } }
/// What `let a, b = v` may take apart.
#[inline(always)]
pub fn parts(v: V) -> V { if v.is_list() || v.is_null() || v.is_text() { v } else { stop("expected list or text") } }
#[inline(always)]
fn number(v: V) -> i64 { if v.is_num() { v.n() } else { stop("expected number") } }
#[inline(always)]
fn or0(v: V) -> i64 { if v.is_num() || v.is_null() { v.n() } else { stop("expected number") } }
#[inline(always)] pub fn add(a: V, b: V) -> V { if nums(a, b) { whole(a.n() + b.n()) } else { add_slow(a, b) } }
/// A list and another after it, either of them a part of one that need not be made for this (`P`, `Q`): from where, and to where. It costs what the parts and the sum cost.
#[inline(never)]
pub fn after<const P: bool, const Q: bool>(a: (V, V, V), b: (V, V, V)) -> V {
    let ((p, s), (q, t)) = (stretch(a), stretch(b)); if P { spend(s as i64 >> 3) } if Q { spend(t as i64 >> 3) } spend((s + t) as i64 >> 3);
    let r = list_cap(s + t); unsafe { run(p, (*r).ptr, s); run(q, (*r).ptr.add(s), t); (*r).len = (s + t) as u32 } V::List(r)
}
#[inline(always)]
fn stretch((l, a, b): (V, V, V)) -> (*const V, usize) { let n = list_len(l); let (from, to) = within(n, a, b); (unsafe { (*l.list()).ptr.add(from as usize) }, (to - from) as usize) }
/// Where a part of something so long begins and ends.
#[inline(always)]
fn within(n: i64, a: V, b: V) -> (i64, i64) {
    let from = if a.is_num() { a.n().max(0).min(n) } else if a.is_null() { 0 } else { stop("expected number") }; (from, if b.is_num() { b.n().max(0).min(n).max(from) } else if b.is_null() { n } else { stop("expected number") })
}
#[inline(never)]
fn add_slow(a: V, b: V) -> V {
    if a.is_list() && b.is_list() { unsafe { let (x, y) = (a.list(), b.list()); let (s, t) = ((*x).len as usize, (*y).len as usize); spend((s + t) as i64 >> 3); let r = list_cap(s + t); run((*x).ptr, (*r).ptr, s); run((*y).ptr, (*r).ptr.add(s), t); (*r).len = (s + t) as u32; return V::List(r) } }
    match (a.k(), b.k()) {
        (Text(..), Text(..)) => concat(a, b),
        (Null, List(l)) | (List(l), Null) => copy_of(l),
        (Null, _) => b, (_, Null) => a,
        (Text(..), _) | (_, Text(..)) => concat(str(a), str(b)),
                _ => whole(number(a) + number(b)),
    }
}
#[inline(always)] pub fn whole_n(n: i64) -> i64 { const S: i64 = 9007199254740991; if n.wrapping_add(S) as u64 > 2 * S as u64 { stop("not a whole number") } n }
#[inline(always)] pub fn add_n(a: i64, b: i64) -> i64 { whole_n(a.wrapping_add(b)) }
#[inline(always)] pub fn sub_n(a: i64, b: i64) -> i64 { whole_n(a.wrapping_sub(b)) }
#[inline(always)] pub fn mul_n(a: i64, b: i64) -> i64 { match a.checked_mul(b) { Some(n) => whole_n(n), None => stop("not a whole number") } }
#[inline(always)] pub fn div_n(a: i64, b: i64) -> i64 { whole_n(floor_div(a, b)) }
#[inline(always)] pub fn rem_n(a: i64, b: i64) -> i64 { rem(V::Num(a), V::Num(b)).n() }
#[inline(always)] pub fn sub(a: V, b: V) -> V { whole(or0(a).wrapping_sub(or0(b))) }
#[inline(always)] pub fn mul(a: V, b: V) -> V { match or0(a).checked_mul(or0(b)) { Some(n) => whole(n), None => stop("not a whole number") } }
/// Only for a whole `b` above 0. What is left of a number close to -2^53 is worked out as the interpreter does, whose product may be rounded there.
#[inline(always)] pub fn rem_odd(a: i64, b: i64) -> i64 { if a > -(1 << 52) && b <= 1 << 52 { a.rem_euclid(b) } else { rem_n(a, b) } }
/// Only for whole numbers that are not below 0.
#[inline(always)] pub fn over_n(a: i64, b: i64) -> i64 { if b == 0 { stop("division by zero") } (a as u64 / b as u64) as i64 }
#[inline(always)] pub fn past_n(a: i64, b: i64) -> i64 { if b == 0 { stop("division by zero") } (a as u64 % b as u64) as i64 }
/// The interpreter divides as doubles do, which matters only for very large numbers.
#[inline(always)]
pub fn floor_div(a: i64, b: i64) -> i64 {
    if b == 0 { stop("division by zero") }
    if a.unsigned_abs() < 1 << 31 && b.unsigned_abs() < 1 << 31 { let (x, y) = (a as i32, b as i32); let q = x.wrapping_div(y); return (q - ((x % y != 0) && ((x < 0) != (y < 0))) as i32) as i64 }
    // Under 2^53 the nearest double to a quotient has the same whole number below it (lean/Ranges.lean).
    if b > 0 { return a.div_euclid(b) }
    let q = a as f64 / b as f64; let n = q as i64; n - (n as f64 > q) as i64
}
/// Only for two numbers under 2^31.
#[inline(always)]
pub fn floor_near(a: i64, b: i64) -> i64 { if b == 0 { stop("division by zero") } let (x, y) = (a as i32, b as i32); unsafe { std::hint::assert_unchecked(x > i32::MIN) } let (q, r) = (x / y, x % y); (q - (r != 0 && (r ^ y) < 0) as i32) as i64 }
#[inline(always)] pub fn div(a: V, b: V) -> V { whole(floor_div(or0(a), or0(b))) }
#[inline(always)] pub fn rem(a: V, b: V) -> V { let (x, y) = (or0(a), or0(b)); if y > 0 && x > -(1 << 52) && y <= 1 << 52 { return V::Num(x.rem_euclid(y)) } let q = floor_div(x, y); if x.unsigned_abs() < 1 << 31 && y.unsigned_abs() < 1 << 31 { V::Num(x - y * q) } else { whole((x as f64 - y as f64 * q as f64) as i64) } }
#[inline(always)] pub fn neg(a: V) -> V { match a.k() { Num(n) => whole(-n), Null => V::Num(0), Text(..) => V::Desc(put(a)), _ => stop("expected number") } }

// ---- going over things
pub enum Iter { Items(*const V, usize), Pairs(*const V, usize) }
fn chars(v: V) -> *mut ListObj {
    let Text(w, n, p) = v.k() else { lost() }; let r = list_cap(n as usize);
    if !w { unsafe { let to = (*r).ptr; for i in 0..n as usize { *to.add(i) = one(*p.add(i)) } (*r).len = n } return r }
    let u = units(v); let mut i = 0;
    while i < u.len() { let two = (0xd800..0xdc00).contains(&u[i]) && i + 1 < u.len() && (0xdc00..0xe000).contains(&u[i + 1]); append(r, from_units(u.get(i..i + 1 + two as usize).unwrap_or(&[]))); i += 1 + two as usize } r
}
fn steps(a: i64, b: i64, step: i64) -> i64 { if step == 0 { stop("range step is 0") } let d = b as i128 - a as i128; let n = if step > 0 { (d + step as i128 - 1).div_euclid(step as i128) } else { (-d - step as i128 - 1).div_euclid(-step as i128) }; let n = n.max(0) as i64; spend(n / 2); n }
/// The list a value stands for when something goes over it. A list is itself, not a copy.
#[inline(always)]
fn items(v: V) -> *mut ListObj { if v.is_list() { let l = v.list(); spend(unsafe { (*l).len } as i64 >> 3); l } else { made(v) } }
#[inline(never)]
fn made(v: V) -> *mut ListObj {
    let l = match v.k() {
        Null => list_cap(0), Text(..) => chars(v),
        Map(m) => { let r = list_cap(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { append(r, unkey(e.k)) } } r }
        Num(n) => { let n = steps(0, n, 1); let r = list_cap(n as usize); for i in 0..n { append(r, V::Num(i)) } r }
        _ => stop("expected list"),
    };
    spend(unsafe { (*l).len } as i64 >> 3); l
}
/// What a loop goes over: a list's own items, or those of the list the value stands for. `still` says that nothing in the loop can change a list in place, so no copy is needed.
#[inline(always)]
pub fn over(v: V, still: bool, w: &mut i64) -> (*const V, usize) { if still && v.is_list() { items_in(v, w) } else { let l = over_slow(v); unsafe { ((*l).ptr, (*l).len as usize) } } }
#[inline(never)]
fn over_slow(v: V) -> *mut ListObj {
    if v.is_list() { return copy_of(items(v)).list() } if !v.is_text() { return items(v) }
    // A loop inside another often goes over the same text again. Nothing but such a loop ever sees this list, so it is as it was.
    unsafe { let (was, l, cost) = LETTERS; if was == v.0 { spend(cost); return l } let had = FUEL; let l = items(v); LETTERS = (v.0, l, had - FUEL); l }
}
/// The text a loop went over last, its letters, and the steps they took.
static mut LETTERS: (u64, *mut ListObj, i64) = (0, std::ptr::null_mut(), 0);
/// How often a loop over a number runs.
pub fn times(n: i64) -> usize { let n = steps(0, n, 1); spend(n >> 3); n as usize }
/// For more names than one that are not two alone: the entries of a map, or items to take apart.
pub fn over_parts(v: V, still: bool) -> Iter {
    if let Map(m) = v.k() { let p = pairs_of(m, still); return Iter::Pairs(p.p, p.n) }
    let mut w = 0; let (p, n) = over(v, still, &mut w); spend(w); Iter::Items(p, n)
}
impl Iter {
    #[inline(always)] pub fn len(&self) -> usize { match *self { Iter::Items(_, n) | Iter::Pairs(_, n) => n } }
    #[inline(always)] pub fn get(&self, j: usize) -> V { unsafe { match *self { Iter::Items(p, _) => *p.add(j), Iter::Pairs(p, _) => list(&[*p.add(j * 2), *p.add(j * 2 + 1)]) } } }
}
/// What a loop with two names goes over: pairs that are there already, or lists that are each taken apart when their turn comes.
pub struct Pairs { p: *const V, n: usize, apart: bool }
/// The entries of a map. They are its own if nothing in the loop can change them, none was removed and no key is a list, which would have to be copied.
fn pairs_of(m: *mut MapObj, still: bool) -> Pairs {
    let e = ents(m); if still && unsafe { (*m).live == (*m).used } && !e.iter().any(|e| e.k.is_list()) { spend(e.len() as i64); return Pairs { p: e.as_ptr() as *const V, n: e.len(), apart: false } }
    let r = list_cap(e.len() * 2); for e in e.iter() { if !matches!(e.k.k(), Unset) { spend(1); append(r, unkey(e.k)); append(r, e.v) } } unsafe { Pairs { p: (*r).ptr, n: (*r).len as usize / 2, apart: false } }
}
/// The entries of a map, or items to take apart, or place and item when no item can be.
pub fn over_pairs(v: V, still: bool) -> Pairs {
    if let Map(m) = v.k() { return pairs_of(m, still) }
    let mut w = 0; let (p, n) = over(v, still, &mut w); spend(w); let s = unsafe { std::slice::from_raw_parts(p, n) }; if s.iter().any(|x| x.is_list()) { return Pairs { p, n, apart: true } }
    let r = list_cap(n * 2); for (i, &x) in s.iter().enumerate() { append(r, V::Num(i as i64)); append(r, x) } unsafe { Pairs { p: (*r).ptr, n, apart: false } }
}
impl Pairs {
    #[inline(always)] pub fn len(&self) -> usize { self.n }
    #[inline(always)] pub fn two(&self, j: usize) -> (V, V) { unsafe { if self.apart { let v = parts(*self.p.add(j)); if v.is_list() { let [a, b] = first(v); (a, b) } else { (at(v, V::Num(0)), at(v, V::Num(1))) } } else { (*self.p.add(j * 2), *self.p.add(j * 2 + 1)) } } }
}
/// Only for a list that nothing changes while the loop runs: its items, and how many.
#[inline(always)] pub fn items_in(v: impl Row, w: &mut i64) -> (*const V, usize) { let (p, n) = v.row(); let k = n as i64 >> 3; if k > 1000 { spend(k) } else { *w += k } (p, n) }
/// How many numbers from `a` to before `b`, paid for as `span` does.
#[inline(always)] pub fn ahead(a: i64, b: i64, w: &mut i64) -> i64 { let n = if b > a { b - a } else { 0 }; let c = n / 2 + (n >> 3); if n > 1000 { spend(c) } else { *w += c } n }
/// How often a loop from one place to another is gone through.
pub trait Place: Copy { fn upto(self, end: Self) -> i64; }
impl Place for i64 { #[inline(always)] fn upto(self, end: i64) -> i64 { if end > self { end - self } else { 0 } } }
impl Place for usize { #[inline(always)] fn upto(self, end: usize) -> i64 { end as i64 - self as i64 } }
#[inline(always)] pub fn passes<T: Place>(a: T, b: T) -> i64 { a.upto(b) }
#[inline(always)] pub fn span_n(a: i64, b: i64, step: i64, w: &mut i64) -> (i64, i64, i64) {
    if step == 0 { stop("range step is 0") } let (d, s) = if step > 0 { (b - a, step) } else { (a - b, -step) };
    let n = if d <= 0 { 0 } else if s == 1 { d } else if d < 1 << 31 && s < 1 << 31 { ((d as u32 + s as u32 - 1) / s as u32) as i64 } else { (d - 1) / s + 1 }; let c = n / 2 + (n >> 3); if n > 1000 { spend(c) } else { *w += c } (a, step, n)
}
/// The start, step and length of a range that a loop goes over without making it.
#[inline(always)]
pub fn span(a: &[V]) -> (i64, i64, i64) { let (s, e, t) = range_of(a); let n = steps(s, e, t); spend(n >> 3); (s, t, n) }
#[inline(always)]
fn range_of(a: &[V]) -> (i64, i64, i64) { let st = if a.len() > 2 { a[2] } else { V::Num(1) }; if a.len() < 2 || a[1].is_null() { (0, number(a[0]), 1) } else { (number(a[0]), number(a[1]), number(st)) } }

// ---- functions as values
pub fn apply(f: V, xs: &[V]) -> V {
    let Fun(p) = f.k() else { stop("expected a function") }; let f = unsafe { &*p };
    if f.nat >= 0 { if xs.len() < f.args as usize { stop("a built-in takes more values") } return (f.code)(f.env, xs) }
    enter(); let r = (f.code)(f.env, xs); leave(); r
}
/// A call through a name that holds a function. push and slice look at how their first value is written, which is gone here.
pub fn apply_named(f: V, xs: &[V], special: bool) -> V { if let Fun(p) = f.k() && special && unsafe { (*p).nat } >= 0 && SPECIAL.contains(&unsafe { (*p).nat }) { unsupported("push, slice, sort or reverse under another name") } apply(f, xs) }
fn back(f: V, xs: &[V]) -> V { if let Fun(p) = f.k() { let n = unsafe { (*p).nat }; if n >= 0 { let k = unsafe { (*p).args as usize }.max(1); return apply(f, &xs[..k.min(xs.len())]) } } apply(f, xs) }
/// A function written in the call of a built-in, called without going through a value. `deep` says whether calls are counted in this program.
#[inline(always)]
pub fn direct<F: Fn(Env, &[V]) -> V>(code: F, env: Env, deep: bool) -> impl Fn(&[V]) -> V { #[inline(always)] move |xs| { if deep { enter() } let r = code(env, xs); if deep { leave() } r } }
#[inline(always)] pub fn map_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let r = list_cap(if xs.is_list() { items_of(xs.list()).len() } else { 4 }); each(xs, |x, j| { append(r, f(&[x, V::Num(j as i64)])); true }); V::List(r) }
/// `map_by` with a function that gives one thing written out: two steps for each item.
#[inline] pub fn map_one(xs: V, v: V, deep: bool) -> V { let l = items(xs); let n = items_of(l).len(); if deep && n > 0 { enter(); leave() } spend(2 * n as i64); let r = list_cap(n); unsafe { for i in 0..n { *(*r).ptr.add(i) = v } (*r).len = n as u32 } V::List(r) }
#[inline(always)] pub fn filter_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let r = list_cap(4); each(xs, |x, j| { if truth(f(&[x, V::Num(j as i64)])) { append(r, x) } true }); V::List(r) }
#[inline(always)] pub fn count_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut n = 0; each(xs, |x, j| { n += truth(f(&[x, V::Num(j as i64)])) as i64; true }); V::Num(n) }
#[inline(always)] pub fn find_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut at = -1; each(xs, |x, j| { if truth(f(&[x, V::Num(j as i64)])) { at = j as i64; false } else { true } }); V::Num(at) }
#[inline(always)] pub fn any_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut r = false; each(xs, |x, _| { r = truth(f(&[x])); !r }); V::Bool(r) }
#[inline(always)] pub fn all_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut r = true; each(xs, |x, _| { r = truth(f(&[x])); r }); V::Bool(r) }
#[inline(always)] pub fn sum_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let mut t = 0; each(xs, |x, _| { t = whole_n(t + or0(f(&[x]))); true }); V::Num(t) }
#[inline(always)] pub fn sort_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let v = aside(xs); for x in v.iter_mut() { x.0 = f(&[x.1]) } by_key(v); firsts(v) }
#[inline(always)] pub fn order_by(xs: V, f: impl Fn(&[V]) -> V) -> V { let v = aside(xs); merge_sort(v, &mut |x, y| { let r = f(&[x, y]); match r.k() { Bool(b) => b, Null => false, _ => number(r) < 0 } }); firsts(v) }
/// The items of a list next to themselves, to be sorted: a function given may change the list.
fn aside<'a>(xs: V) -> &'a mut [(V, V)] { let xs = items_of(items(xs)); spend(xs.len() as i64); unsafe { let p = raw(xs.len() * 16) as *mut (V, V); for (i, &x) in xs.iter().enumerate() { p.add(i).write((x, x)) } std::slice::from_raw_parts_mut(p, xs.len()) } }
fn firsts(v: &[(V, V)]) -> V { let r = list_cap(v.len()); for x in v.iter() { append(r, x.1) } V::List(r) }
/// A built-in as a value: `nat` is its place in `NAT`, and `args` how many values it needs. Only those that a program names this way become part of it.
#[inline(always)]
pub fn native<const N: usize>() -> V { V::Fun(const { &FnObj { code: |_, a| (const { NAT[N].2 })(a), env: std::ptr::null(), args: NAT[N].1 as u32, nat: N as i32 } }) }
const SPECIAL: [i32; 4] = const { [nat("push"), nat("slice"), nat("sort"), nat("reverse")] };
const fn nat(name: &str) -> i32 { let mut i = 0; loop { let (a, b) = (NAT[i].0.as_bytes(), name.as_bytes()); let mut j = 0; while j < a.len() && j < b.len() && a[j] == b[j] { j += 1 } if j == a.len() && j == b.len() { return i as i32 } i += 1 } }

// ---- JSON, with JavaScript's order of keys: whole numbers first and rising
fn index_key(k: V) -> Option<u32> {
    match k.k() {
        Num(n) => if (0..4294967295).contains(&n) { Some(n as u32) } else { None },
        Text(false, n, p) => { let s = unsafe { b8(n, p) }; if s.is_empty() || s.len() > 10 || (s[0] == b'0' && s.len() > 1) || !s.iter().all(u8::is_ascii_digit) { return None } let v = s.iter().fold(0u64, |a, c| a * 10 + (c - 48) as u64); if v < 4294967295 { Some(v as u32) } else { None } }
        _ => None,
    }
}
fn quote(v: V, o: &mut Vec<u8>) {
    let Text(w, n, p) = v.k() else { lost() }; let (n, mut i) = (n as usize, 0); o.push(b'"');
    while i < n {
        let c = unsafe { unit(w, p, i) } as u32; i += 1; let next = if i < n { unsafe { unit(w, p, i) as u32 } } else { 0 }; let last = |c: u32| 128 | (c & 63) as u8;
        match c {
            34 | 92 => { o.push(b'\\'); o.push(c as u8) } 8 | 9 | 10 | 12 | 13 => { o.push(b'\\'); o.push(b"btn_fr"[c as usize - 8]) }
            32..128 => o.push(c as u8), 128..0x800 => { o.push(192 | (c >> 6) as u8); o.push(last(c)) }
            // two units that are one letter, and then half of such a pair, or a sign that is not to be seen
            0xd800..0xdc00 if (0xdc00..0xe000).contains(&next) => { i += 1; let c = 0x10000 + ((c - 0xd800) << 10 | next - 0xdc00); o.push(240 | (c >> 18) as u8); o.push(last(c >> 12)); o.push(last(c >> 6)); o.push(last(c)) }
            0..32 | 0xd800..0xe000 => { o.push(b'\\'); o.push(b'u'); for k in [12, 8, 4, 0] { let x = (c >> k & 15) as u8; o.push(if x < 10 { 48 + x } else { 87 + x }) } }
            _ => { o.push(224 | (c >> 12) as u8); o.push(last(c >> 6)); o.push(last(c)) }
        }
    }
    o.push(b'"');
}
/// Puts whole numbers first and in order, and leaves all other keys as they came.
fn order_keys(all: &mut [(V, V)]) { let at = |k| index_key(k).map_or(u64::MAX, |n| n as u64); if all.iter().any(|x| at(x.0) != u64::MAX) { merge_sort(all, &mut |a, b| at(a) < at(b)) } }
fn json(v: V, o: &mut Vec<u8>, d: u32) {
    if d > 3000 { stop("too deep") }
    match v.k() {
        Null | Unset => o.extend_from_slice(b"null"), Bool(b) => o.extend_from_slice(if b { b"true" } else { b"false" }), Num(n) => o.extend_from_slice(written(n, &mut [0; 20])), Text(..) => quote(v, o),
        List(l) => { o.push(b'['); for (i, &x) in items_of(l).iter().enumerate() { if i > 0 { o.push(b',') } json(x, o, d + 1) } o.push(b']') }
        Map(m) => {
            let mut all: Vec<(V, V)> = Vec::new();
            for e in ents(m).iter() {
                let k = match e.k.k() { Unset => continue, _ if let Some(i) = index_key(e.k) => V::Num(i as i64), Num(n) => num_text(n), List(_) => { let mut b = Vec::new(); json(e.k, &mut b, d + 1); from_utf8(&b) } _ => e.k };
                match all.iter_mut().find(|x| same(x.0, k)) { Some(x) => x.1 = e.v, None => all.push((k, e.v)) }
            }
            order_keys(&mut all); o.push(b'{');
            for (i, &(k, x)) in all.iter().enumerate() { if i > 0 { o.push(b',') } quote(if let Num(n) = k.k() { num_text(n) } else { k }, o); o.push(b':'); json(x, o, d + 1) }
            o.push(b'}')
        }
        Fun(_) | Desc(_) => stop("a function is not an answer"),
    }
}
/// The text of bytes that json wrote.
fn from_utf8(b: &[u8]) -> V { match std::str::from_utf8(b) { Ok(s) => from_str(s), _ => broken() } }
/// A value of a kind that cannot be here.
#[cold] #[inline(never)]
fn lost() -> ! { mistake("a mistake in the runtime") }
/// What is read is not JSON.
#[cold] #[inline(never)]
fn broken() -> ! { mistake("not JSON") }
pub fn to_json(v: V) -> Vec<u8> { let mut o = Vec::new(); json(v, &mut o, 0); o }
/// An answer may hold no function.
pub fn answer(v: V) -> V { fn go(v: V, d: u32) { if d > 3000 { stop("too deep") } let flat = |x: V| x.is_num() || x.is_text() || x.0 < 64; match v.k() { List(l) => for &x in items_of(l).iter() { if !flat(x) { go(x, d + 1) } }, Map(m) => for e in ents(m).iter() { if flat(e.v) || e.k.is_list() { continue } go(e.v, d + 1) }, Fun(_) | Desc(_) => stop("a function is not an answer"), _ => {} } } go(v, 0); v }
pub fn from_json(s: &[u8]) -> V {
    /// The byte at a place, 0 behind the end: no JSON holds one, so whoever finds it where something should be calls it broken.
    #[inline(always)] fn at(s: &[u8], i: usize) -> u8 { if let Some(&b) = s.get(i) { b } else { 0 } }
    #[inline(always)] fn ws(s: &[u8], i: &mut usize) { while matches!(at(s, *i), 9 | 10 | 12 | 13 | 32) { *i += 1 } }
    fn text(s: &[u8], i: &mut usize) -> V {
        *i += 1; let from = *i; while !matches!(at(s, *i), b'"' | b'\\' | 0 | 128..) { *i += 1 } let Some(plain) = s.get(from..*i) else { broken() }; if at(s, *i) == b'"' { *i += 1; return bytes(plain) }
        let mut u: Vec<u16> = plain.iter().map(|&b| b as u16).collect();
        loop { match at(s, *i) {
            b'"' => { *i += 1; return from_units(&u) }
            b'\\' => { let c = at(s, *i + 1); *i += 2; u.push(match c { b'n' => 10, b't' => 9, b'r' => 13, b'b' => 8, b'f' => 12, b'u' => { let mut n = 0; for _ in 0..4 { let c = at(s, *i); *i += 1; n = n << 4 | match c { b'0'..=b'9' => c - 48, b'a'..=b'f' => c - 87, b'A'..=b'F' => c - 55, _ => broken() } as u16 } n } 0 => broken(), c => c as u16 }) }
            0 => broken(),
            _ => { let a = *i; *i += 1; while !matches!(at(s, *i), b'"' | b'\\' | 0) { *i += 1 } match s.get(a..*i).map(std::str::from_utf8) { Some(Ok(t)) => for c in t.encode_utf16() { u.push(c) }, _ => broken() } }
        } }
    }
    // How deep the input goes is seen here once, so that an answer made of its parts need not be searched for it.
    fn go(s: &[u8], i: &mut usize, d: u32) -> V {
        if d > 1000 { unsafe { DEEP = true } } ws(s, i);
        let v = match at(s, *i) {
            b'"' => text(s, i), b'n' => { *i += 4; V::Null } b't' => { *i += 4; V::Bool(true) } b'f' => { *i += 5; V::Bool(false) }
            b'[' => { *i += 1; let l = list_cap(4); ws(s, i); while at(s, *i) != b']' { append(l, go(s, i, d + 1)); if at(s, *i) == b',' { *i += 1 } } *i += 1; V::List(l) }
            b'{' => { *i += 1; let mut all = Vec::new(); ws(s, i); while at(s, *i) != b'}' { ws(s, i); let k = text(s, i); ws(s, i); *i += 1; all.push((k, go(s, i, d + 1))); if at(s, *i) == b',' { *i += 1 } } *i += 1; order_keys(&mut all); let m = map_new(all.len()); for &(k, v) in all.iter() { map_set(m, k, v) } V::Map(m) }
            c => {
                let minus = c == b'-'; if minus { *i += 1 } let (from, mut n) = (*i, 0u64);
                while let c @ b'0'..=b'9' = at(s, *i) { if n >= 1 << 60 { unsupported("a number that is not whole") } n = n * 10 + (c - 48) as u64; *i += 1 }
                if *i == from || !matches!(at(s, *i), b',' | b']' | b'}' | 0 | 9 | 10 | 12 | 13 | 32) || n >= (1 << 62) + minus as u64 { unsupported("a number that is not whole") } if n > 1 << 26 { unsafe { FAR = true } } V::Num(if minus { -(n as i64) } else { n as i64 })
            }
        };
        ws(s, i); v
    }
    go(s, &mut 0, 0)
}

// ---- the built-ins
fn str(v: V) -> V { match v.k() { Text(..) => v, Null | Unset => short(0, 0), Num(n) => num_text(n), Bool(b) => if b { tiny(b"true") } else { tiny(b"false") }, _ => from_utf8(&to_json(v)) } }
#[inline(always)] fn text(v: V) -> V { if v.is_text() { v } else { stop("expected text") } }
#[inline(always)] fn lst(v: V) -> *mut ListObj { if v.is_list() { v.list() } else { stop("expected list") } }
#[inline(always)] fn arg(a: &[V], i: usize, or: V) -> V { if i < a.len() { a[i] } else { or } }
fn spot(l: *mut ListObj, i: V) -> usize { let n = number(i); if n < 0 || n >= items_of(l).len() as i64 { stop("no such place in the list") } n as usize }
#[inline(always)] pub fn len(v: V) -> V { if v.is_list() { return V::Num(list_len(v)) } if v.is_text() { return V::Num(v.units() as i64) } len_slow(v) }
#[inline] fn len_slow(v: V) -> V { V::Num(match v.k() { Null => 0, Map(m) => unsafe { (*m).live as i64 }, _ => stop("expected list or text or map") }) }
#[inline(always)] pub fn push(l: V, x: V) -> V { append(lst(l), x); l }
#[inline(always)] pub fn min2(a: V, b: V) -> V { if nums(a, b) { V::Num(a.n().min(b.n())) } else { extreme(&[a, b], Ordering::Less) } }
#[inline(always)] pub fn max2(a: V, b: V) -> V { if nums(a, b) { V::Num(a.n().max(b.n())) } else { extreme(&[a, b], Ordering::Greater) } }
fn extreme(a: &[V], want: Ordering) -> V {
    let (xs, f) = match (a.first().map(|x| x.k()), a.get(1)) { (Some(List(l)), None) => (l, None), (Some(List(l)), Some(f)) if f.is_fun() => (l, Some(*f)), _ => (lst(list(a)), None) };
    spend(items_of(xs).len() as i64 >> 3); let (mut best, mut top) = (V::Null, V::Null); let mut i = 0;
    while i < items_of(xs).len() { let x = items_of(xs)[i]; i += 1; let k = if let Some(f) = f { back(f, &[x]) } else { x }; if matches!(k.k(), Null) { continue } if matches!(top.k(), Null) || compare(k, top) == want { best = x; top = k } }
    best
}
/// Whether a word is among the items of a list is asked most, and saves no registers.
#[inline(never)] pub fn has(x: V, v: V) -> bool {
    if x.is_list() && !v.is_kept() { let l = x.list(); unsafe { let (p, n) = ((*l).ptr, (*l).len as usize); FUEL -= n as i64 >> 3; if FUEL >= 0 { let mut i = 0; while i < n { if (*p.add(i)).0 == v.0 { return true } i += 1 } return false } } }
    has_slow(x, v)
}
/// Only for a map.
#[inline(always)] pub fn has_key(m: V, k: V) -> bool { if k.is_num() || k.is_short() { place(m.map(), k) >= 0 } else { has_slow(m, k) } }
#[inline(never)] fn has_slow(x: V, v: V) -> bool {
    match (x.k(), v.k()) { (Null, _) => false, (Map(m), _) => key(v).is_some_and(|k| seek(m, k).is_some()), (Text(..), Text(..)) => index_of(x, v, 0).is_some(), (Text(..), _) => false, (List(l), _) => { let s = items_of(l); spend(s.len() as i64 >> 3); if v.is_kept() { s.iter().any(|&y| same(y, v)) } else { s.iter().any(|&y| y.0 == v.0) } } _ => stop("expected list or text or map") }
}
fn index_of(x: V, v: V, from: usize) -> Option<usize> {
    let (Text(wa, n, p), Text(wb, m, q)) = (x.k(), v.k()) else { lost() }; let (n, m) = (n as usize, m as usize); if m == 0 { return (from <= n).then_some(from) } if n < m { return None }
    if !wa && m == 1 { if wb { return None } let i = unsafe { byte_at(p, n, from, *q) }; return (i < n).then_some(i) }
    if !wa && !wb { let (s, t) = unsafe { (b8(n as u32, p), b8(m as u32, q)) }; return (from..=n - m).find(|&i| s.get(i) == t.first() && s.get(i..i + m) == Some(t)) }
    let (s, t) = (units(x), units(v)); (from..=n - m).find(|&i| s.get(i..i + m) == Some(&t[..]))
}
#[inline(always)] pub fn starts(a: V, b: V) -> bool { let (n, m) = (text(a).units(), text(b).units()); m <= n && holds(a, 0, b, m) }
#[inline(always)] pub fn ends(a: V, b: V) -> bool { let (n, m) = (text(a).units(), text(b).units()); m <= n && holds(a, n - m, b, m) }
/// Whether the `m` units of text `b` are those of `a` from a place on.
#[inline(always)]
fn holds(a: V, i: usize, b: V, m: usize) -> bool {
    if b.is_short() && a.is_thin() && let Text(_, _, p) = a.k() { return unsafe { gather(m, p.add(i)) } == b.0 >> 8 }
    match (a.k(), b.k()) { (Text(false, _, p), Text(false, _, q)) => unsafe { b8(m as u32, p.add(i)) == b8(m as u32, q) }, (Text(w, _, p), Text(x, _, q)) => (0..m).all(|j| unsafe { unit(w, p, i + j) == unit(x, q, j) }), _ => lost() }
}
fn cut(x: V, a: V, b: V) -> V {
    let n = if x.is_list() { list_len(x) } else if x.is_text() { x.units() as i64 } else { stop("expected list or text") };
    let (from, to) = within(n, a, b); spend((to - from) >> 3); if x.is_list() { copied(unsafe { (*x.list()).ptr.add(from as usize) }, (to - from) as usize) } else { part(x, from as usize, to as usize) }
}
#[inline(always)]
pub fn slice(a: &[V]) -> V { cut(a[0], arg(a, 1, V::Null), arg(a, 2, V::Null)) }
/// The first texts of `split`, for a list that is taken apart at once and never seen.
#[inline(always)]
pub fn split_first<const N: usize>(s: V, sep: V) -> [V; N] {
    if !(s.is_thin() && sep.is_short() && sep.short_len() == 1) { return first(if sep.is_null() { cut_words(s) } else { V::List(split_by(s, sep)) }) }
    let mut out = [V::Null; N];
    if s.is_short() { // its letters are in its word, and so are those of every part
        let (mut b, mut n) = (s.0 >> 8, s.short_len()); for x in out.iter_mut() { let h = byte_in(b, (sep.0 >> 8) as u8) & ((1 << (8 * n)) - 1); if h == 0 { *x = short(n, b); break } let m = (h.trailing_zeros() >> 3) as usize; *x = short(m, b & ((1 << (8 * m)) - 1)); b >>= 8 * (m + 1); n -= m + 1 } return out
    }
    let Text(_, n, p) = s.k() else { lost() }; let (n, c, mut from) = (n as usize, (sep.0 >> 8) as u8, 0);
    for x in out.iter_mut() { let to = unsafe { byte_at(p, n, from, c) }; *x = part(s, from, to); if to == n { break } from = to + 1 } out
}
const ONES: u64 = 0x0101_0101_0101_0101;
/// The highest bit of the first byte of eight that is `c`. Those above it may be wrong.
#[inline(always)] fn byte_in(x: u64, c: u8) -> u64 { let x = x ^ ONES * c as u64; x.wrapping_sub(ONES) & !x & ONES << 7 }
/// Where a byte is next, from a place on, or `n`: eight at a time.
#[inline(always)]
unsafe fn byte_at(p: *const u8, n: usize, mut i: usize, c: u8) -> usize {
    let hit = |x: u64| byte_in(x, c);
    unsafe {
        while n - i >= 8 { let h = hit((p.add(i) as *const u64).read_unaligned()); if h != 0 { return i + (h.trailing_zeros() >> 3) as usize } i += 8 }
        let left = n - i; if left == 0 { return n } let h = hit(gather(left, p.add(i))) & (1 << (8 * left)) - 1; if h != 0 { i + (h.trailing_zeros() >> 3) as usize } else { n }
    }
}
fn split_by(s: V, sep: V) -> *mut ListObj {
    text(s); text(sep); let (Text(w, n, p), Text(_, m, _)) = (s.k(), sep.k()) else { lost() }; let r = list_cap(4);
    if m == 0 { for i in 0..n as usize { append(r, unsafe { chr1(unit(w, p, i)) }) } return r }
    if m == 1 && sep.is_short() && !w { let (n, c, mut from) = (n as usize, (sep.0 >> 8) as u8, 0); loop { let to = unsafe { byte_at(p, n, from, c) }; append(r, part(s, from, to)); if to == n { return r } from = to + 1 } }
    let mut from = 0; while let Some(i) = index_of(s, sep, from) { append(r, part(s, from, i)); from = i + m as usize } append(r, part(s, from, n as usize)); r
}
fn space(u: u16) -> bool { matches!(u, 9..=13 | 32 | 160 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff) }
fn trim(s: V) -> V { text(s); let Text(w, n, p) = s.k() else { lost() }; let (mut a, mut b) = (0, n as usize); unsafe { while a < b && space(unit(w, p, a)) { a += 1 } while b > a && space(unit(w, p, b - 1)) { b -= 1 } } part(s, a, b) }
fn digits(s: &[u16]) -> i64 { s.iter().fold(0i64, |a, &c| { let n = a.saturating_mul(10).saturating_add(c as i64 - 48); if n > 9007199254740991 { stop("not a whole number") } n }) }
fn is_d(u: u16) -> bool { (48..58).contains(&u) }
fn is_a(u: u16) -> bool { (65..91).contains(&u) || (97..123).contains(&u) }
fn fits(v: V, f: fn(u16) -> bool) -> V { V::Bool(if let Text(w, n, p) = v.k() { n > 0 && (0..n as usize).all(|i| f(unsafe { unit(w, p, i) })) } else { false }) }
#[inline(always)] pub fn int(s: V) -> V { if s.is_num() || s.is_null() { s } else { int_of(s) } }
fn int_of(s: V) -> V {
    if s.is_short() { // the usual: a few digits, maybe after a minus
        let (mut b, mut k) = (s.0 >> 8, s.short_len()); if k == 1 && b.wrapping_sub(48) < 10 { return V::Num(b as i64 - 48) } let minus = b as u8 == b'-'; if minus { b >>= 8; k -= 1 }
        let mut n = 0i64; let mut ok = k > 0; for _ in 0..k { let c = (b as u8).wrapping_sub(48); ok &= c < 10; n = n * 10 + c as i64; b >>= 8 } if ok { return V::Num(if minus { -n } else { n }) }
    }
    let s = text(s); if s.is_thin() && s.units() <= 15 && let Text(_, n, p) = s.k() { // the usual: a few digits, maybe after a minus
        let b = unsafe { b8(n, p) }; let (minus, d) = if let [b'-', d @ ..] = b { (true, d) } else { (false, b) };
        let mut n = 0i64; let mut ok = !d.is_empty(); for &c in d { ok &= c.is_ascii_digit(); n = n * 10 + (c as i64 - 48) } if ok { return V::Num(if minus { -n } else { n }) }
    }
    let s = trim(s); let Text(w, n, p) = s.k() else { lost() }; let n = n as usize; let u = |i| unsafe { unit(w, p, i) };
    let minus = n > 0 && u(0) == 45; let from = (minus || (n > 0 && u(0) == 43)) as usize; if from == n || !(from..n).all(|i| is_d(u(i))) { return V::Null }
    let mut t = 0i64; for i in from..n { t = t.saturating_mul(10).saturating_add(u(i) as i64 - 48); if t > 9007199254740991 { stop("not a whole number") } } V::Num(if minus { -t } else { t })
}
fn joined(l: *mut ListObj, sep: V) -> V {
    if sep.is_thin() && items_of(l).iter().all(|x| x.is_thin()) {
        let xs = items_of(l); let gap = sep.units(); let size = xs.iter().map(|x| x.units()).sum::<usize>() + gap * xs.len().saturating_sub(1);
        if size <= 7 { let (mut bits, mut at) = (0, 0); for (i, x) in xs.iter().enumerate() { if i > 0 && gap > 0 { bits |= sep.0 >> 8 << at; at += 8 * gap } if x.units() > 0 { bits |= x.0 >> 8 << at; at += 8 * x.units() } } return short(size, bits) }
        let p = raw(size); let mut o = p; let mut w = |v: &V| if let Text(_, n, q) = v.k() { unsafe { letters_to(q, o, n as usize); o = o.add(n as usize) } };
        for (i, x) in xs.iter().enumerate() { if i > 0 { w(&sep) } w(x) } return unsafe { seen(size, p) }
    }
    let all: Vec<V> = items_of(l).iter().map(|&x| str(x)).collect(); let sep = text(sep); let wide = |v: &V| matches!(v.k(), Text(true, ..));
    if wide(&sep) || all.iter().any(wide) { let mut u = Vec::new(); for (i, &x) in all.iter().enumerate() { if i > 0 { u.extend_from_slice(&units(sep)) } u.extend_from_slice(&units(x)) } return from_units(&u) }
    let mut b = Vec::new(); let mut w = |v: &V| if let Text(_, n, q) = v.k() { b.extend_from_slice(unsafe { b8(n, q) }) };
    for (i, x) in all.iter().enumerate() { if i > 0 { w(&sep) } w(x) } bytes(&b)
}
fn cased(s: V, up: bool) -> V {
    text(s); let Text(w, n, p) = s.k() else { lost() };
    if !w && unsafe { b8(n, p) }.is_ascii() { let b = unsafe { b8(n, p) }; return bytes(&if up { b.to_ascii_uppercase() } else { b.to_ascii_lowercase() }) }
    let mut out = Vec::new(); let mut run = String::new(); let turn = |r: &mut String, out: &mut Vec<u16>| { out.extend(if up { r.to_uppercase() } else { r.to_lowercase() }.encode_utf16()); r.clear() };
    for c in char::decode_utf16(units(s).iter().copied()) { match c { Ok(c) => run.push(c), Err(e) => { turn(&mut run, &mut out); out.push(e.unpaired_surrogate()) } } } turn(&mut run, &mut out); from_units(&out)
}
fn deep(v: V, d: u32) -> V {
    spend(1); if d > 5000 { stop("too deep") }
    if v.is_list() { // copied while it is looked at: what holds a list or map is done again, item by item
        let l = v.list(); let n = items_of(l).len(); let r = list_cap(n); let mut held = false; let (p, q) = unsafe { ((*l).ptr, (*r).ptr) }; for i in 0..n { unsafe { let x = *p.add(i); held |= x.is_list() | x.is_map(); q.add(i).write(x) } }
        if !held { spend(n as i64); unsafe { (*r).len = n as u32 } return V::List(r) }
    }
    match v.k() { List(l) => { let n = items_of(l).len(); let r = list_cap(n); for i in 0..n { append(r, deep(nth(l, i), d + 1)) } V::List(r) } Map(m) => { let r = map_new(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { map_set(r, e.k, deep(e.v, d + 1)) } } V::Map(r) } _ => v }
}
fn padded(a: &[V], left: bool, c: V) -> V {
    let w = number(a[1]); spend(w.max(0)); let (s, c) = (str(a[0]), text(arg(a, 2, c))); let (Text(_, n, _), Text(_, m, _)) = (s.k(), c.k()) else { lost() }; if w <= n as i64 || m == 0 { return s }
    let u = units(c); let fill = from_units(&(0..w as usize - n as usize).map(|i| u[i % u.len()]).collect::<Vec<_>>()); if left { concat(fill, s) } else { concat(s, fill) }
}
/// A stable merge sort. What the order function costs is counted per comparison, as in the interpreter, but not in the same number of comparisons.
#[inline] fn merge_sort<F: FnMut(V, V) -> bool>(a: &mut [(V, V)], less: &mut F) {
    let n = a.len(); if n < 2 { return } let p = a.as_mut_ptr();
    // SAFETY: every place is below n. In the first part j is at most i. In the second the two halves are read below h and below n, and as many places are written as were read. A stop in `less` leaves some items twice, which are only words.
    unsafe {
        if n <= 16 { for i in 1..n { let x = *p.add(i); let mut j = i; while j > 0 && less(x.0, (*p.add(j - 1)).0) { *p.add(j) = *p.add(j - 1); j -= 1 } *p.add(j) = x } return }
        let h = n / 2; let (front, back) = a.split_at_mut(h); merge_sort(front, less); merge_sort(back, less); let mut l = Vec::with_capacity(h); l.extend_from_slice(front); let (p, l) = (a.as_mut_ptr(), l.as_slice().as_ptr()); let (mut i, mut j, mut o) = (0, h, 0);
        while i < h && j < n { if less((*p.add(j)).0, (*l.add(i)).0) { *p.add(o) = *p.add(j); j += 1 } else { *p.add(o) = *l.add(i); i += 1 } o += 1 } copy_nonoverlapping(l.add(i), p.add(o), h - i);
    }
}
/// In the order of the first of each two. Numbers alone, and short texts alone, are in the order of a word made of each.
fn by_key(v: &mut [(V, V)]) {
    if v.iter().all(|x| x.0.is_num()) { merge_sort(v, &mut |x, y| (x.0 as i64) < y.0 as i64) }
    else if v.iter().all(|x| x.0.is_short()) { for x in v.iter_mut() { x.0 = V(letters(x.0)) } merge_sort(v, &mut |x, y| x.0 < y.0) }
    else { merge_sort(v, &mut |x, y| compare(x, y) == Ordering::Less) }
}
pub fn sort(a: &[V]) -> V {
    let xs = items_of(items(arg(a, 0, V::Null))); spend(xs.len() as i64); let f = arg(a, 1, V::Null); let n = xs.len();
    let own = f.is_fun() && unsafe { let p = f.fun(); (*p).nat < 0 && (*p).args == 2 };
    if f.is_null() && xs.iter().all(|x| x.is_num()) { let r = lst(list(xs)); unsafe { std::slice::from_raw_parts_mut((*r).ptr, n) }.sort_unstable_by_key(|x| x.0 as i64); return V::List(r) }
    // The items are set aside first: a function given may change the list.
    let v = unsafe { let p = raw(n * 16) as *mut (V, V); for (i, &x) in xs.iter().enumerate() { p.add(i).write((x, x)) } std::slice::from_raw_parts_mut(p, n) };
    if own { merge_sort(v, &mut |x, y| { let r = apply(f, &[x, y]); match r.k() { Bool(b) => b, Null => false, _ => number(r) < 0 } }) }
    else { if truthy_fn(f) { for x in v.iter_mut() { x.0 = back(f, &[x.1]) } } by_key(v) }
    let r = list_cap(n); for x in v.iter() { append(r, x.1) } V::List(r)
}
// `f ? back(f, x) : x` in the interpreter: any value JavaScript holds true is taken for a function, and stops if it is none.
fn truthy_fn(f: V) -> bool { match f.k() { Null | Unset | Bool(false) | Num(0) | Text(_, 0, _) => false, _ => true } }
pub fn reverse(a: &[V]) -> V { let l = items_of(items(arg(a, 0, V::Null))); let r = list_cap(l.len()); unsafe { let to = (*r).ptr; for (i, &x) in l.iter().rev().enumerate() { to.add(i).write(x) } (*r).len = l.len() as u32 } if let Text(..) = arg(a, 0, V::Null).k() { joined(r, tiny(b"")) } else { V::List(r) } }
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
#[inline] fn each(xs: V, mut f: impl FnMut(V, usize) -> bool) { let l = items(xs); let n = items_of(l).len(); for i in 0..n { let s = items_of(l); if i >= s.len() || !f(s[i], i) { break } } }
fn first_like(xs: V, v: V) -> V { let mut at = -1; each(xs, |x, j| { if if let Fun(_) = v.k() { truth(back(v, &[x, V::Num(j as i64)])) } else { same(x, v) } { at = j as i64; false } else { true } }); V::Num(at) }
fn entries(v: V) -> V { let Map(m) = v.k() else { if let Null = v.k() { return list(&[]) } stop("expected map") }; let r = list_cap(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { spend(1); append(r, list(&[unkey(e.k), e.v])) } } V::List(r) }
fn keep(xs: V, f: V) -> *mut ListObj { let r = list_cap(4); each(xs, |x, j| { if truth(back(f, &[x, V::Num(j as i64)])) { append(r, x) } true }); r }
pub fn grid(a: &[V]) -> V { let (h, w, v) = (number(arg(a, 0, V::Null)).max(0), number(arg(a, 1, V::Null)).max(0), arg(a, 2, V::Null)); spend(h.saturating_add(h.saturating_mul(w))); let r = list_cap(h as usize); let plain = !matches!(v.k(), List(_) | Map(_)); if plain { spend(h.saturating_mul(w)) } for _ in 0..h { let row = list_cap(w as usize); if plain { unsafe { std::slice::from_raw_parts_mut((*row).ptr, w as usize).fill(v); (*row).len = w as u32 } } else { for _ in 0..w { append(row, deep(v, 0)) } } append(r, V::List(row)) } V::List(r) }
fn tokens(s: V) -> V {
    let u = units(text(s)); let r = list_cap(8); let mut i = 0;
    while i < u.len() { let a = i; if is_d(u[i]) { while i < u.len() && is_d(u[i]) { i += 1 } spend(1); append(r, V::Num(digits(&u[a..i]))) } else if is_a(u[i]) { while i < u.len() && is_a(u[i]) { i += 1 } spend(1); append(r, from_units(&u[a..i])) } else { i += 1; if !space(u[a]) { spend(1); append(r, chr1(u[a])) } } } V::List(r)
}
fn cut_words(s: V) -> V { let u = units(text(s)); let r = list_cap(4); let mut i = 0; while i < u.len() { if space(u[i]) { i += 1; continue } let a = i; while i < u.len() && !space(u[i]) { i += 1 } append(r, part(s, a, i)) } V::List(r) }
fn two(n: i64) -> V { padded(&[V::Num(n), V::Num(2)], true, tiny(b"0")) }
#[inline] fn free(f: impl FnOnce() -> V) -> V { unsafe { let was = FUEL; let r = f(); FUEL = was; r } }
type Nat = (&'static str, usize, fn(&[V]) -> V);
/// Name, how many values it needs, and what it does.
pub const NAT: &[Nat] = &[
    ("len", 1, |a| len(a[0])), ("push", 2, |a| push(a[0], a[1])),
    ("pop", 1, |a| { if let Map(_) = a[0].k() { return remove(&[a[0], arg(a, 1, V::Null)]) } let l = lst(a[0]); let n = items_of(l).len(); if n == 0 { V::Null } else if let Null = arg(a, 1, V::Null).k() { unsafe { (*l).len -= 1; *(*l).ptr.add(n - 1) } } else { take(l, spot(l, a[1])) } }),
    ("shift", 1, |a| { let l = lst(a[0]); if items_of(l).is_empty() { V::Null } else { take(l, 0) } }),
    ("insert", 3, |a| { let l = lst(a[0]); let n = items_of(l).len(); let i = number(a[1]).clamp(0, n as i64) as usize; append(l, V::Null); unsafe { let p = (*l).ptr.add(i); copy(p, p.add(1), n - i); p.write(a[2]) } a[0] }),
    ("remove", 2, remove), ("keys", 1, |a| if let Null = a[0].k() { list(&[]) } else if let Map(_) = a[0].k() { V::List(items(a[0])) } else { stop("expected map") }),
    ("values", 1, |a| match a[0].k() { Null => list(&[]), Map(m) => { let r = list_cap(ents(m).len()); for e in ents(m).iter() { if !matches!(e.k.k(), Unset) { append(r, e.v) } } V::List(r) } _ => stop("expected map") }),
    ("entries", 1, |a| entries(a[0])), ("has", 2, |a| V::Bool(has(a[0], a[1]))), ("get", 2, |a| match at(a[0], a[1]) { V::Null => arg(a, 2, V::Null), v => v }),
    ("str", 1, |a| str(a[0])), ("int", 1, |a| int(a[0])), ("kind", 1, |a| unsafe { let s = kind_of(a[0]); seen(s.len(), s.as_ptr()) }),
    ("isdigit", 1, |a| fits(a[0], is_d)), ("isalpha", 1, |a| fits(a[0], is_a)), ("isalnum", 1, |a| fits(a[0], |u| is_d(u) || is_a(u))), ("isupper", 1, |a| fits(a[0], |u| (65..91).contains(&u))), ("islower", 1, |a| fits(a[0], |u| (97..123).contains(&u))), ("isspace", 1, |a| fits(a[0], space)),
    ("ord", 1, |a| ord(a[0])), ("chr", 1, |a| chr(a[0])),
    ("split", 1, |a| if let Null = arg(a, 1, V::Null).k() { cut_words(a[0]) } else { V::List(split_by(a[0], a[1])) }), ("tokens", 1, |a| tokens(a[0])), ("join", 1, |a| joined(items(a[0]), arg(a, 1, tiny(b"")))), ("chars", 1, |a| list(items_of(items(a[0])))),
    ("slice", 1, slice), ("replace", 3, |a| { let l = split_by(a[0], a[1]); joined(l, str(a[2])) }), ("upper", 1, |a| cased(a[0], true)), ("lower", 1, |a| cased(a[0], false)), ("trim", 1, |a| trim(a[0])),
    ("starts", 2, |a| V::Bool(starts(a[0], a[1]))),
    ("ends", 2, |a| V::Bool(ends(a[0], a[1]))),
    ("find", 2, |a| match (a[0].k(), a[1].k()) { (_, Fun(_)) => first_like(a[0], a[1]), (Text(..), Text(..)) => V::Num(index_of(a[0], a[1], 0).map_or(-1, |i| i as i64)), (Text(..), _) => V::Num(-1), _ => first_like(a[0], a[1]) }),
    ("count", 2, |a| match (a[0].k(), a[1].k()) { (_, Fun(_)) => V::Num(items_of(keep(a[0], a[1])).len() as i64), (Text(..), Text(_, n, _)) => V::Num(if n == 0 { 0 } else { items_of(split_by(a[0], a[1])).len() as i64 - 1 }), (Text(..), _) => V::Num(0), _ => { let mut n = 0; each(a[0], |x, _| { n += same(x, a[1]) as i64; true }); V::Num(n) } }),
    ("sum", 1, |a| { let f = arg(a, 1, V::Null); let g = truthy_fn(f); let mut t = V::Num(0); each(a[0], |x, _| { t = whole(or0(t) + or0(if g { back(f, &[x]) } else { x })); true }); t }),
    ("min", 0, |a| extreme(a, Ordering::Less)), ("max", 0, |a| extreme(a, Ordering::Greater)), ("abs", 1, |a| V::Num(number(a[0]).abs())),
    ("range", 1, |a| { let (s, e, t) = range_of(a); let n = steps(s, e, t); let r = list_cap(n as usize); unsafe { for i in 0..n { *(*r).ptr.add(i as usize) = V::Num(s + i * t) } (*r).len = n as u32 } V::List(r) }), ("grid", 2, grid),
    ("map", 2, |a| { let r = list_cap(if a[0].is_list() { items_of(a[0].list()).len() } else { 4 }); each(a[0], |x, j| { append(r, back(a[1], &[x, V::Num(j as i64)])); true }); V::List(r) }), ("filter", 2, |a| V::List(keep(a[0], a[1]))),
    ("reduce", 2, |a| { let (mut f, mut s) = (a[1], arg(a, 2, V::Null)); if let Fun(_) = s.k() { std::mem::swap(&mut f, &mut s) } let mut r = s; each(a[0], |x, j| { r = if j == 0 && matches!(s.k(), Null) { x } else { apply(f, &[r, x]) }; true }); r }),
    ("any", 1, |a| { let f = arg(a, 1, V::Null); let g = truthy_fn(f); let mut r = false; each(a[0], |x, _| { r = truth(if g { back(f, &[x]) } else { x }); !r }); V::Bool(r) }), ("all", 1, |a| { let f = arg(a, 1, V::Null); let g = truthy_fn(f); let mut r = true; each(a[0], |x, _| { r = truth(if g { back(f, &[x]) } else { x }); r }); V::Bool(r) }),
    ("unique", 1, |a| { let r = list_cap(4); each(a[0], |x, _| { let n = items_of(r); spend(1 + (n.len() as i64 >> 3)); if !n.iter().any(|&y| same(x, y)) { append(r, x) } true }); V::List(r) }), ("enumerate", 1, enumerate),
    ("zip", 2, |a| { let (x, y) = (items_of(items(a[0])), items_of(items(a[1]))); let r = list_cap(x.len()); for (&p, &q) in x.iter().zip(y.iter()) { append(r, list(&[p, q])) } V::List(r) }), ("reverse", 1, reverse), ("sort", 1, sort), ("desc", 1, |a| V::Desc(put(a[0]))),
    ("group", 2, |a| { let m = map_new(4); each(a[0], |x, _| { let k = real_key(back(a[1], &[x])); let l = match at(V::Map(m), k) { V::Null => { let l = list_cap(4); map_set(m, k, V::List(l)); l } v => lst(v) }; append(l, x); true }); V::Map(m) }),
    ("repeat", 2, |a| { let c = number(a[1]).max(0); let n = match a[0].k() { Text(_, n, _) => n as usize, List(l) => items_of(l).len(), _ => stop("expected text or list") }; spend((c as f64 * n as f64 / 8.0).min(1e18) as i64); let one = match a[0].k() { List(l) => items_of(l), _ => &[] }; if n == 0 { return if let List(_) = a[0].k() { list(&[]) } else { tiny(b"") } } if let List(_) = a[0].k() { let r = list_cap(n * c as usize); for _ in 0..c { for &x in one.iter() { append(r, x) } } return V::List(r) } let l = list_cap(c as usize); for _ in 0..c { append(l, a[0]) } joined(l, tiny(b"")) }),
    ("pad", 2, |a| padded(a, true, tiny(b"0"))), ("padr", 2, |a| padded(a, false, tiny(b" "))), ("copy", 1, |a| deep(a[0], 0)), ("days", 1, days),
    ("ymd", 1, |a| ymd3(a[0]).map_or(V::Null, |(y, m, d)| list(&[V::Num(y), V::Num(m), V::Num(d)]))), ("date", 1, |a| ymd3(a[0]).map_or(V::Null, |(y, m, d)| from_str(&format!("{y:04}-{m:02}-{d:02}")))),
    ("weekday", 1, |a| match a[0].k() { Num(n) => n, _ => match days(&[a[0]]).k() { Num(n) => n, _ => return V::Null } }.rem_euclid(7).pipe(|n| V::Num(if n == 0 { 7 } else { n }))), ("monthdays", 2, |a| { let (y, m) = (number(a[0]), number(a[1])); if !(1..=12).contains(&m) { stop("no such month") } V::Num(monthdays(y, m)) }), ("leap", 1, |a| V::Bool(leap(number(a[0])))),
    ("minutes", 1, |a| { let u = units(text(a[0])); let n = u.len(); if n < 4 || u[n - 3] != 58 || !u.iter().enumerate().all(|(i, &c)| i == n - 3 || is_d(c)) { return V::Null } let h = u[..n - 3].iter().fold(0i64, |a, &c| a.saturating_mul(10).saturating_add(c as i64 - 48)); whole(h.saturating_mul(60).saturating_add(digits(&u[n - 2..]))) }),
    ("clock", 1, |a| { let n = number(a[0]); let h = n.div_euclid(60); free(|| concat(concat(two(h), tiny(b":")), two(n - 60 * h))) }),
];
trait Pipe: Sized { fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R { f(self) } }
impl Pipe for i64 {}
pub fn remove(a: &[V]) -> V { match arg(a, 0, V::Null).k() { Map(m) => { let v = at(arg(a, 0, V::Null), arg(a, 1, V::Null)); if let Some(k) = key(arg(a, 1, V::Null)) { map_del(m, k) } v } List(l) => take(l, spot(l, arg(a, 1, V::Null))), _ => stop("expected list or map") } }

// ---- a whole program: its attempts, ordered once by how many of its own examples each gets right
pub type Main = &'static One;
/// One attempt, compiled up to three times: the first guesses that some of its input are numbers or lists, and that some of what it compares lies in one word (`a_word`), the next no words, the last nothing at all.
/// The first also counts on the shape of the input (types.mjs), which `fits` holds it against before the run: an input of another shape starts with the next.
/// Those that would be the same as the one before are left out. `at` is the one to run: a wrong guess goes on to the next for good. Beside each stands whether its answers surely hold no function and nothing inside itself.
pub struct One { pub ways: &'static [(fn(V) -> V, bool)], pub at: Count, pub near: bool, pub fits: fn(V) -> bool }
pub fn any_input(_: V) -> bool { true }
#[inline(always)] pub fn in_word(v: V) -> bool { !v.is_kept() }
/// A list of what lies in its word, or a text, of which every letter does.
#[inline(always)] pub fn all_in_words(v: V) -> bool { v.is_text() || every(v, in_word) }
/// Whether every item of a list is so, or every value of a map. Only for what an input holds.
#[inline(always)] pub fn every(v: V, f: impl Fn(V) -> bool) -> bool { v.is_list() && items_of(v.list()).iter().all(|&x| f(x)) }
#[inline(always)] pub fn every_value(v: V, f: impl Fn(V) -> bool) -> bool { v.is_map() && ents(v.map()).iter().all(|e| matches!(e.k.k(), Unset) || f(e.v)) }
/// An input that was read, and whether it has the shape that the first attempt counts on: what a program with types finds out while it reads its input into records.
#[derive(Clone, Copy)] pub struct Given { v: V, fits: bool }
/// An input for a run: one that was looked at as it was read, or a value, which is looked at then.
pub trait Input { fn given(self, main: Main) -> Given; }
impl Input for Given { #[inline(always)] fn given(self, _: Main) -> Given { self } }
impl Input for V { #[inline(always)] fn given(self, main: Main) -> Given { main.read(self) } }
pub struct Program { pub mains: &'static [Main], pub examples: &'static [(&'static str, &'static str)] }
#[inline(always)]
fn attempt_once((main, plain): (fn(V) -> V, bool), input: V, fuel: i64) -> Result<V, Halt> {
    unsafe { FUEL = fuel; DEPTH = 0 }
    caught(main, plain, input)
}
/// All that a run does, from its input to an answer that can be given.
#[inline(always)]
fn one_run(main: fn(V) -> V, plain: bool, input: V) -> V { let v = main(input); if plain && unsafe { !DEEP } { v } else { answer(v) } }
/// One attempt with its own fuel, or why it stopped. After a wrong guess the input is made again from `raw`, since the run may have changed it.
#[inline(always)]
pub fn attempt(main: Main, input: impl Input, raw: &[u8], fuel: i64) -> Result<V, Option<&'static str>> {
    let input = input.given(main); let mut at = main.at.load(Relaxed); if at == 0 && (!input.fits || main.near && unsafe { FAR }) { at = 1 }
    let Some(&way) = main.ways.get(at) else { return Err(None) }; match attempt_once(way, input.v, fuel) { Ok(v) => Ok(v), Err(e) => again(main, raw, fuel, at, e) }
}
#[cold] #[inline(never)]
fn again(main: Main, raw: &[u8], fuel: i64, mut at: usize, mut e: Halt) -> Result<V, Option<&'static str>> {
    while let Halt::Wrong = e { let n = at + 1; let Some(&way) = main.ways.get(n) else { return Err(None) }; at = n; main.at.store(n, Relaxed); match attempt_once(way, from_json(raw), fuel) { Ok(v) => return Ok(v), Err(x) => e = x } }
    Err(if let Halt::Unsupported(why) = e { Some(why) } else { None })
}
impl One { pub fn read(&self, v: V) -> Given { Given { v, fits: (self.fits)(v) } } }
impl Program {
    /// The attempts, the one that gets most of the program's own examples right first, and of two as good the later one.
    pub fn order(&self) -> Result<Vec<Main>, &'static str> { if self.mains.len() == 1 { Ok(self.mains.iter().copied().collect()) } else { self.ordered() } }
    #[inline(never)]
    fn ordered(&self) -> Result<Vec<Main>, &'static str> {
        let (mut all, mut right): (Vec<Main>, Vec<usize>) = (Vec::new(), Vec::new());
        for &main in self.mains {
            let mut n = 0; for (given, want) in self.examples { unsafe { reset() } match attempt(main, from_json(given.as_bytes()), given.as_bytes(), 400_000) { Ok(v) => n += same(from_json(&to_json(v)), from_json(want.as_bytes())) as usize, Err(Some(u)) => return Err(u), _ => {} } }
            let at = right.iter().take_while(|&&x| x > n).count(); right.insert(at, n); all.insert(at, main);
        }
        Ok(all)
    }
    /// An input as the first attempt wants it. Reading an input ends with this.
    pub fn read(order: &[Main], input: V) -> Given { match order { [m, ..] => m.read(input), _ => Given { v: input, fits: false } } }
    /// The answer of the first attempt that does not stop. `input` was made from `raw`, and is made again if an attempt stops half way.
    #[inline]
    pub fn run(order: &[Main], input: impl Input, raw: &[u8]) -> Result<V, Option<&'static str>> {
        let [first, others @ ..] = order else { return Err(None) }; match attempt(first, input, raw, 3_000_000) { Err(None) => { for m in others { match attempt(*m, from_json(raw), raw, 3_000_000) { Err(None) => {} r => return r } } Err(None) } r => r }
    }
}
