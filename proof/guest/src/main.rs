//! A tock program inside the prover's machine. It reads the input, which stays with whoever makes the proof, and says two
//! things: the input's fingerprint and the program's answer. A program that stops with an error has no answer, and no proof.
#![allow(warnings)]
#![no_main]
#[path = "../../../bench/compiler/rt.rs"]
mod rt;
#[path = "prog.rs"]
mod prog;
risc0_zkvm::guest::entry!(main);
use risc0_zkvm::guest::env;
use risc0_zkvm::sha::{Impl, Sha256};

fn main() {
    // 32 random bytes go in front of the input before it is hashed. Without them a short input could be found from its
    // fingerprint by trying them all.
    let (mut salt, mut n) = ([0u8; 32], [0u32; 1]);
    env::read_slice(&mut salt);
    env::read_slice(&mut n);
    let mut raw = vec![0u8; n[0] as usize];
    env::read_slice(&mut raw);
    let Ok(order) = prog::PROGRAM.order() else { panic!("the program has no order") };
    unsafe { rt::reset() }
    let Ok(v) = rt::Program::run(&order, rt::Program::read(&order, rt::from_json(&raw)), &raw) else { panic!("the program stopped") };
    env::commit_slice(Impl::hash_bytes(&[&salt[..], &raw].concat()).as_bytes());
    env::commit_slice(&rt::to_json(v));
}
