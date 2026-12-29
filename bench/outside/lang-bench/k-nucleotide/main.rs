//! k-nucleotide: reads the bases, times the tock program, prints its counts.
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
#[path = "front.rs"] mod front;
use front::*;

fn main() {
    let dna = file();
    let input = text(dna);
    let (out, ns) = run(input);
    let out = items(out);
    for (k, block) in (1..).zip(items(out[0])) {
        for entry in items(block) {
            let e = items(entry);
            let percent = 100.0 * e[1].n() as f64 / (dna.len() + 1 - k) as f64;
            println!("{} {percent:.3}", std::str::from_utf8(bytes(&e[0])).unwrap());
        }
        println!();
    }
    for found in items(out[1]) {
        let f = items(found);
        println!("{}\t{}", f[1].n(), std::str::from_utf8(bytes(&f[0])).unwrap());
    }
    eprintln!("time_ns={ns}");
}
