
// ---- added to the runtime by film/speak: lists that live outside of a run, for a host that holds more than a run may
pub unsafe fn kept(n: usize, f: impl Fn(usize) -> i64) -> V { unsafe { let p = std::alloc::alloc(std::alloc::Layout::from_size_align_unchecked(n * 8 + 16, 16)) as *mut V; for i in 0..n { p.add(i).write(V::Num(f(i))) } V::List(Box::into_raw(Box::new((0u128, ListObj { ptr: p, len: n as u32, cap: n as u32 }))).cast::<u8>().add(KEPT) as *mut ListObj) } }
const KEPT: usize = std::mem::offset_of!((u128, ListObj), 1);
pub unsafe fn free_kept(v: V, n: usize) { unsafe { let l = v.list(); std::alloc::dealloc((*l).ptr as *mut u8, std::alloc::Layout::from_size_align_unchecked(n * 8 + 16, 16)); drop(Box::from_raw((l as *mut u8).sub(KEPT) as *mut (u128, ListObj))) } }
pub unsafe fn set(v: V, i: usize, x: V) { unsafe { *(*v.list()).ptr.add(i) = x } }
