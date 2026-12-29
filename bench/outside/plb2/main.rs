// Runs one compiled tock program the way the suite runs its C ones: a number may follow the name, the answer goes to the screen, and that is all.
// The language stops a run at 3,000,000 steps, a number its runtime is given with each run. These programs need billions, so this front end gives more, and the compiler is told so.
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
const STEPS: i64 = 1 << 40;
fn main() { std::thread::Builder::new().stack_size(1 << 26).spawn(go).unwrap().join().unwrap() }
fn go() {
    let raw = std::env::args().nth(1).unwrap_or("null".into());
    let order = prog::PROGRAM.order().unwrap();
    match rt::attempt(order[0], rt::from_json(raw.as_bytes()), raw.as_bytes(), STEPS) {
        Ok(v) => { use std::io::Write; let mut o = std::io::stdout().lock(); if let rt::K::Text(_, n, p) = v.k() { o.write_all(unsafe { std::slice::from_raw_parts(p, n as usize) }).unwrap() } else { o.write_all(&rt::to_json(v)).unwrap(); o.write_all(b"\n").unwrap() } }
        Err(_) => { eprintln!("the program stopped"); std::process::exit(1) }
    }
}
