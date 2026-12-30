# A count that carries its own proof

`tock prove` turns one day of a counting rule into a small Linux program and a theorem about it. Lean's kernel checks the theorem. This page says what the theorem covers and what you still have to trust. It is a research demo and no Tickerz number depends on it.

```sh
sh lean/proven/build.sh      # once: fetches the model, builds the compiler and its proof
cargo run -- prove site/fixtures/lean/perm.shi site/fixtures/lean/perm.csv --day 2026-12-07
```

`--at-least 20` asks whether the count reaches 20, which is how a yes or no question about a day settles. To check the recorded counts without tock, run `sh lean/proven/check.sh`.

## What is proven

For each program, the theorem reads:

```lean
theorem program_answers (input : List Byte) (small : input.length < 2 ^ 61) :
    AnswersWhenRun program input s!"{rule.answer input}\n"
```

`program` is every byte of the executable. `AnswersWhenRun` is about every fair run of it, started as Linux starts a program with that input on its standard input. The kernel may hand over the bytes at any pace, and any read may fail with any error.

- If no read fails, the program reads all of the input, writes exactly that text, does nothing else and exits with zero.
- If a read fails, it writes nothing and exits with one. Half a file never becomes a count.

The theorem rests on Lean's three usual axioms and on nothing added.

It comes from one theorem for every rule, `rule_correct` in `lean/proven/Proven/RuleCorrect.lean`. A certificate adds only one fact: that the compiler, run by Lean's kernel, gives these bytes for this rule.

The rules covered count the rows of a CSV file where tests hold. A test is that a cell begins with some text, or that it is a plain decimal number of at least some value. Tests join with `and` and `or`. A rule may refuse a file with too many rows. `tock prove` reaches the part that `.shi` files can say today: the rows of a day. The rest is in the sentences of `lean/proven`.

## What you still trust

- **The rows.** The theorem says the count follows from the file. It says nothing about whether the file is true or complete.
- **The meaning.** `Rule.answer` in `lean/proven/Proven/Rule.lean`, about 130 lines, is what Lean takes a rule to mean. Read it.
- **Writing the answer.** The theorem assumes that each write to standard output takes its byte, and that nobody stops the program with a signal. If a write fails, the program's code exits with one, but the theorem does not cover that.
- **From tock to Lean.** Plain Rust in `src/prove.rs` turns the rule into a sentence, and `Main.lean` reads the sentence. Neither is proved. `lean/proven/differential.py` writes its own sentences and compares the programs on made-up files: with `tock count` where a `.shi` file can ask the same thing, and with a short reader in the same script for `at least`, `and`, `or` and numbers. `differential.json` has how many of each. The step from a rule to its sentence has a smaller test, on one rule with and without a row limit, in `tests/prove.rs`.
- **The model.** Rattle's model of an x86-64 processor and of Linux, at the pinned commit in `lean/proven/upstream.sh`. Its authors test its match with real machines and do not prove it. They call Rattle a research preview and ask people not to use it in production.
- **Lean's kernel**, version 4.33.1, and the machine it runs on.

## A second checker

AnTT, a proof checker with none of Lean's code, checks a separate and narrower proof in `lean/proven/antt`: one pass over any file counts the lines that begin with some bytes. It then accepts the 31 October counts and refuses a wrong one. It knows nothing of columns, quotes or the Linux program. The October file has one column and no quotes, so there the two meanings give the same numbers.

## Where it differs from `tock count`

The theorem is about the rows of a file. It does not know what day it is or which days are still filling in. So `tock prove` checks those first, in plain Rust: it refuses a day that is not over, and one of the newest days that the rule leaves out as `still_filling`. `--today` sets the day, as it does for `count`. For a day with no rows the program prints 0, where `count` prints no line. It also refuses a rule with a `vintage`: that rule picks one of several dated copies of the source, and the theorem is about one file.

The rest come from reading both, and the made-up files stay clear of them. The program looks at bytes and tock at Unicode text, so it does not trim the wider set of Unicode spaces from a cell. It does not skip a byte order mark, so a file that starts with one gives minus 1. It matches a column name in any case for ASCII letters only. A file whose last line is a lone carriage return can count as one more row toward the limit.

## A distance checker

A second program with a theorem from its bytes: a checker for the distance of a qubit stabilizer code. It reads a certificate, prints 1 or 0, and its 1 is proved to mean that the rows in the certificate leave every Pauli of weight at most `t` with its own syndrome, so no Pauli other than the identity of weight at most `2t` commutes with every row: the pure distance is at least `2t + 1`.

```sh
sh lean/proven/build.sh
cd lean/proven
lake build distance && .lake/build/bin/distance Distance/out/checker Distance/out/Checker.lean
lake env lean Distance/out/Checker.lean      # the kernel compiles the checker again and checks every byte
python3 Distance/certify.py 1 XZZXI IXZZX XIXZZ ZXIXZ | Distance/out/checker      # prints 1
```

### The format

Lines end with a newline (byte 10) and words are cut at single spaces (byte 32). Nothing else separates anything.

```
n m t                     the qubits, the rows and the half distance, in decimal
x z                       a line for each qubit: the syndromes of X and of Z on it, m bits each
P s                       each Pauli of weight at most t: n letters of I, X, Y, Z, then its syndrome in m bits
N                         the number of Pauli lines
```

Bit `r` of a syndrome, counted from the left, belongs to row `r`. So `x` says which rows hold a Z or a Y on the qubit, and `z` which hold an X or a Y. The Pauli lines come in strictly increasing order of their syndromes read as binary numbers. For the [[5,1,3]] code with `t = 1` the file starts `5 4 1`, then `0001 1010` for the first qubit, and ends with `IIIYI 1111` and `16`. `Distance/certify.py` writes a certificate from rows given as Pauli strings; it is not trusted, since the checker checks what it writes.

### What the checker checks

As it reads, one byte at a time: three numbers in the header, with `n` at most 256, `m` at most 256 and `t` at most 7. A line for each qubit with two words of exactly `m` bits. Each Pauli line has exactly `n` letters and a syndrome of `m` bits; the checker computes the syndrome itself, as the exclusive or of the syndromes of X and Z on the qubits the Pauli acts on, compares it with the one written, and needs it above the one before. The weight is at most `t`. Last, the count, which must equal the number of Pauli lines and `total n t`, the number of Paulis of weight at most `t`, which the checker works out one qubit at a time as it reads the qubit lines (`total (k + 1) w = total k w + 3 total k (w - 1)`, the sum over `j ≤ w` of `C(k, j) 3^j`). Anything else gives 0: a missing newline, a byte after the count, a lower-case letter, two spaces.

### What is proven

In `lean/proven`, with no `sorry` and Lean's three usual axioms:

- `checker_correct` (`Proven/Checker.lean`): if the checker compiles to `file`, every fair run of `file` reads the whole input and prints `checker.run input`, or prints nothing if a read fails. It is `compile_correct` for this machine.
- `verdict_pass` (`Proven/CheckerCorrect.lean`): `checker.run input = 1 → DistinctUpTo (rowsOf input) (halfOf input)`. The core is the counting argument in `Proven/Code.lean`: Paulis of weight at most `t` in strictly increasing order of a number that two Paulis with one syndrome share are distinct, and when there are `total n t` of them, as many as there are such Paulis, every such Pauli is among them (`all_listed`, by pigeonhole against `upTo`, a list of all of them). The rest is an invariant over the byte loop that ties every variable of the machine to the lines read so far.
- `distance_pass`: the same 1 gives `NoQuietPauli (rowsOf input) (2 * halfOf input)`, by `quiet_of_distinct`.
- `Distance/out/Checker.lean`, written by `distance`, holds all 41,428 bytes of the checker and `program_checks`, both theorems for those bytes. The kernel compiles the checker again to check them, in about 20 seconds and 4.6 GB.

A syndrome of up to 256 bits does not fit in one machine word, so the checker holds each in five words of 62 bits, the first the highest, and `pk` in `Proven/Checker.lean` reads the five as one number. The exclusive or goes word by word (`pkF_xor` in `Proven/CheckerCorrect.lean`), the order is compared word by word (`below_lt`), and a bit read moves through all five words with its carry (`pk_double`). The tables of the syndromes of X and Z on each qubit take 2,560 words, written with `setAt`, an indexed write that the machine gained for this beside `get`, with its place in `compile_correct` (`Proven/MachineCorrect.lean`). Because the counting argument only needs a number that two Paulis with one syndrome share, the theorems kept their statements.

`Distance/refusals.json` has what Lean says to four broken copies of that certificate: a bit of the program flipped, a claim of one more than the half distance, a claim of distance `2t + 2`, and a missing proof. `Distance/differential.json` has the checker against a brute force written apart from it, on 600 random sets of rows (1 to 7 qubits, 1 to 8 rows, `t` from 0 to 2: they agree on all 600), on 60 wide ones (65 to 256 qubits and 65 to 256 rows, among them 256 by 256, `t` 1, or 2 up to 90 qubits, a third with two equal columns: they agree on all 60), and on twelve broken certificates of the [[5,1,3]] code, each of which gets 0. Past the limits, 257 qubits or 257 rows, the checker says 0.

### On a published code

The quantum Golay code [[23,1,7]], from the cyclic binary Golay code (`Distance/golay.py` writes its 22 rows from `g(x) = x^11 + x^10 + x^6 + x^5 + x^4 + x^2 + 1`): with `t = 3` the certificate has 50,164 Paulis and 2.4 MB, and the checker prints 1 in about a second, so its distance is at least 7. With `t = 4` it prints 0. Girard's [[62,33,7]] code (`Distance/codes/girard-n062-k033-d07.txt`, from [qubit-stabilizer-codes-2026](https://github.com/MarinAndreGirard/qubit-stabilizer-codes-2026), CC BY 4.0, sha256 `0f0506bc36b84be4ef0b9b0911271b718857e51521da5ab7914cb6b39d59ee19`): with `t = 3` the certificate has 1,038,346 Paulis and 96.6 MB, and the checker prints 1 in 53 seconds, so its distance is at least 7. With `t = 4` (46,223,791 Paulis, 4.3 GB, written by `certify_big.py`) it prints 0 after 40 minutes, and the sorted list does hold Paulis with one syndrome. The other codes of Girard's list and Marchesi's 63 have not been run.

### What you still trust

- **The reader.** `lines`, `wordOf`, `decimal`, `bit`, `rowsOf` and `halfOf` in `Proven/Code.lean`, about 40 lines with their comments, are what Lean takes the file to mean. Read them.
- **That the rows are the code.** The theorem is about the rows in the file. Whether they are the stabilizer generators of a published code is a step outside Lean: whoever wrote the file, and `certify.py`, which is short.
- **From no quiet Pauli to the distance.** `NoQuietPauli rows (2t)` says every Pauli other than the identity of weight at most `2t` anticommutes with some row, so none of them is a logical operator, and the distance is at least `2t + 1`. That last step is the definition of the distance of a stabilizer code, which Lean here does not state. It is the pure distance: a degenerate code, with a stabilizer element of weight at most `2t`, cannot pass, even if its distance is `2t + 1`. Only odd distances can be shown, `2t + 1`.
- **The model and Lean's kernel**, as for the counts above.

## Who else does this

[LeanExe](https://github.com/exaspec/leanexe) compiles programs written in a subset of Lean, including programs that read standard input, with theorems down to the machine code on several targets. It is broader and older than this. [Verified room rates](https://github.com/LukeLamb/verified-room-rates) proves a hotel's price rules in the Rattle language, and [FormSpec](https://github.com/shiqimei/formspec) proves code against written requirements. What is different here is narrow: the input is a sentence about a table that a person can read, and the output is one Linux file with one theorem from its bytes to that sentence.

Rattle's own compiler was not used. Building it takes 32 GiB of memory and four to six hours on 12 cores, by its guide, and this was built on 4 cores and 15 GB. Only its processor and Linux model is.
