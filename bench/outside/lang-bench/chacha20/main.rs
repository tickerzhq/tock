//! ChaCha20: splits the header from the data, times the tock program, writes the bytes it gives.
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
#[path = "front.rs"] mod front;
use front::*;
use std::io::Write;

fn main() {
    let (header, data) = file().split_at(48);
    let counter = u32::from_le_bytes(header[44..48].try_into().unwrap());
    let input = rt::list(&[text(&header[..32]), text(&header[32..44]), V::Num(counter as i64), text(data)]);
    let (out, ns) = run(input);
    std::io::stdout().lock().write_all(bytes(&out)).unwrap();
    eprintln!("time_ns={ns}");
}
