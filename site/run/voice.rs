// A compiled tock program for a page. `room` makes space for a question, `ask` answers it and gives back where the answer is and
// how long, as one number, and `done` gives space back. An answer of 0 means the program stopped.
#![allow(warnings)]
#[path = "rt.rs"]
mod rt;
#[path = "prog.rs"]
mod prog;

#[unsafe(no_mangle)]
pub extern "C" fn room(n: usize) -> *mut u8 {
    Box::leak(vec![0u8; n].into_boxed_slice()).as_mut_ptr()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn done(at: *mut u8, n: usize) {
    unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, n))) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask(at: *const u8, n: usize) -> u64 {
    let raw = unsafe { std::slice::from_raw_parts(at, n) };
    unsafe { rt::reset() }
    let Ok(order) = prog::PROGRAM.order() else { return 0 };
    match rt::Program::run(&order, rt::from_json(raw), raw) {
        Ok(value) => {
            let out = Box::leak(rt::to_json(value).into_boxed_slice());
            ((out.as_ptr() as u64) << 32) | out.len() as u64
        }
        Err(_) => 0,
    }
}
