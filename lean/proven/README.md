# proven

One sentence about a table goes in. A Linux program comes out, with a theorem that Lean's kernel checked: for every file under 2^61 bytes, the program reads the file from standard input, prints the answer that the sentence gives, and does nothing else. If a read fails, it prints nothing and exits with 1. The theorem assumes that writing the answer works.

This is a research demo. It stands on a model of the processor from Rattle, whose authors ask people not to use Rattle in production. The same goes for this.

## Check it

On Linux with an x86-64 processor, git, a C compiler, about 5 GB of memory, [elan](https://github.com/leanprover/elan) and Python 3 with NumPy (the witness search in `Distance/witness.py` uses it):

```sh
sh lean/proven/check.sh
```

It fetches the model at a pinned commit and compares its hash, builds the proof with the pinned Lean, makes two programs, has Lean's kernel check each certificate, compares every hash with `counts.tsv`, runs the programs on public files kept in this repository, and makes their reads fail to see that they print nothing. Name a day for one of October 2026 (`sh lean/proven/check.sh 2026-10-06`) or `all` for every line.

## Use it on your own file

```sh
sh lean/proven/build.sh
cd lean/proven
.lake/build/bin/proven build 'count rows where type begins earthquake and mag at least 5.0' count Certificate.lean
lake env lean Certificate.lean     # the kernel checks it and prints the axioms
./count < files/quakes.csv
```

Or from a rule: `typeshi prove rule.tock data.csv --day 2026-12-07`.

A sentence is `count rows` or `at least 3 rows`, then `where`, then tests joined by `and` and `or`. A test is `column begins text` or `column at least 5.0`. `and` binds tighter. `refuse 50000 rows` at the end prints minus 2 when a file has that many rows, because the source may have cut it short. Minus 1 means a column is missing.

## Read it

| File | What it holds |
| --- | --- |
| [`Proven/Rule.lean`](Proven/Rule.lean) | What a sentence means, down to `Rule.answer`. This is the part to read. Below it, the program for it |
| [`Proven/Machine.lean`](Proven/Machine.lean) | A small language with one loop over the bytes, its compiler to x86-64, and `AnswersWhenRun`, what the theorem promises. `get` and `setAt` read and write a variable at a place computed as the program runs |
| `Proven/RuleCorrect.lean` | `rule_correct`, the theorem for every rule and every file |
| `Proven/MachineCorrect.lean`, `Logic.lean`, `Read.lean`, `Streams.lean` | The steps to it |
| `Proven/Distance.lean` | Paulis, syndromes and `quiet_of_distinct`, in core Lean: distinct syndromes up to weight `t` leave no quiet Pauli up to `2t` ([docs/proven.md](../../docs/proven.md)) |
| [`Proven/Code.lean`](Proven/Code.lean) | What a distance certificate means: `lines`, `rowsOf`, `halfOf`. This is the part to read for the checker. Below it, the counting argument |
| `Proven/Checker.lean`, `CheckerCorrect.lean`, `Verdict.lean` | The distance checker as a machine, `checker_correct`, and `verdict_pass`: its 1 means `DistinctUpTo (rowsOf input) (halfOf input)` |
| `Distance/Build.lean` | `lake build distance && .lake/build/bin/distance OUT CERT.lean` writes the checker and a certificate with both theorems for its bytes |
| `Distance/certify.py`, `golay.py` | Write a certificate from check rows (not trusted), and the rows of the Golay [[23,1,7]] code |
| `Distance/recount.py`, `records.json` | Fetch three published records from Zenodo, recount every code with distance 5 or 7, and keep each verdict with its file and certificate hashes ([docs/proven.md](../../docs/proven.md), Published records) |
| `Distance/differential.json`, `refusals.json` | The checker against a brute force on random codes and broken certificates, and what Lean says to broken proofs, written by `differential.py` and `refusals.py` |
| `Proven/Logical.lean` | What the distance is, in core Lean: `InGroup`, `Logical`, `Valid`, `DistanceIs`, and `logical_of_witness`, the upper bound: a Pauli that commutes with every row, with a partner that commutes with every row and not with it, is a logical operator |
| `Proven/Witness.lean`, `WitnessCorrect.lean`, `WitnessVerdict.lean` | The witness checker as a machine, `witness_correct`, and `witness_pass`: its 1 means the rows commute and some Pauli of weight at most `2 * halfOf input + 1` is a logical operator |
| `Proven/Exact.lean` | `exact_distance`: a 1 from each checker, on a certificate and a witness with the same header and qubit lines, makes the distance exactly `2t + 1` |
| `Distance/BuildWitness.lean` | `lake build witness && .lake/build/bin/witness OUT CERT.lean` writes the witness checker and a certificate with both theorems for its bytes |
| `Distance/witness.py`, `exact.py`, `exact.json` | Find a logical operator of weight `d` (not trusted), and run the witness checker on one for every code of `records.json`: all 126 print 1 |
| `Distance/witness_differential.json`, `witness_refusals.json` | The witness checker against `witness_check.py` and a brute force, and what Lean says to broken proofs, written by `witness_differential.py` and `witness_refusals.py` |
| `Distance/IndexTest.lean` | Runs a program that uses `xor`, `get` and `setAt` and compares it with its meaning |
| `Proven/Fast.lean`, `Certificate.lean` | The same compiler laid out so that the kernel can run it in little memory, proved equal |
| `Main.lean` | The command. Its programs are not trusted: a wrong one gets a certificate that Lean refuses. Its reading of your sentence is trusted, and the certificate shows the rule it read |
| `counts.tsv` | The sentence, file, hashes and printed number of 33 programs |
| `refusals.json` | Five broken certificates and what Lean said to each, written by `refusals.py`. Lean refuses four. It only warns about the fifth, a missing proof, and `check.sh` and `typeshi prove` refuse that one by its axioms |
| `cases.json` | Made-up files and what the programs printed, written by `differential.py`. `tests/prove.rs` runs typeshi's own counter on them |

What is proven and what is still trusted: [docs/proven.md](../../docs/proven.md). The model is by Anthropic, Apache 2.0; see [NOTICE](NOTICE). This folder is Apache 2.0 too.
