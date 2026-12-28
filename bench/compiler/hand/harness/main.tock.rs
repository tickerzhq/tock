// Runs one compiled tock program on many inputs: main <inputs.json> <repeats>, writes out.json. Making the inputs is not timed. A fifth of the repeats run first, untimed.
// Giving back a run's memory is inside the clock, as it is for the other languages.
#![allow(warnings)]
#[path = "rt.rs"]
mod rt;
#[path = "prog.rs"]
mod prog;
use rt::{Program, V};

fn main() {
    std::thread::Builder::new().stack_size(1 << 30).spawn(go).unwrap().join().unwrap()
}

/// The items of a decoded list.
fn items(v: V) -> Vec<V> {
    let n: i64 = String::from_utf8(rt::to_json(rt::len(v))).unwrap().parse().unwrap();
    (0..n).map(|i| rt::at(v, V::Num(i))).collect()
}

fn go() {
    let a: Vec<String> = std::env::args().collect();
    let file = std::fs::read(&a[1]).unwrap();
    let reps: usize = a[2].parse().unwrap();
    let order = prog::PROGRAM.order().unwrap();
    // No program here has a second attempt, so the text an input is made again from is never read.
    let rows: Vec<String> = items(rt::from_json(&file))
        .iter()
        .map(|x| String::from_utf8(rt::to_json(Program::run(&order, *x, b"").ok().expect("the program stopped"))).unwrap())
        .collect();
    let (mut ns, warm) = (0, reps / 5);
    for k in 0..reps + warm {
        unsafe { rt::reset() }
        let xs = items(rt::from_json(&file));
        let t = std::time::Instant::now();
        for x in &xs {
            let _ = std::hint::black_box(Program::run(&order, std::hint::black_box(*x), b""));
        }
        unsafe { rt::reset() }
        if k >= warm {
            ns += t.elapsed().as_nanos();
        }
    }
    std::fs::write("out.json", format!("{{\"ns\":{ns},\"rows\":[{}]}}", rows.join(","))).unwrap();
}
