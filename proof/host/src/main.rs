//! Runs, proves and checks a tock program built for the prover's machine. `prove.mjs` calls it.
//!   tockproof run <elf>                         an input a line on stdin, an answer a line on stdout: `<cycles> <answer>`, or `stopped`
//!   tockproof prove <elf> <input> <salt> <out>  a proof of one run, short enough to send
//!   tockproof check <proof> <program>           what the proof says, when it holds for that program
use risc0_zkvm::{
    ExecutorEnv, ExecutorImpl, InnerReceipt, ProverOpts, Receipt, VerifierContext, compute_image_id, get_prover_server,
    sha::Digest,
};
use std::{
    error::Error,
    fs,
    io::{BufRead, Read},
    time::Instant,
};

fn env<'a>(salt: &[u8], input: &[u8]) -> Result<ExecutorEnv<'a>, Box<dyn Error>> {
    Ok(ExecutorEnv::builder()
        .write_slice(salt)
        .write_slice(&[u32::try_from(input.len())?])
        .write_slice(input)
        .build()?)
}
fn image(elf: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(risc0_binfmt::ProgramBinary::new(&fs::read(elf)?, risc0_zkos_v1compat::V1COMPAT_ELF).encode())
}
fn main() -> Result<(), Box<dyn Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["run", elf] => {
            let image = image(elf)?;
            // Nothing is kept from a run, but the program reads a salt first, so it gets one like any other.
            let mut salt = Vec::new();
            fs::File::open("/dev/urandom")?.take(32).read_to_end(&mut salt)?;
            println!("program {}", compute_image_id(&image)?);
            for line in std::io::stdin().lock().lines() {
                match ExecutorImpl::from_elf(env(&salt, line?.as_bytes())?, &image)?.run() {
                    Ok(s) => println!(
                        "{} {}",
                        s.user_cycles,
                        std::str::from_utf8(&s.journal.ok_or("no answer")?.bytes[32..])?
                    ),
                    Err(_) => println!("stopped"),
                }
            }
        }
        ["prove", elf, input, salt, out] => {
            let (image, salt) = (image(elf)?, fs::read(salt)?);
            assert_eq!(salt.len(), 32, "the salt is 32 bytes");
            let (id, t) = (compute_image_id(&image)?, Instant::now());
            // The run is proved in parts, and the parts in one more proof. That last step hides how long the run took.
            let r = get_prover_server(&ProverOpts::succinct())?
                .prove_with_ctx(env(&salt, &fs::read(input)?)?, &VerifierContext::default(), &image)?
                .receipt;
            r.verify(id)?;
            fs::write(out, bincode::serialize(&r)?)?;
            println!("{id} {}", t.elapsed().as_millis());
        }
        ["check", proof, id] => {
            let r: Receipt = bincode::deserialize(&fs::read(proof)?)?;
            let bytes = (0..id.len() / 2)
                .map(|i| u8::from_str_radix(id.get(2 * i..2 * i + 2).ok_or("not hex")?, 16).map_err(|_| "not hex"))
                .collect::<Result<Vec<_>, _>>()?;
            let id = Digest::try_from(bytes).map_err(|_| "a program's fingerprint is 32 bytes")?;
            if !matches!(r.inner, InnerReceipt::Succinct(_)) {
                return Err("not a finished proof".into());
            }
            r.verify(id)?;
            let said = r.journal.bytes;
            println!(
                "{} {}",
                said[..32].iter().map(|b| format!("{b:02x}")).collect::<String>(),
                std::str::from_utf8(&said[32..])?
            );
        }
        _ => return Err("tockproof run | prove | check".into()),
    }
    Ok(())
}
