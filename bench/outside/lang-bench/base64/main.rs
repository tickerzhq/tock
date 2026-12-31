//! Base64 decoding: reads the text, times the tock program, writes the bytes it gives.
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
#[path = "front.rs"] mod front;
use front::*;
use std::io::Write;

fn main() {
    let input = text(file());
    let (out, ns) = run(input);
    std::io::stdout().lock().write_all(if out.is_null() { b"invalid input\n" } else { bytes(&out) }).unwrap();
    eprintln!("time_ns={ns}");
}
