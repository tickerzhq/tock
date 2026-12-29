// Runs one compiled tock program on many inputs: main <inputs.json> <repeats>, writes out.json. Making the inputs, and seeing whether they have the shape the program counts on, is not timed: the typed languages do the same as they read theirs into records. A fifth of the repeats run first, untimed.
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
    // Each input also as text: a run that guessed wrong about its input makes it again from that, inside the clock.
    let texts: Vec<Vec<u8>> = items(rt::from_json(&file)).iter().map(|x| rt::to_json(*x)).collect();
    let rows: Vec<String> = items(rt::from_json(&file))
        .iter()
        .zip(&texts)
        .map(|(x, raw)| String::from_utf8(rt::to_json(Program::run(&order, Program::read(&order, *x), raw).ok().expect("the program stopped"))).unwrap())
        .collect();
    let (mut ns, warm) = (0, reps / 5);
    for k in 0..reps + warm {
        unsafe { rt::reset() }
        let xs: Vec<rt::Given> = items(rt::from_json(&file)).iter().map(|x| Program::read(&order, *x)).collect();
        let t = std::time::Instant::now();
        for (x, raw) in xs.iter().zip(&texts) {
            let _ = std::hint::black_box(Program::run(&order, std::hint::black_box(*x), raw));
        }
        unsafe { rt::reset() }
        if k >= warm {
            ns += t.elapsed().as_nanos();
        }
    }
    std::fs::write("out.json", format!("{{\"ns\":{ns},\"rows\":[{}]}}", rows.join(","))).unwrap();
}
