// main <in.json> <repeats> <untimed repeats>, writes out.json: every answer, then the nanoseconds. Making the inputs, and seeing whether they have the shape the program counts on, is not timed: the typed languages do the same as they read theirs into records. Giving back a run's memory is, as it is for the other languages.
#![allow(warnings)]
#![no_std]
#![no_main]
extern crate core as std;
extern crate rt;
#[path = "prog.rs"]
mod prog;
use core::hint::black_box;
use rt::sys::{Vec, arg, nanos, read, write};
use rt::{Program, V, from_json, list_at, list_len, reset, to_json};

fn number(i: usize) -> i64 {
    from_json(arg(i)).n()
}

#[unsafe(no_mangle)]
extern "C" fn tock_main() {
    let (file, reps, warm) = (read(arg(1)), number(2), number(3));
    let Ok(order) = prog::PROGRAM.order() else { panic!() };
    // Each input also as text: a run that guessed wrong about its input makes it again from that, inside the clock.
    let mut texts = Vec::new();
    let mut out = Vec::new();
    out.extend_from_slice(b"{\"rows\":");
    let xs = from_json(&file);
    let mut i = 0;
    while i < list_len(xs) {
        let raw = to_json(list_at(xs, i));
        let Ok(v) = Program::run(&order, Program::read(&order, list_at(xs, i)), &raw) else { panic!() };
        out.push(if i == 0 { b'[' } else { b',' });
        out.extend_from_slice(&to_json(v));
        texts.push(raw);
        i += 1;
    }
    let (mut ns, mut k) = (0, 0);
    while k < reps + warm {
        unsafe { reset() }
        let xs = from_json(&file);
        let mut given = Vec::new();
        for i in 0..list_len(xs) {
            given.push(Program::read(&order, list_at(xs, i)));
        }
        let t = nanos();
        let mut i = 0;
        while let Some(raw) = texts.get(i) {
            let _ = black_box(Program::run(&order, black_box(given[i]), raw));
            i += 1;
        }
        unsafe { reset() }
        if k >= warm {
            ns += nanos() - t;
        }
        k += 1;
    }
    out.extend_from_slice(b"],\"ns\":");
    out.extend_from_slice(&to_json(V::Num(ns as i64)));
    out.push(b'}');
    write(b"out.json", &out);
}
