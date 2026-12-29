// Runs one program on many inputs: main <inputs.json> <repeats>, writes out.json. Making the inputs is not timed. A fifth of the repeats run first, untimed.
#![allow(unused_imports)]
mod prog {
    use serde::{Deserialize, Serialize};
    use std::collections::HashMap;
    include!("prog.rs");
}
use std::hint::black_box;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let raw: Vec<prog::In> = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let rows: Vec<_> = raw.iter().map(prog::solve).collect();
    let reps: usize = a[2].parse().unwrap();
    let (mut ns, warm) = (0, reps / 5);
    for k in 0..reps + warm {
        let xs = raw.clone();
        let t = std::time::Instant::now();
        for x in &xs {
            black_box(prog::solve(black_box(x)));
        }
        if k >= warm {
            ns += t.elapsed().as_nanos() as u64;
        }
    }
    std::fs::write("out.json", format!("{{\"ns\":{ns},\"rows\":{}}}", serde_json::to_string(&rows).unwrap())).unwrap();
}
