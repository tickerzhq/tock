//! Binary trees: reads n, times the tock program, prints its report.
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
#[path = "front.rs"] mod front;
use front::*;

fn main() {
    let max_depth = number().max(6);
    let (out, ns) = run(V::Num(max_depth));
    let out = items(out);
    println!("stretch tree of depth {}\t check: {}", max_depth + 1, out[0].n());
    for round in items(out[1]) {
        let r = items(round);
        println!("{}\t trees of depth {}\t check: {}", r[0].n(), r[1].n(), r[2].n());
    }
    println!("long lived tree of depth {max_depth}\t check: {}", out[2].n());
    eprintln!("time_ns={ns}");
}
