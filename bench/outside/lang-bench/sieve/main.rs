//! Sieve of Eratosthenes: reads N, times the tock program, prints its two numbers.
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
#[path = "front.rs"] mod front;
use front::*;

fn main() {
    let n = number();
    let (out, ns) = run(V::Num(n));
    let out = items(out);
    println!("{} {}", out[0].n(), out[1].n());
    eprintln!("time_ns={ns}");
}
