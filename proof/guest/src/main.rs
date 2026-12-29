//! A tock program inside the prover's machine. It reads the input, which stays with whoever makes the proof, and says two
//! things: the input's fingerprint and the program's answer. An input can come in parts, each with a fingerprint of its own,
//! and the program gets them as a list. A program that stops with an error has no answer, and no proof.
#![allow(warnings)]
#![no_main]
#[path = "../../../bench/compiler/rt.rs"]
mod rt;
#[path = "prog.rs"]
mod prog;
risc0_zkvm::guest::entry!(main);
use risc0_zkvm::guest::env;
use risc0_zkvm::sha::{Impl, Sha256};

/// More parts than this and something is wrong.
const PARTS: u32 = 16;

/// The next thing the machine is given: a length and so many bytes.
fn next() -> Vec<u8> {
    let mut n = [0u32; 1];
    env::read_slice(&mut n);
    let mut raw = vec![0u8; n[0] as usize];
    env::read_slice(&mut raw);
    raw
}

fn main() {
    let mut n = [0u32; 1];
    env::read_slice(&mut n);
    let n = n[0];
    assert!(0 < n && n <= PARTS, "one to {PARTS} parts");
    let Ok(order) = prog::PROGRAM.order() else { panic!("the program has no order") };
    unsafe { rt::reset() }
    env::commit_slice(&[n as u8]);
    // 32 random bytes go in front of each part before it is hashed. Without them a short part could be found from its
    // fingerprint by trying them all.
    let mut part = || {
        let mut salt = [0u8; 32];
        env::read_slice(&mut salt);
        let raw = next();
        env::commit_slice(Impl::hash_bytes(&[&salt[..], &raw].concat()).as_bytes());
        raw
    };
    let (input, raw) = if n == 1 {
        let raw = part();
        (rt::from_json(&raw), raw)
    } else {
        // Each part is read by itself. Joined as text, one part could be written so that it takes in the next, and its
        // fingerprint would no longer say what the program was given in its place.
        assert!(order.len() == 1, "a program with several mains takes one part");
        let all = rt::from_json(b"[]");
        for _ in 0..n {
            rt::push(all, rt::from_json(&part()));
        }
        (all, Vec::new())
    };
    let Ok(v) = rt::Program::run(&order, rt::Program::read(&order, input), &raw) else { panic!("the program stopped") };
    env::commit_slice(&rt::to_json(v));
}
