# An answer with a proof

A tock program runs on an input you keep. What comes out is the answer and a proof that this program gave it. Anyone can check the proof, in a browser too, without the input and without running the program.

```sh
node proof/prove.mjs prove bench/compiler/hand/programs/auction.tock bids.json out.json
node proof/prove.mjs check out.json bench/compiler/hand/programs/auction.tock
```

`check` builds the program again and compares fingerprints, so it needs only the program's text, not the fingerprint written in the file. `prove` also writes `out.secret.json`, which holds the input and 32 random bytes. Keep it: with it you can show later which input it was (`open`). The proof on [/proofs](https://tock.tickerz.com/proofs#sealed) is [`site/public/proof/auction.json`](../site/public/proof/auction.json).

You need Rust, and the nightly named in `prove.mjs`:

```sh
rustup toolchain install nightly-2026-12-28 --component rust-src
```

## An input in parts, and one that stays sealed

An input can come in up to 16 parts. Each part has a fingerprint of its own, and the program gets them as a list.

```sh
node proof/prove.mjs seal weights.json weights.secret.json
node proof/prove.mjs prove proof/day.tock weights.secret.json monday.json monday.proof.json
node proof/prove.mjs prove proof/day.tock weights.secret.json tuesday.json tuesday.proof.json
```

`seal` prints the fingerprint of a part before anything is worked out from it. Publish that first. Every later proof made with the same secret file carries the same fingerprint, so anyone can see that Tuesday's answer used Monday's weights, without seeing the weights. To show what the open part was, publish its own secret file: `open` says which part of the proof it is.

Each part is read by itself. A part written so that it takes in the next one, such as `"[1,"` and `"2]"`, only fills its own place (`node proof/prove.mjs test` tries five).

## What it costs

Measured on a machine with 4 cores and no GPU, Dec 29 2026.

| | |
|---|---|
| Making a proof of a small program | 32 to 33 s with the machine to itself, 53 to 179 s while it did other work |
| Memory | 1.5 GB |
| Making a proof of a larger one | 14 minutes and 9.6 GB of memory |
| Size | 223 KB, and 225 KB for the larger one |
| Checking | 21 ms natively, 46 to 62 ms in Chromium, which first fetches a 280 KB checker |

The programs timed were the auction and [a loan](../bench/compiler/hand/programs/loan.tock), about 11,000 steps each. The larger one is [`day.tock`](day.tock), an index of 215 made-up assets, each scored against its last 30 days with weights that stay sealed: two parts, 2.5 million steps. Its 215 answers are the same as a JavaScript version's (`node proof/prove.mjs test` runs it).

## What was tested

- The [14 benchmark programs](../bench/compiler/hand) run on the prover's machine, which counts in 32 bits: 895 inputs run, not proved, and every answer is right (`node proof/prove.mjs test`).
- The checker refuses the proof with one bit changed at 150 places spread over it, with one bit changed in each character of the answer, and with the program's fingerprint changed (`site/scripts/proof.test.mjs`).
- The program for the prover's machine was the same file, byte for byte, when we built it by hand in another folder with another Cargo home. No test repeats that yet.

## What it does and does not show

It shows that a program with this fingerprint, on some input with that fingerprint, gave this answer.

- **Not where the input came from.** A seller could make bids up. Someone has to vouch for the input, or its fingerprint has to be published before the answer matters.
- **Whoever makes the proof sees the input.** Whoever checks it is not sent the input.
- **An answer can give something away.** The auction's price is the second-highest bid. Weights that stay sealed can still be worked out from enough answers, when the rest of the input is public or easy to guess.
- **The input is hidden by design, not by a published proof.** RISC Zero [says](https://dev.risczero.com/api/security-model) its proofs aim to hide the input, that it has not written the mathematical argument that they do, and that critical uses should take care.
- **It rests on RISC Zero.** It puts the strength at 96 bits or more, against quantum computers too, under stated assumptions. On Dec 15 2026 it fixed [three bugs](https://github.com/risc0/risc0/security/advisories/GHSA-2hwm-f3w3-mqh4) that let a prover forge proofs in 3.1.0 and before. This uses 3.2.0, which has the fixes. So do not treat a proof here as a substitute for a signature.
- **It proves tock's experimental language**, the one in [`bench/compiler`](../bench/compiler), not the `.tock` programs you install tock for.

The method is not ours. RISC Zero, SP1 and Jolt prove programs written in Rust, and in January 2026 Brevis, Primus and Trendle [said they were building](https://blog.brevis.network/2026/01/22/brevis-primus-and-trendle-building-verifiable-attention-markets-on-monad/) a market index on it. What is new here is only that tock programs can do it too.

## How it works

`prove.mjs` turns the program into Rust with [tock's compiler](../bench/compiler/compile.mjs) and builds it for the prover's machine, a small RISC-V computer ([`guest`](guest)). [`host`](host) runs it there and proves every step, then proves that proof, which makes it short and hides how long the run was. [`check`](check) is RISC Zero's own checker, compiled for the browser. It takes only finished proofs, and reads the answer out of the proof after it holds.

<!-- site: group=Proofs slug=sealed order=41 -->
