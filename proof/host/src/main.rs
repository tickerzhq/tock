//! Runs, proves and checks a tock program built for the prover's machine. `prove.mjs` calls it.
//!   tockproof run <elf> <parts>                 a part of an input a line on stdin, an answer a line on stdout for each so many: `<cycles> <answer>`, or `stopped`
//!   tockproof prove <elf> <out> <salt> <input>  a proof of one run, short enough to send. More parts: more salts and inputs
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

/// A part of the input, and the salt in front of it.
type Part = (Vec<u8>, Vec<u8>);

fn env<'a>(parts: &[Part]) -> Result<ExecutorEnv<'a>, Box<dyn Error>> {
    let mut e = ExecutorEnv::builder();
    e.write_slice(&[u32::try_from(parts.len())?]);
    for (salt, input) in parts {
        assert_eq!(salt.len(), 32, "a salt is 32 bytes");
        e.write_slice(salt)
            .write_slice(&[u32::try_from(input.len())?])
            .write_slice(input);
    }
    Ok(e.build()?)
}
/// What a proof says: the fingerprint of each part, and the answer.
fn said(bytes: &[u8]) -> Result<(Vec<String>, &str), Box<dyn Error>> {
    let (n, rest) = bytes.split_first().ok_or("nothing is said")?;
    let (prints, answer) = rest
        .split_at_checked(32 * usize::from(*n))
        .ok_or("a fingerprint is missing")?;
    let hex = |h: &[u8]| h.iter().map(|b| format!("{b:02x}")).collect();
    Ok((prints.chunks(32).map(hex).collect(), std::str::from_utf8(answer)?))
}
fn image(elf: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(risc0_binfmt::ProgramBinary::new(&fs::read(elf)?, risc0_zkos_v1compat::V1COMPAT_ELF).encode())
}
fn main() -> Result<(), Box<dyn Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["run", elf, parts] => {
            let image = image(elf)?;
            // Nothing is kept from a run, but the program reads a salt first, so it gets one like any other.
            let mut salt = Vec::new();
            fs::File::open("/dev/urandom")?.take(32).read_to_end(&mut salt)?;
            println!("program {}", compute_image_id(&image)?);
            let lines = std::io::stdin().lock().lines().collect::<Result<Vec<_>, _>>()?;
            for input in lines.chunks(parts.parse()?) {
                let input: Vec<Part> = input.iter().map(|l| (salt.clone(), l.clone().into_bytes())).collect();
                match ExecutorImpl::from_elf(env(&input)?, &image)?.run() {
                    Ok(s) => println!("{} {}", s.user_cycles, said(&s.journal.ok_or("no answer")?.bytes)?.1),
                    Err(_) => println!("stopped"),
                }
            }
        }
        ["prove", elf, out, ref files @ ..] if !files.is_empty() && files.len() % 2 == 0 => {
            let image = image(elf)?;
            let parts: Vec<Part> = files
                .chunks(2)
                .map(|f| Ok((fs::read(f[0])?, fs::read(f[1])?)))
                .collect::<Result<_, std::io::Error>>()?;
            let (id, t) = (compute_image_id(&image)?, Instant::now());
            // The run is proved in parts, and the parts in one more proof. That last step hides how long the run took.
            let r = get_prover_server(&ProverOpts::succinct())?
                .prove_with_ctx(env(&parts)?, &VerifierContext::default(), &image)?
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
            let (prints, answer) = said(&r.journal.bytes)?;
            println!("{} {answer}", prints.join(","));
        }
        _ => return Err("tockproof run | prove | check".into()),
    }
    Ok(())
}
