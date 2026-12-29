//! What a program stands on when it is built without Rust's standard library, on Linux for x86-64: the way in, the system calls, memory, stopping, and the few
//! functions Rust expects of a C library. A program then needs no other file to run, not even the loader. rt.rs takes this in place of its own `sys` with `--cfg bare`.
use crate::{Halt, V};
pub use alloc::{format, string::String};
use core::alloc::{GlobalAlloc, Layout};
use core::arch::{asm, naked_asm};
use core::ptr::null_mut;

// ---- the system
#[inline(always)]
unsafe fn call(n: usize, a: usize, b: usize, c: usize, d: usize, e: usize) -> isize {
    let r; unsafe { asm!("syscall", inlateout("rax") n => r, in("rdi") a, in("rsi") b, in("rdx") c, in("r10") d, in("r8") e, in("r9") 0, lateout("rcx") _, lateout("r11") _, options(nostack)) } r
}
const READ: usize = 0;
const WRITE: usize = 1;
const OPEN: usize = 2;
const MMAP: usize = 9;
const MPROTECT: usize = 10;
const MUNMAP: usize = 11;
const CLOCK_GETTIME: usize = 228;
const EXIT_GROUP: usize = 231;
pub fn exit(code: usize) -> ! { unsafe { call(EXIT_GROUP, code, 0, 0, 0, 0); asm!("ud2", options(noreturn)) } }
/// Memory from the system, all zeros, or null. It takes up room only where it is touched. MAP_PRIVATE and MAP_ANONYMOUS, and what else is asked for.
unsafe fn map(n: usize, more: usize) -> *mut u8 { let p = unsafe { call(MMAP, 0, n, 3, 0x22 | more, usize::MAX) }; if p < 0 { null_mut() } else { p as *mut u8 } }
pub unsafe fn pages(n: usize) -> *mut u8 { unsafe { map(n, 0) } }
pub unsafe fn unpages(p: *mut u8, n: usize) { unsafe { call(MUNMAP, p as usize, n, 0, 0, 0); } }

// ---- the way in
/// Where the system put the number of arguments, the arguments, the environment and what it says about itself.
static mut FIRST: *const usize = core::ptr::null();
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn _start() -> ! { naked_asm!("xor ebp, ebp", "mov rdi, rsp", "and rsp, -16", "call {}", "ud2", sym begin) }
unsafe extern "C" { /// The program's own beginning.
    fn tock_main(); }
/// The stack a program runs on, as in the build with the standard library, where it is a thread's: programs may call themselves deeply. The lowest page is closed, so a program that goes below it is ended and writes over nothing.
const STACK: usize = 1 << 30;
unsafe extern "C" fn begin(first: *const usize) -> ! {
    unsafe {
        FIRST = first; const NORESERVE_AND_STACK: usize = 0x4000 | 0x20000;
        let low = map(STACK, NORESERVE_AND_STACK); if low.is_null() || call(MPROTECT, low as usize, 4096, 0, 0, 0) < 0 { die(b"no memory for the stack") }
        asm!("mov rsp, {top}", "xor ebp, ebp", "call {main}", "xor edi, edi", "mov eax, 231", "syscall", "ud2", top = in(reg) low.add(STACK), main = sym tock_main, options(noreturn))
    }
}
unsafe fn cstr<'a>(p: *const u8) -> &'a [u8] { unsafe { let mut n = 0; while *p.add(n) != 0 { n += 1 } core::slice::from_raw_parts(p, n) } }
/// What the program was called with, its own name first.
pub fn arg(i: usize) -> &'static [u8] { unsafe { if i < *FIRST { cstr(*FIRST.add(1 + i) as *const u8) } else { b"" } } }
fn die(why: &[u8]) -> ! { unsafe { call(WRITE, 2, why.as_ptr() as usize, why.len(), 0, 0); call(WRITE, 2, b"\n".as_ptr() as usize, 1, 0, 0); } exit(101) }

// ---- files and the clock
unsafe fn open(name: &[u8], how: usize) -> usize { let mut path = Vec::with_capacity(name.len() + 1); path.extend_from_slice(name); path.push(0); let f = unsafe { call(OPEN, path.as_ptr() as usize, how, 0o666, 0, 0) }; if f < 0 { die(b"cannot open a file") } f as usize }
/// A whole file.
pub fn read(name: &[u8]) -> Vec<u8> {
    unsafe {
        let f = open(name, 0); let mut all: Vec<u8> = Vec::with_capacity(1 << 16);
        loop { if all.capacity() - all.len() < 1 << 12 { all.reserve(all.len()) } let n = call(READ, f, all.as_mut_ptr().add(all.len()) as usize, all.capacity() - all.len(), 0, 0); if n < 0 { die(b"cannot read a file") } if n == 0 { return all } all.set_len(all.len() + n as usize) }
    }
}
/// Makes a file, or empties the one that is there, and fills it.
pub fn write(name: &[u8], s: &[u8]) { unsafe { fill(open(name, 0o1101), s) } }
/// Puts bytes where the program says things.
pub fn print(s: &[u8]) { unsafe { fill(1, s) } }
unsafe fn fill(f: usize, mut s: &[u8]) { while !s.is_empty() { let n = unsafe { call(WRITE, f, s.as_ptr() as usize, s.len(), 0, 0) }; if n <= 0 { die(b"cannot write a file") } s = s.get(n as usize..).unwrap_or(&[]) } }
type Clock = unsafe extern "C" fn(usize, *mut [i64; 2]) -> i32;
/// Nanoseconds on a clock that never goes back.
pub fn nanos() -> u64 {
    static mut CLOCK: Option<Option<Clock>> = None;
    unsafe { let mut t = [0i64; 2]; if CLOCK.is_none() { CLOCK = Some(fast_clock()) } match CLOCK { Some(Some(f)) => { f(1, &raw mut t); } _ => { call(CLOCK_GETTIME, 1, &raw mut t as usize, 0, 0, 0); } } t[0] as u64 * 1_000_000_000 + t[1] as u64 }
}
/// The clock that the system lends every program, which costs no system call: a small library in memory already, in which its name is looked for.
unsafe fn fast_clock() -> Option<Clock> {
    unsafe {
        let mut p = FIRST.add(*FIRST + 2); while *p != 0 { p = p.add(1) } p = p.add(1); // over the arguments and the environment
        let mut base = 0; while *p != 0 { if *p == 33 { base = *p.add(1) } p = p.add(2) } if base == 0 { return None }
        let head = |at: usize| *((base + at) as *const usize); let (parts, n) = (base + head(32), *((base + 56) as *const u16) as usize);
        let (mut slide, mut names) = (base, 0usize);
        for i in 0..n { let h = parts + 56 * i; let w = |k: usize| *((h + 8 * k) as *const usize); match *(h as *const u32) { 1 if w(1) == 0 => slide = base.wrapping_sub(w(2)), 2 => names = base + w(1), _ => {} } }
        if names == 0 { return None } let (mut text, mut table) = (0, 0); let mut d = names as *const usize; while *d != 0 { match *d { 5 => text = slide.wrapping_add(*d.add(1)), 6 => table = slide.wrapping_add(*d.add(1)), _ => {} } d = d.add(2) }
        if table == 0 || text <= table { return None } // The names come right after the table, which tells how long it is.
        for i in 0..(text - table) / 24 { let s = table + 24 * i; if *((s + 6) as *const u16) != 0 && cstr((text + *(s as *const u32) as usize) as *const u8) == b"__vdso_clock_gettime" { return Some(core::mem::transmute::<usize, Clock>(slide.wrapping_add(*((s + 8) as *const usize)))) } } None
    }
}

// ---- memory
/// What Rust's own lists and texts live in. During a run that is the arena, where nothing has to be given back: a run that is stopped half way leaves nothing behind. Outside of one, pieces are of a power of two bytes, and one that is given
/// back is kept for the next of its size. Large ones go back to the system.
struct Heap;
#[global_allocator]
static HEAP: Heap = Heap;
const LARGE: usize = 1 << 17;
static mut FREE: [*mut u8; 18] = [null_mut(); 18];
static mut NEXT: *mut u8 = null_mut();
static mut LEFT: usize = 0;
fn piece(n: usize) -> usize { n.max(16).next_power_of_two() }
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        unsafe {
            if !TOP.is_null() { return crate::raw(l.size()) }
            if l.size() > LARGE { return pages(l.size()) } let n = piece(l.size()); let k = n.trailing_zeros() as usize;
            let p = FREE[k]; if !p.is_null() { FREE[k] = *(p as *mut *mut u8); return p }
            if LEFT < n { NEXT = pages(8 * LARGE); if NEXT.is_null() { LEFT = 0; return NEXT } LEFT = 8 * LARGE }
            let p = NEXT; NEXT = p.add(n); LEFT -= n; p
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { if !TOP.is_null() { return } if l.size() > LARGE { return unpages(p, l.size()) } let k = piece(l.size()).trailing_zeros() as usize; *(p as *mut *mut u8) = FREE[k]; FREE[k] = p } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        unsafe {
            if TOP.is_null() && l.size() <= LARGE && n <= LARGE && piece(l.size()) == piece(n) { return p }
            let q = self.alloc(Layout::from_size_align_unchecked(n, l.align())); if !q.is_null() { core::ptr::copy_nonoverlapping(p, q, l.size().min(n)); self.dealloc(p, l) } q
        }
    }
}

/// A list that grows. The one in Rust's library would do, but it brings along the words for running out of memory and all it takes to print them, which is more than the rest of a small program.
pub struct Vec<T> { p: *mut T, len: usize, cap: usize }
impl<T> Vec<T> {
    pub const fn new() -> Vec<T> { Vec { p: core::ptr::dangling_mut(), len: 0, cap: 0 } }
    pub fn with_capacity(n: usize) -> Vec<T> { let mut v = Vec::new(); if n > 0 { v.more(n) } v }
    /// The room for `n` items in bytes.
    fn room(n: usize) -> Layout { match Layout::array::<T>(n) { Ok(l) => l, Err(_) => full() } }
    /// Makes room for `n` items in all.
    #[inline(never)]
    fn more(&mut self, n: usize) { unsafe { let l = Vec::<T>::room(n); let p = if self.cap == 0 { HEAP.alloc(l) } else { HEAP.realloc(self.p as *mut u8, Vec::<T>::room(self.cap), l.size()) }; if p.is_null() { full() } self.p = p as *mut T; self.cap = n } }
    pub fn reserve(&mut self, n: usize) { if self.cap - self.len < n { self.more((self.len + n).max(self.cap * 2).max(8)) } }
    #[inline]
    pub fn push(&mut self, x: T) { if self.len == self.cap { self.reserve(1) } unsafe { self.p.add(self.len).write(x) } self.len += 1 }
    pub fn extend_from_slice(&mut self, s: &[T]) where T: Copy { self.reserve(s.len()); unsafe { core::ptr::copy_nonoverlapping(s.as_ptr(), self.p.add(self.len), s.len()) } self.len += s.len() }
    pub fn extend(&mut self, xs: impl IntoIterator<Item = T>) { for x in xs { self.push(x) } }
    /// Only up to the length.
    pub fn insert(&mut self, at: usize, x: T) { if at > self.len { panic!() } self.reserve(1); unsafe { let p = self.p.add(at); core::ptr::copy(p, p.add(1), self.len - at); p.write(x) } self.len += 1 }
    pub fn capacity(&self) -> usize { self.cap }
    /// Only when so many are there.
    pub unsafe fn set_len(&mut self, n: usize) { self.len = n }
    pub fn as_slice(&self) -> &[T] { self }
}
#[cold] #[inline(never)]
fn full() -> ! { if unsafe { TOP.is_null() } { die(b"out of memory") } throw(Halt::Stop) }
impl<T> core::ops::Deref for Vec<T> { type Target = [T]; #[inline(always)] fn deref(&self) -> &[T] { unsafe { core::slice::from_raw_parts(self.p, self.len) } } }
impl<T> core::ops::DerefMut for Vec<T> { #[inline(always)] fn deref_mut(&mut self) -> &mut [T] { unsafe { core::slice::from_raw_parts_mut(self.p, self.len) } } }
impl<T> Drop for Vec<T> { fn drop(&mut self) { unsafe { core::ptr::drop_in_place(&mut **self); if self.cap > 0 { HEAP.dealloc(self.p as *mut u8, Vec::<T>::room(self.cap)) } } } }
impl<T> FromIterator<T> for Vec<T> { fn from_iter<I: IntoIterator<Item = T>>(xs: I) -> Vec<T> { let xs = xs.into_iter(); let mut v = Vec::with_capacity(xs.size_hint().0); v.extend(xs); v } }

// ---- stopping
// A run is stopped by going back to where it was started, with the stack as it was there, and not by unwinding, which takes tables and code of its own. This is sound for these reasons:
// - The whole run is one call inside one `asm!`. Seen from outside, that block runs once and ends once, and says that a call may have changed every register. rbx and rbp, which it may not name, it puts back itself.
// - `throw` never returns, and is told so, so nothing in the frames that are left counts on running on.
// - Nothing in those frames has to be let go. No code run here has a `Drop` but Rust's lists and texts, and during a run those take their memory from the arena, where giving it back does nothing. No lock, file or thread is held.
// - Nothing outside points into those frames: values live in the arena or lie in their words. `FUEL`, `DEPTH` and the arena's ends may be left at any number, and every run sets or takes over all of them.
// - Rust itself promises this only for frames in which nothing is left to let go. Where one of its lists is alive in a frame when the run stops, this rests on the third point: letting go would have done nothing.
// - Runs do not nest: `TOP` is null outside of one, and `caught` is not called from inside.
static mut TOP: *mut u8 = null_mut();
static mut HALT: Halt = Halt::Stop;
/// Ends the run with a reason. Outside of a run it ends the program.
#[cold] #[inline(never)]
pub fn throw(h: Halt) -> ! { unsafe { if TOP.is_null() { die(match h { Halt::Unsupported(why) => why.as_bytes(), _ => b"stopped outside of a run" }) } HALT = h; asm!("mov rsp, {top}", "mov eax, {stopped}", "ret", top = in(reg) TOP, stopped = const STOPPED, options(noreturn)) } }
/// A word that no value has: where the last four bits are 0 and it is not one of the four small ones, it would be an address, and nothing lies at this one.
const STOPPED: u32 = 64;
/// One run, or why it was stopped. What goes in and what comes out stays in registers.
#[inline(always)]
pub fn caught(main: fn(V) -> V, plain: bool, input: V) -> Result<V, Halt> {
    unsafe extern "C" fn go(main: fn(V) -> V, plain: bool, input: V) -> V { crate::one_run(main, plain, input) }
    let mut out: u64;
    unsafe {
        // `TOP` is where the call puts the address it comes back to, so that `throw` can come back as if `go` did, with a word of its own.
        asm!("push rbx", "push rbp", "lea rax, [rsp - 8]", "mov [rip + {top}], rax", "call {go}", "pop rbp", "pop rbx",
            top = sym TOP, go = sym go, in("rdi") main, in("esi") plain as u32, in("rdx") input.0, lateout("rax") out, out("r12") _, out("r13") _, out("r14") _, out("r15") _, clobber_abi("C"));
        TOP = null_mut(); if out != STOPPED as u64 { Ok(V(out)) } else { Err(HALT) }
    }
}
/// A mistake inside the runtime, or an input that is not JSON. During a run it counts as a stop, as with the standard library.
#[cold] #[inline(never)]
pub fn mistake(why: &'static str) -> ! { if unsafe { TOP.is_null() } { die(why.as_bytes()) } throw(Halt::Stop) }
/// The same for a panic in Rust's own library or in the program around a run. The line is named, and no other words, as they would take along all it takes to print any value.
#[panic_handler]
fn panicked(p: &core::panic::PanicInfo) -> ! {
    unsafe { if !TOP.is_null() { throw(Halt::Stop) } let Some(l) = p.location() else { die(b"panicked") }; let mut b = [b' '; 20]; let line = crate::written(l.line() as i64, &mut b); call(WRITE, 2, l.file().as_ptr() as usize, l.file().len(), 0, 0); call(WRITE, 2, b":".as_ptr() as usize, 1, 0, 0); die(line) }
}

// ---- what Rust expects of a C library
/// Any two places, that may overlap: everything is read before what it could be written over. Up to 64 bytes without a loop.
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn memmove(to: *mut u8, from: *const u8, n: usize) -> *mut u8 {
    naked_asm!(
        "mov rax, rdi", "cmp rdx, 16", "jb 5f", "cmp rdx, 32", "ja 2f", "movups xmm0, [rsi]", "movups xmm1, [rsi + rdx - 16]", "movups [rdi], xmm0", "movups [rdi + rdx - 16], xmm1", "ret",
        // 33 or more: the last 32 are read first and written last
        "2:", "movups xmm4, [rsi + rdx - 32]", "movups xmm5, [rsi + rdx - 16]", "movups xmm6, [rsi]", "movups xmm7, [rsi + 16]", "cmp rdx, 64", "jbe 4f",
        "mov rcx, rdi", "sub rcx, rsi", "cmp rcx, rdx", "jb 7f",
        "lea r8, [rdi + rdx - 32]", "mov r9, rdi", // forwards
        "3:", "movups xmm0, [rsi]", "movups xmm1, [rsi + 16]", "add rsi, 32", "movups [r9], xmm0", "movups [r9 + 16], xmm1", "add r9, 32", "cmp r9, r8", "jb 3b", "movups [r8], xmm4", "movups [r8 + 16], xmm5", "ret",
        "4:", "movups [rdi], xmm6", "movups [rdi + 16], xmm7", "movups [rdi + rdx - 32], xmm4", "movups [rdi + rdx - 16], xmm5", "ret",
        "7:", // backwards, when the end of what is read would be written over
        "8:", "movups xmm0, [rsi + rdx - 16]", "movups xmm1, [rsi + rdx - 32]", "movups [rdi + rdx - 16], xmm0", "movups [rdi + rdx - 32], xmm1", "sub rdx, 32", "cmp rdx, 32", "ja 8b", "movups [rdi], xmm6", "movups [rdi + 16], xmm7", "ret",
        "5:", "cmp edx, 8", "jb 6f", "mov rcx, [rsi]", "mov r8, [rsi + rdx - 8]", "mov [rdi], rcx", "mov [rdi + rdx - 8], r8", "ret",
        "6:", "cmp edx, 4", "jb 9f", "mov ecx, [rsi]", "mov r8d, [rsi + rdx - 4]", "mov [rdi], ecx", "mov [rdi + rdx - 4], r8d", "ret",
        "9:", "test edx, edx", "jz 22f", "movzx ecx, byte ptr [rsi]", "movzx r8d, byte ptr [rsi + rdx - 1]", "mov r9, rdx", "shr r9, 1", "movzx r10d, byte ptr [rsi + r9]", "mov [rdi], cl", "mov [rdi + r9], r10b", "mov [rdi + rdx - 1], r8b", "22:", "ret"
    )
}
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn memcpy(to: *mut u8, from: *const u8, n: usize) -> *mut u8 { naked_asm!("jmp {}", sym memmove) }
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn memset(to: *mut u8, with: i32, n: usize) -> *mut u8 {
    naked_asm!(
        "mov rax, rdi", "movzx esi, sil", "mov rcx, 0x0101010101010101", "imul rcx, rsi", "cmp rdx, 16", "jb 4f", "movq xmm0, rcx", "punpcklqdq xmm0, xmm0", "lea r8, [rdi + rdx - 16]",
        "2:", "movups [rdi], xmm0", "add rdi, 16", "cmp rdi, r8", "jb 2b", "movups [r8], xmm0", "ret",
        "4:", "cmp edx, 8", "jb 5f", "mov [rdi], rcx", "mov [rdi + rdx - 8], rcx", "ret", "5:", "cmp edx, 4", "jb 6f", "mov [rdi], ecx", "mov [rdi + rdx - 4], ecx", "ret",
        "6:", "test edx, edx", "jz 7f", "mov [rdi], cl", "mov [rdi + rdx - 1], cl", "shr edx, 1", "mov [rdi + rdx], cl", "7:", "ret"
    )
}
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    naked_asm!(
        "xor r8d, r8d", "2:", "lea r9, [r8 + 16]", "cmp r9, rdx", "ja 4f", "movups xmm0, [rdi + r8]", "movups xmm1, [rsi + r8]", "pcmpeqb xmm0, xmm1", "pmovmskb eax, xmm0", "xor eax, 0xffff", "jnz 3f", "mov r8, r9", "jmp 2b",
        "3:", "bsf eax, eax", "add r8, rax", "jmp 5f", "4:", "cmp r8, rdx", "jae 6f", "movzx eax, byte ptr [rdi + r8]", "cmp al, [rsi + r8]", "jne 5f", "inc r8", "jmp 4b",
        "5:", "movzx eax, byte ptr [rdi + r8]", "movzx ecx, byte ptr [rsi + r8]", "sub eax, ecx", "ret", "6:", "xor eax, eax", "ret"
    )
}
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn bcmp(a: *const u8, b: *const u8, n: usize) -> i32 { naked_asm!("jmp {}", sym memcmp) }
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn strlen(a: *const u8) -> usize { naked_asm!("xor eax, eax", "2:", "cmp byte ptr [rdi + rax], 0", "je 3f", "inc rax", "jmp 2b", "3:", "ret") }
/// Named by Rust's own libraries, which are made for both kinds of panic. No panic unwinds here, so neither is ever reached.
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn rust_eh_personality() { naked_asm!("ud2") }
#[unsafe(no_mangle)] #[unsafe(naked)]
unsafe extern "C" fn _Unwind_Resume() { naked_asm!("ud2") }
