# A count that carries its own proof

`tock prove` turns one day of a counting rule into a small Linux program and a theorem about it. Lean's kernel checks the theorem. This page says what the theorem covers and what you still have to trust. It is a research demo and no Tickerz number depends on it.

```sh
sh lean/proven/build.sh      # once: fetches the model, builds the compiler and its proof
cargo run -- prove site/fixtures/lean/perm.tock site/fixtures/lean/perm.csv --day 2026-12-07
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

The rules covered count the rows of a CSV file where tests hold. A test is that a cell begins with some text, or that it is a plain decimal number of at least some value. Tests join with `and` and `or`. A rule may refuse a file with too many rows. `tock prove` reaches the part that `.tock` files can say today: the rows of a day. The rest is in the sentences of `lean/proven`.

## What you still trust

- **The rows.** The theorem says the count follows from the file. It says nothing about whether the file is true or complete.
- **The meaning.** `Rule.answer` in `lean/proven/Proven/Rule.lean`, about 130 lines, is what Lean takes a rule to mean. Read it.
- **Writing the answer.** The theorem assumes that each write to standard output takes its byte, and that nobody stops the program with a signal. If a write fails, the program's code exits with one, but the theorem does not cover that.
- **From tock to Lean.** Plain Rust in `src/prove.rs` turns the rule into a sentence, and `Main.lean` reads the sentence. Neither is proved. `lean/proven/differential.py` writes its own sentences and compares the programs on made-up files: with `tock count` where a `.tock` file can ask the same thing, and with a short reader in the same script for `at least`, `and`, `or` and numbers. `differential.json` has how many of each. The step from a rule to its sentence has a smaller test, on one rule with and without a row limit, in `tests/prove.rs`.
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
- `Distance/out/Checker.lean`, written by `distance`, holds all 41,475 bytes of the checker and `program_checks`, both theorems for those bytes. The kernel compiles the checker again to check them, in about 20 seconds and 4.6 GB.

The meaning, `checker.run`, takes the input one byte at a time; the program reads it eight bytes at a time. Each read asks for eight bytes into a slot that holds zero, and Linux may give fewer. The loop then takes the bytes one at a time with a division by 256, which leaves the lowest byte in one register and the rest of the word in another. The word and the count of bytes left wait in two slots above the variables while the step runs, so no register has to keep them. In `Proven/Logic.lean`, `read` is the rule for a read of up to eight bytes and `toBytes_lowFirst` ties the bytes in the slot to one number, and `divByte` is the rule for the division (Rattle's rule for dividing by ten, with 256). In `Proven/MachineCorrect.lean`, `Ends.bytes` is the loop over the bytes of one read, by induction over them, and `Ends.loop` the loop over the reads, by induction over what is left of the input. The theorem is the one it was, for every machine, so the rules' counts and their theorems did not change either: all 33 in `counts.tsv` print what they printed. The checker went from about 4 MB a second to about 8.5: it now spends its time in its own step, not in Linux.

A syndrome of up to 256 bits does not fit in one machine word, so the checker holds each in five words of 62 bits, the first the highest, and `pk` in `Proven/Checker.lean` reads the five as one number. The exclusive or goes word by word (`pkF_xor` in `Proven/CheckerCorrect.lean`), the order is compared word by word (`below_lt`), and a bit read moves through all five words with its carry (`pk_double`). The tables of the syndromes of X and Z on each qubit take 2,560 words, written with `setAt`, an indexed write that the machine gained for this beside `get`, with its place in `compile_correct` (`Proven/MachineCorrect.lean`). Because the counting argument only needs a number that two Paulis with one syndrome share, the theorems kept their statements.

`Distance/refusals.json` has what Lean says to four broken copies of that certificate: a bit of the program flipped, a claim of one more than the half distance, a claim of distance `2t + 2`, and a missing proof. `Distance/differential.json` has the checker against a brute force written apart from it, on 600 random sets of rows (1 to 7 qubits, 1 to 8 rows, `t` from 0 to 2: they agree on all 600), on 60 wide ones (65 to 256 qubits and 65 to 256 rows, among them 256 by 256, `t` 1, or 2 up to 90 qubits, a third with two equal columns: they agree on all 60), and on twelve broken certificates of the [[5,1,3]] code, each of which gets 0. Past the limits, 257 qubits or 257 rows, the checker says 0.

### On a published code

The quantum Golay code [[23,1,7]], from the cyclic binary Golay code (`Distance/golay.py` writes its 22 rows from `g(x) = x^11 + x^10 + x^6 + x^5 + x^4 + x^2 + 1`): with `t = 3` the certificate has 50,164 Paulis and 2.4 MB, and the checker prints 1 in about a second, so its distance is at least 7. With `t = 4` it prints 0. Girard's [[62,33,7]] code (`Distance/codes/girard-n062-k033-d07.txt`, from [qubit-stabilizer-codes-2026](https://github.com/MarinAndreGirard/qubit-stabilizer-codes-2026), CC BY 4.0, sha256 `0f0506bc36b84be4ef0b9b0911271b718857e51521da5ab7914cb6b39d59ee19`): with `t = 3` the certificate has 1,038,346 Paulis and 96.6 MB, and the checker prints 1 in 53 seconds, so its distance is at least 7. With `t = 4` (46,223,791 Paulis, 4.3 GB, written by `certify_big.py`) it prints 0 after 40 minutes, and the sorted list does hold Paulis with one syndrome. The checker widened to 256 qubits gives both verdicts again: 1 at `t = 3` in 24 seconds, and 0 at `t = 4` after 19 minutes, with the certificate streamed from `certify_big.py` (4,298,816,300 bytes, sha256 `f82891589ffe8742126a222ecac2f1c7b786ef56c746dbc83cd822ccea25668c`). Girard's other codes of `d` 5 or 7 are recounted with the published records below. Marchesi's 63 were not run: by December 31 [Distcert](https://arxiv.org/abs/2612.45820) certified 169 codes up to 5,278 qubits, so 57 more of the same kind would add little.

### Published records

`Distance/recount.py` fetches three records from Zenodo and a fourth from GitHub (below), each CC BY 4.0, and a second version of one of them (below), checks their files against pinned checksums, and recounts every code in them whose claimed distance `d` is 5 or 7, at `t = (d - 1) / 2`: Daniil Demin's 77 codes ([10.5281/zenodo.25069087](https://doi.org/10.5281/zenodo.25069087)), version 1.0.0 of Arda Turgut's 112 ([10.5281/zenodo.25108366](https://doi.org/10.5281/zenodo.25108366); its version 1.1.0 is below), and Eugene Volokitin's 10 ([10.5281/zenodo.25095439](https://doi.org/10.5281/zenodo.25095439)). Each file's sha256 is the one its author lists. It writes each certificate, streams it into the checker while hashing it, and keeps the verdict, the certificate's size and sha256 and the seconds in `Distance/records.json`. A 0 would be checked again with the brute force of `differential.py`; none came. From `lean/proven`, `python3 Distance/recount.py --budget 30 --jobs 3` runs it again; a code already in `records.json` from the same file bytes, and recorded in `Distance/out/progress.jsonl`, keeps its row, and `--fresh` runs every code again. Each row names the sha256 of the checker that gave it.

Of the 199 codes, 126 have `d` of 5 or 7. The other 73 have an even `d`, which the checker cannot show, or `d = 9`, whose certificates at `t = 4` run to hundreds of GB.

- **All 79 with `d = 5` print 1**, at `t = 2`, `n` from 133 to 254: certificates of 12.5 to 81.5 MB, 2 to 26 seconds each.
- **The 18 with `d = 7` and `n` from 83 to 125 print 1**, at `t = 3`: certificates of 0.29 to 1.39 GB, 59 to 249 seconds each.
- **The 29 with `d = 7` and `n` from 223 to 255 print 1**, at `t = 3`: certificates of 13.0 to 21.9 GB, 526 GB in all, 38 to 59 minutes each. Each certificate was streamed into the checker while being hashed and never kept: its size and sha256 are in `records.json`. The checker reads eight bytes per system call, about 6 MB a second with three runs at once on four cores, and the 126 codes took 8 hours 45 minutes, 24.8 hours of checker time.

So every one of the 126 codes with `d` of 5 or 7 in the three records has a proved verdict, and every verdict is 1.

A fourth record, Marin Girard's [qubit-stabilizer-codes-2026](https://github.com/MarinAndreGirard/qubit-stabilizer-codes-2026) on GitHub (CC BY 4.0), is read at the pinned commit `1dfc1a45364bfafeb5226227761ee0c335dce39e`, and each file is checked against the sha256 its `codes.csv` lists. Of its 192 codes, 22 have `d` of 5 or 7, and all 22 print 1 with the same checker: the 9 with `d = 5` (`n` from 134 to 251) in 3 to 15 seconds, and the 13 with `d = 7` (`n` from 62 to 252) in 28 seconds to 58 minutes, 179 GB of certificates in all, 9.2 hours of checker time. The other 170 have an even `d` or a `d` of 9 to 13. With Girard's, 148 codes have a proved verdict, every one 1, and the witness checker below found a logical operator of weight `d` for each of the 148.

Version 1.1.0 of Turgut's record ([10.5281/zenodo.25647439](https://doi.org/10.5281/zenodo.25647439), concept [10.5281/zenodo.25108365](https://doi.org/10.5281/zenodo.25108365), CC BY 4.0, published December 26) has 195 codes. Its six files have the md5 that Zenodo lists, and each of the 195 matrices has the sha256 its `codes.csv` lists. Here `d = 9` is recounted too, at `t = 4`, for each code whose certificate fits the free disk of the run, 57.6 GB at its start (`--budget disk`). Of the 195, 119 have `d` of 5, 7 or 9; the other 76 have an even `d` or `d = 11`. The run stopped on a bug of its own at the last step, after every verdict, and before it wrote `records.json` (a variable named `size` hid the function of that name; fixed). A second run, `python3 Distance/recount.py --budget 57.6 --sources demin,turgut,volokitin,girard,turgut-1.1.0`, ran no checker, kept each verdict from `Distance/out/progress.jsonl` and wrote the file; every row of the other records is the same as before. `--sources` leaves out Marchesi's record, which was not run.

- **61 files have the same bytes as files of version 1.0.0** that already have a verdict: 36 with `d = 5` and 25 with `d = 7`. They were not run again; each keeps that row, with `same_bytes_as` naming it, and is counted once.
- **The one new code with `d = 5`**, [[172,149,5]], prints 1 at `t = 2` in 4.3 seconds (26.2 MB).
- **The 7 with `d = 9` whose certificates fit print 1**, at `t = 4`: `n` from 89 to 104, certificates of 26.7 to 56.6 GB, 304 GB in all, 1.4 to 3.2 hours each, 15.6 hours of checker time with three runs at once.
- **The other 50 with `d = 9` were not run**: `n` from 107 to 254, certificates of an estimated 64.8 GB to 4.3 TB. Each row says so in `not_run`, with the estimate.

No verdict was 0, so the brute force of `differential.py` had nothing to check again. With version 1.1.0, 156 codes have a proved verdict, every one 1: 89 with `d = 5`, 60 with `d = 7` and 7 with `d = 9`.

A 1 proves, for the rows read from that file, that every Pauli of weight at most `t` has its own syndrome, so the pure distance is at least `d`. On its own it says nothing about whether `d` is the exact distance, nor that the rows commute or have rank `n - k`; the witness checker below shows the first two for every code. Demin and Turgut list different codes in the same cells: no two certificates are the same. `python3 Distance/recount.py --table` prints every row, as below. The sha256 is the first 16 hex digits of the code's file; `Distance/records.json` has all of it, and the certificate's.

| source | file | sha256 | n | k | d | t | verdict | certificate | seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| demin | `code_83_52_7.txt` | `09b366b52597ac32` | 83 | 52 | 7 | 3 | 1 | 291.4 MB | 59.2 |
| demin | `code_101_68_7.txt` | `f0fcfb6f0dff1560` | 101 | 68 | 7 | 3 | 1 | 618.2 MB | 119.3 |
| demin | `code_104_71_7.txt` | `c1dcb5c43344f614` | 104 | 71 | 7 | 3 | 1 | 690.2 MB | 129.6 |
| demin | `code_108_75_7.txt` | `d21148d3b1515811` | 108 | 75 | 7 | 3 | 1 | 795.7 MB | 149.1 |
| demin | `code_109_76_7.txt` | `a4ba7f292751bceb` | 109 | 76 | 7 | 3 | 1 | 823.9 MB | 154.3 |
| demin | `code_110_77_7.txt` | `7e8f365284d8a4ea` | 110 | 77 | 7 | 3 | 1 | 852.8 MB | 156.8 |
| demin | `code_111_78_7.txt` | `8c27ba4ac90b7fb7` | 111 | 78 | 7 | 3 | 1 | 882.5 MB | 166.0 |
| demin | `code_123_89_7.txt` | `e628fa0c86646f21` | 123 | 89 | 7 | 3 | 1 | 1.31 GB | 228.6 |
| demin | `code_125_91_7.txt` | `54c530622d313aee` | 125 | 91 | 7 | 3 | 1 | 1.39 GB | 243.3 |
| demin | `code_133_111_5.txt` | `bef1a056d26bb7a2` | 133 | 111 | 5 | 2 | 1 | 12.5 MB | 3.7 |
| demin | `code_135_113_5.txt` | `fc1bae538df11eea` | 135 | 113 | 5 | 2 | 1 | 13.0 MB | 5.6 |
| demin | `code_136_114_5.txt` | `e3ddb4d141591226` | 136 | 114 | 5 | 2 | 1 | 13.3 MB | 3.9 |
| demin | `code_140_117_5.txt` | `30995d869a344193` | 140 | 117 | 5 | 2 | 1 | 14.5 MB | 5.4 |
| demin | `code_143_120_5.txt` | `813b9787c704f1cb` | 143 | 120 | 5 | 2 | 1 | 15.4 MB | 4.6 |
| demin | `code_145_122_5.txt` | `86a44a38dc4caf64` | 145 | 122 | 5 | 2 | 1 | 16.1 MB | 3.8 |
| demin | `code_147_124_5.txt` | `d390fff3f9aa891a` | 147 | 124 | 5 | 2 | 1 | 16.7 MB | 3.6 |
| demin | `code_149_126_5.txt` | `a698e5496bfc5350` | 149 | 126 | 5 | 2 | 1 | 17.4 MB | 4.1 |
| demin | `code_150_127_5.txt` | `68530f89f0e16070` | 150 | 127 | 5 | 2 | 1 | 17.7 MB | 4.3 |
| demin | `code_151_128_5.txt` | `edfe6006c87c4ccc` | 151 | 128 | 5 | 2 | 1 | 18.0 MB | 6.0 |
| demin | `code_152_129_5.txt` | `1dd880bce7806438` | 152 | 129 | 5 | 2 | 1 | 18.4 MB | 5.2 |
| demin | `code_153_130_5.txt` | `acac98cfc60dcec0` | 153 | 130 | 5 | 2 | 1 | 18.7 MB | 5.2 |
| demin | `code_154_131_5.txt` | `917e90fce6a56d52` | 154 | 131 | 5 | 2 | 1 | 19.1 MB | 4.7 |
| demin | `code_155_132_5.txt` | `033546afa4e3bb05` | 155 | 132 | 5 | 2 | 1 | 19.4 MB | 4.5 |
| demin | `code_156_133_5.txt` | `c60b040a2ae1aacd` | 156 | 133 | 5 | 2 | 1 | 19.8 MB | 4.6 |
| demin | `code_157_134_5.txt` | `99fb34e6d941a014` | 157 | 134 | 5 | 2 | 1 | 20.2 MB | 5.5 |
| demin | `code_158_135_5.txt` | `82f5a96b660483fa` | 158 | 135 | 5 | 2 | 1 | 20.5 MB | 5.4 |
| demin | `code_159_136_5.txt` | `79cb21dc09aae1a7` | 159 | 136 | 5 | 2 | 1 | 20.9 MB | 6.0 |
| demin | `code_160_137_5.txt` | `905a76cd0c105cef` | 160 | 137 | 5 | 2 | 1 | 21.3 MB | 7.5 |
| demin | `code_161_138_5.txt` | `bfdf2d53776d93f7` | 161 | 138 | 5 | 2 | 1 | 21.7 MB | 6.4 |
| demin | `code_162_139_5.txt` | `9cd05556e24d59bc` | 162 | 139 | 5 | 2 | 1 | 22.0 MB | 6.2 |
| demin | `code_163_140_5.txt` | `e0daeccaaae8cdd1` | 163 | 140 | 5 | 2 | 1 | 22.4 MB | 7.4 |
| demin | `code_166_143_5.txt` | `3f36ee32c5ac54c2` | 166 | 143 | 5 | 2 | 1 | 23.6 MB | 5.9 |
| demin | `code_167_144_5.txt` | `884a6688f7902396` | 167 | 144 | 5 | 2 | 1 | 24.1 MB | 5.9 |
| demin | `code_168_145_5.txt` | `55eba782de104dc5` | 168 | 145 | 5 | 2 | 1 | 24.5 MB | 6.2 |
| demin | `code_169_146_5.txt` | `73754812c61d1a99` | 169 | 146 | 5 | 2 | 1 | 24.9 MB | 6.3 |
| demin | `code_176_153_5.txt` | `1cb2d846792f60b8` | 176 | 153 | 5 | 2 | 1 | 28.0 MB | 7.8 |
| demin | `code_231_192_7.txt` | `62f3088d950dc6c1` | 231 | 192 | 7 | 3 | 1 | 14.96 GB | 2622.4 |
| demin | `code_233_194_7.txt` | `86de398087974fb7` | 233 | 194 | 7 | 3 | 1 | 15.46 GB | 2736.2 |
| demin | `code_235_196_7.txt` | `afd34833d47cfc8e` | 235 | 196 | 7 | 3 | 1 | 15.98 GB | 2791.9 |
| demin | `code_236_197_7.txt` | `1cfbbeed2f7b3167` | 236 | 197 | 7 | 3 | 1 | 16.25 GB | 2805.9 |
| demin | `code_239_200_7.txt` | `2d26f801f2b2e273` | 239 | 200 | 7 | 3 | 1 | 17.06 GB | 2851.6 |
| demin | `code_240_201_7.txt` | `6c17e32e148c39f1` | 240 | 201 | 7 | 3 | 1 | 17.34 GB | 2827.7 |
| demin | `code_242_203_7.txt` | `9bca9d2a58eb3b1a` | 242 | 203 | 7 | 3 | 1 | 17.90 GB | 2818.9 |
| demin | `code_243_218_5.txt` | `1a90c9921624dd00` | 243 | 218 | 5 | 2 | 1 | 71.7 MB | 17.4 |
| demin | `code_244_205_7.txt` | `1c6317172e278f4e` | 244 | 205 | 7 | 3 | 1 | 18.48 GB | 2880.1 |
| demin | `code_244_219_5.txt` | `fe2233b6f1620925` | 244 | 219 | 5 | 2 | 1 | 72.5 MB | 20.9 |
| demin | `code_246_207_7.txt` | `9e7556f9cbb806e4` | 246 | 207 | 7 | 3 | 1 | 19.07 GB | 2941.0 |
| demin | `code_246_221_5.txt` | `41ad6ab05c7b71f4` | 246 | 221 | 5 | 2 | 1 | 74.3 MB | 21.9 |
| demin | `code_248_209_7.txt` | `eebb575ff4342fde` | 248 | 209 | 7 | 3 | 1 | 19.68 GB | 3028.7 |
| demin | `code_248_223_5.txt` | `319bb706154fdafe` | 248 | 223 | 5 | 2 | 1 | 76.0 MB | 19.2 |
| demin | `code_250_211_7.txt` | `6618a05baad6dc23` | 250 | 211 | 7 | 3 | 1 | 20.30 GB | 3161.1 |
| demin | `code_250_225_5.txt` | `5b454ca3116b95c2` | 250 | 225 | 5 | 2 | 1 | 77.8 MB | 17.5 |
| demin | `code_252_227_5.txt` | `2d10827d392b3ae4` | 252 | 227 | 5 | 2 | 1 | 79.6 MB | 20.1 |
| demin | `code_253_214_7.txt` | `bdd56856b1fb35e7` | 253 | 214 | 7 | 3 | 1 | 21.26 GB | 3378.0 |
| demin | `code_254_229_5.txt` | `dea784d49bff4fae` | 254 | 229 | 5 | 2 | 1 | 81.5 MB | 16.3 |
| demin | `code_255_216_7.txt` | `8909d99026264bc8` | 255 | 216 | 7 | 3 | 1 | 21.91 GB | 3568.0 |
| girard | `n062_k033_d07.txt` | `0f0506bc36b84be4` | 62 | 33 | 7 | 3 | 1 | 96.6 MB | 28.4 |
| girard | `n100_k067_d07.txt` | `3b990730bc6a41e2` | 100 | 67 | 7 | 3 | 1 | 595.5 MB | 154.5 |
| girard | `n112_k079_d07.txt` | `05f009a3c9f52b69` | 112 | 79 | 7 | 3 | 1 | 912.9 MB | 224.3 |
| girard | `n134_k112_d05.txt` | `dfcb15c53da1cb5d` | 134 | 112 | 5 | 2 | 1 | 12.7 MB | 2.8 |
| girard | `n142_k119_d05.txt` | `5492cc7d54843c65` | 142 | 119 | 5 | 2 | 1 | 15.1 MB | 3.5 |
| girard | `n144_k121_d05.txt` | `67de9b68064c6fc1` | 144 | 121 | 5 | 2 | 1 | 15.7 MB | 3.0 |
| girard | `n146_k123_d05.txt` | `91d122f85511b762` | 146 | 123 | 5 | 2 | 1 | 16.4 MB | 3.6 |
| girard | `n148_k125_d05.txt` | `d006a36498602edf` | 148 | 125 | 5 | 2 | 1 | 17.0 MB | 2.8 |
| girard | `n230_k191_d07.txt` | `d4bd1d537b8c6f2c` | 230 | 191 | 7 | 3 | 1 | 14.71 GB | 2988.7 |
| girard | `n232_k193_d07.txt` | `518c0b461426f28f` | 232 | 193 | 7 | 3 | 1 | 15.21 GB | 3081.1 |
| girard | `n234_k195_d07.txt` | `6158fed6de6dfbfc` | 234 | 195 | 7 | 3 | 1 | 15.72 GB | 3180.0 |
| girard | `n238_k199_d07.txt` | `9fbb204f5f38342b` | 238 | 199 | 7 | 3 | 1 | 16.78 GB | 3369.4 |
| girard | `n241_k202_d07.txt` | `bd6d5691c921f636` | 241 | 202 | 7 | 3 | 1 | 17.62 GB | 3215.5 |
| girard | `n243_k204_d07.txt` | `70f86d666133e200` | 243 | 204 | 7 | 3 | 1 | 18.19 GB | 3297.3 |
| girard | `n245_k206_d07.txt` | `4a7f699d0671b192` | 245 | 206 | 7 | 3 | 1 | 18.77 GB | 3317.5 |
| girard | `n245_k220_d05.txt` | `f1ce4e4626e100ca` | 245 | 220 | 5 | 2 | 1 | 73.4 MB | 11.5 |
| girard | `n247_k208_d07.txt` | `7bf74a4d6d8df15f` | 247 | 208 | 7 | 3 | 1 | 19.37 GB | 3451.4 |
| girard | `n247_k222_d05.txt` | `d470f2d3b66721eb` | 247 | 222 | 5 | 2 | 1 | 75.1 MB | 12.1 |
| girard | `n249_k210_d07.txt` | `97a5226fe07f03e2` | 249 | 210 | 7 | 3 | 1 | 19.99 GB | 3406.4 |
| girard | `n249_k224_d05.txt` | `6258cbc0db6408ce` | 249 | 224 | 5 | 2 | 1 | 76.9 MB | 14.9 |
| girard | `n251_k226_d05.txt` | `371d3970c75266e3` | 251 | 226 | 5 | 2 | 1 | 78.7 MB | 12.0 |
| girard | `n252_k213_d07.txt` | `99554e33f1ad7242` | 252 | 213 | 7 | 3 | 1 | 20.93 GB | 3391.2 |
| turgut | `n083_k052_d07.txt` | `4df2a795dedc6a21` | 83 | 52 | 7 | 3 | 1 | 291.4 MB | 59.7 |
| turgut | `n101_k068_d07.txt` | `420dd6f5162a7591` | 101 | 68 | 7 | 3 | 1 | 618.2 MB | 118.1 |
| turgut | `n104_k071_d07.txt` | `440f4d02949e7475` | 104 | 71 | 7 | 3 | 1 | 690.2 MB | 129.0 |
| turgut | `n108_k075_d07.txt` | `a09a76d51d4e1a0f` | 108 | 75 | 7 | 3 | 1 | 795.7 MB | 146.9 |
| turgut | `n109_k076_d07.txt` | `e92e044a3b2e99f9` | 109 | 76 | 7 | 3 | 1 | 823.9 MB | 158.5 |
| turgut | `n110_k077_d07.txt` | `1c852f2205815b61` | 110 | 77 | 7 | 3 | 1 | 852.8 MB | 163.1 |
| turgut | `n111_k078_d07.txt` | `3b649b5c28b961eb` | 111 | 78 | 7 | 3 | 1 | 882.5 MB | 166.6 |
| turgut | `n123_k089_d07.txt` | `0e5db39d091d47b0` | 123 | 89 | 7 | 3 | 1 | 1.31 GB | 233.1 |
| turgut | `n125_k091_d07.txt` | `676f0be867f7830c` | 125 | 91 | 7 | 3 | 1 | 1.39 GB | 248.5 |
| turgut | `n133_k111_d05.txt` | `5bb683932d54748b` | 133 | 111 | 5 | 2 | 1 | 12.5 MB | 4.4 |
| turgut | `n135_k113_d05.txt` | `66b9c7be2a7808b8` | 135 | 113 | 5 | 2 | 1 | 13.0 MB | 3.8 |
| turgut | `n136_k114_d05.txt` | `afedf1f8e3784847` | 136 | 114 | 5 | 2 | 1 | 13.3 MB | 3.5 |
| turgut | `n139_k117_d05.txt` | `7352c669d4f6b679` | 139 | 117 | 5 | 2 | 1 | 14.1 MB | 5.2 |
| turgut | `n143_k120_d05.txt` | `914ad05314882ed2` | 143 | 120 | 5 | 2 | 1 | 15.4 MB | 3.7 |
| turgut | `n145_k122_d05.txt` | `6d15f8b3af429f44` | 145 | 122 | 5 | 2 | 1 | 16.1 MB | 4.3 |
| turgut | `n147_k124_d05.txt` | `c58c130e7ff67981` | 147 | 124 | 5 | 2 | 1 | 16.7 MB | 4.3 |
| turgut | `n149_k126_d05.txt` | `a31f051067d16d59` | 149 | 126 | 5 | 2 | 1 | 17.4 MB | 4.7 |
| turgut | `n150_k127_d05.txt` | `f6d2d64b353a18ed` | 150 | 127 | 5 | 2 | 1 | 17.7 MB | 4.2 |
| turgut | `n151_k128_d05.txt` | `68ea23793fe0f97f` | 151 | 128 | 5 | 2 | 1 | 18.0 MB | 3.3 |
| turgut | `n152_k129_d05.txt` | `d330deaeb2c31473` | 152 | 129 | 5 | 2 | 1 | 18.4 MB | 4.9 |
| turgut | `n153_k130_d05.txt` | `328913197345d358` | 153 | 130 | 5 | 2 | 1 | 18.7 MB | 4.7 |
| turgut | `n154_k131_d05.txt` | `17a5335dcb25c59f` | 154 | 131 | 5 | 2 | 1 | 19.1 MB | 4.5 |
| turgut | `n155_k132_d05.txt` | `c8b165554f695479` | 155 | 132 | 5 | 2 | 1 | 19.4 MB | 4.5 |
| turgut | `n156_k133_d05.txt` | `dfc89a89bf09149e` | 156 | 133 | 5 | 2 | 1 | 19.8 MB | 5.8 |
| turgut | `n157_k134_d05.txt` | `1b71c9a4f0ae4a91` | 157 | 134 | 5 | 2 | 1 | 20.2 MB | 3.9 |
| turgut | `n158_k135_d05.txt` | `e7f346ff7e40f91c` | 158 | 135 | 5 | 2 | 1 | 20.5 MB | 7.2 |
| turgut | `n159_k136_d05.txt` | `3caea4192a28e953` | 159 | 136 | 5 | 2 | 1 | 20.9 MB | 5.2 |
| turgut | `n160_k137_d05.txt` | `a403c1b6726d07c2` | 160 | 137 | 5 | 2 | 1 | 21.3 MB | 5.3 |
| turgut | `n161_k138_d05.txt` | `ff6c707361109602` | 161 | 138 | 5 | 2 | 1 | 21.7 MB | 5.4 |
| turgut | `n162_k139_d05.txt` | `c9e3fef4a7a6ddf8` | 162 | 139 | 5 | 2 | 1 | 22.0 MB | 5.5 |
| turgut | `n163_k140_d05.txt` | `fb0e0ea035ec8809` | 163 | 140 | 5 | 2 | 1 | 22.4 MB | 6.3 |
| turgut | `n166_k143_d05.txt` | `60b95e85429f14f9` | 166 | 143 | 5 | 2 | 1 | 23.6 MB | 6.3 |
| turgut | `n167_k144_d05.txt` | `7f630d28e070a3c8` | 167 | 144 | 5 | 2 | 1 | 24.1 MB | 6.5 |
| turgut | `n168_k145_d05.txt` | `6c0b33cd061cceb9` | 168 | 145 | 5 | 2 | 1 | 24.5 MB | 6.5 |
| turgut | `n169_k146_d05.txt` | `ee8a6bebcb09d33f` | 169 | 146 | 5 | 2 | 1 | 24.9 MB | 6.1 |
| turgut | `n173_k150_d05.txt` | `e1bd89dfa0fae4ec` | 173 | 150 | 5 | 2 | 1 | 26.6 MB | 6.5 |
| turgut | `n174_k151_d05.txt` | `fda443c3d4bb07cf` | 174 | 151 | 5 | 2 | 1 | 27.1 MB | 7.4 |
| turgut | `n223_k185_d07.txt` | `2ac8a56f127ba02f` | 223 | 185 | 7 | 3 | 1 | 13.01 GB | 2292.0 |
| turgut | `n231_k192_d07.txt` | `96275bc347983cbb` | 231 | 192 | 7 | 3 | 1 | 14.96 GB | 2659.7 |
| turgut | `n233_k194_d07.txt` | `ae96eca318fb95da` | 233 | 194 | 7 | 3 | 1 | 15.46 GB | 2705.9 |
| turgut | `n235_k196_d07.txt` | `47c4242ad6a63c5f` | 235 | 196 | 7 | 3 | 1 | 15.98 GB | 2781.5 |
| turgut | `n236_k197_d07.txt` | `00ddccdf74465eaf` | 236 | 197 | 7 | 3 | 1 | 16.25 GB | 2805.8 |
| turgut | `n239_k200_d07.txt` | `b40b4828538baf77` | 239 | 200 | 7 | 3 | 1 | 17.06 GB | 2825.4 |
| turgut | `n240_k201_d07.txt` | `33d031e8f541e2ff` | 240 | 201 | 7 | 3 | 1 | 17.34 GB | 2671.0 |
| turgut | `n242_k203_d07.txt` | `0e114ae8826b197f` | 242 | 203 | 7 | 3 | 1 | 17.90 GB | 2821.1 |
| turgut | `n243_k218_d05.txt` | `fa16f329e3d95941` | 243 | 218 | 5 | 2 | 1 | 71.7 MB | 18.7 |
| turgut | `n244_k205_d07.txt` | `3ee4d332936afd21` | 244 | 205 | 7 | 3 | 1 | 18.48 GB | 2863.1 |
| turgut | `n244_k219_d05.txt` | `b989c556a3c07d0d` | 244 | 219 | 5 | 2 | 1 | 72.5 MB | 18.2 |
| turgut | `n246_k207_d07.txt` | `367f786979339707` | 246 | 207 | 7 | 3 | 1 | 19.07 GB | 2945.7 |
| turgut | `n246_k221_d05.txt` | `b0c0e21fd470c2a9` | 246 | 221 | 5 | 2 | 1 | 74.3 MB | 17.4 |
| turgut | `n248_k209_d07.txt` | `015c76612df7155f` | 248 | 209 | 7 | 3 | 1 | 19.68 GB | 3019.2 |
| turgut | `n248_k223_d05.txt` | `f1f10e33ed89ce85` | 248 | 223 | 5 | 2 | 1 | 76.0 MB | 24.3 |
| turgut | `n250_k211_d07.txt` | `c99a673c53467913` | 250 | 211 | 7 | 3 | 1 | 20.30 GB | 3203.8 |
| turgut | `n250_k225_d05.txt` | `1e3ab8bd40a9313b` | 250 | 225 | 5 | 2 | 1 | 77.8 MB | 17.0 |
| turgut | `n251_k212_d07.txt` | `00a6e0c4fed4c617` | 251 | 212 | 7 | 3 | 1 | 20.61 GB | 3245.6 |
| turgut | `n252_k227_d05.txt` | `685e4395b2bac4a4` | 252 | 227 | 5 | 2 | 1 | 79.6 MB | 19.2 |
| turgut | `n253_k214_d07.txt` | `1cfffdf6a492bed6` | 253 | 214 | 7 | 3 | 1 | 21.26 GB | 3390.1 |
| turgut | `n253_k228_d05.txt` | `8fa94303ab23deb0` | 253 | 228 | 5 | 2 | 1 | 80.6 MB | 18.8 |
| turgut | `n254_k215_d07.txt` | `eb55536ab01b217e` | 254 | 215 | 7 | 3 | 1 | 21.58 GB | 3444.2 |
| turgut | `n254_k229_d05.txt` | `e2da9cd0188155d4` | 254 | 229 | 5 | 2 | 1 | 81.5 MB | 12.9 |
| turgut | `n255_k216_d07.txt` | `33a2fb995f99b39e` | 255 | 216 | 7 | 3 | 1 | 21.91 GB | 3566.6 |
| turgut-1.1.0 | `n083_k052_d07.txt` | `4df2a795dedc6a21` | 83 | 52 | 7 | 3 | 1, same bytes as 1.0.0 | 291.4 MB | 59.7 |
| turgut-1.1.0 | `n089_k047_d09.txt` | `cf5ce45c18256275` | 89 | 47 | 9 | 4 | 1 | 26.72 GB | 4892.0 |
| turgut-1.1.0 | `n096_k053_d09.txt` | `2e0d8c708cc4b3b1` | 96 | 53 | 9 | 4 | 1 | 38.49 GB | 6927.8 |
| turgut-1.1.0 | `n098_k055_d09.txt` | `081a9391d8a3cb73` | 98 | 55 | 9 | 4 | 1 | 42.43 GB | 7608.8 |
| turgut-1.1.0 | `n099_k056_d09.txt` | `481dedd4453fbebe` | 99 | 56 | 9 | 4 | 1 | 44.52 GB | 8011.6 |
| turgut-1.1.0 | `n100_k057_d09.txt` | `cdfb26a2774f71bc` | 100 | 57 | 9 | 4 | 1 | 46.69 GB | 8368.2 |
| turgut-1.1.0 | `n101_k058_d09.txt` | `444d5e2ecbd315f6` | 101 | 58 | 9 | 4 | 1 | 48.95 GB | 8907.8 |
| turgut-1.1.0 | `n101_k068_d07.txt` | `420dd6f5162a7591` | 101 | 68 | 7 | 3 | 1, same bytes as 1.0.0 | 618.2 MB | 118.1 |
| turgut-1.1.0 | `n104_k060_d09.txt` | `4b0cfae154abd80b` | 104 | 60 | 9 | 4 | 1 | 56.61 GB | 11380.1 |
| turgut-1.1.0 | `n104_k071_d07.txt` | `440f4d02949e7475` | 104 | 71 | 7 | 3 | 1, same bytes as 1.0.0 | 690.2 MB | 129.0 |
| turgut-1.1.0 | `n107_k063_d09.txt` | `5b5e892579067501` | 107 | 63 | 9 | 4 | not run | 64.78 GB (estimated) |  |
| turgut-1.1.0 | `n108_k075_d07.txt` | `a09a76d51d4e1a0f` | 108 | 75 | 7 | 3 | 1, same bytes as 1.0.0 | 795.7 MB | 146.9 |
| turgut-1.1.0 | `n109_k065_d09.txt` | `a84ab0823612414c` | 109 | 65 | 9 | 4 | not run | 70.73 GB (estimated) |  |
| turgut-1.1.0 | `n109_k076_d07.txt` | `e92e044a3b2e99f9` | 109 | 76 | 7 | 3 | 1, same bytes as 1.0.0 | 823.9 MB | 158.5 |
| turgut-1.1.0 | `n110_k066_d09.txt` | `2d4b25da6c22d893` | 110 | 66 | 9 | 4 | not run | 73.87 GB (estimated) |  |
| turgut-1.1.0 | `n110_k077_d07.txt` | `1c852f2205815b61` | 110 | 77 | 7 | 3 | 1, same bytes as 1.0.0 | 852.8 MB | 163.1 |
| turgut-1.1.0 | `n111_k078_d07.txt` | `3b649b5c28b961eb` | 111 | 78 | 7 | 3 | 1, same bytes as 1.0.0 | 882.5 MB | 166.6 |
| turgut-1.1.0 | `n120_k075_d09.txt` | `ffc89e88ff46a906` | 120 | 75 | 9 | 4 | not run | 112.40 GB (estimated) |  |
| turgut-1.1.0 | `n121_k076_d09.txt` | `0ce7df8a1024859b` | 121 | 76 | 9 | 4 | not run | 116.92 GB (estimated) |  |
| turgut-1.1.0 | `n122_k077_d09.txt` | `7f8677a065204d5c` | 122 | 77 | 9 | 4 | not run | 121.59 GB (estimated) |  |
| turgut-1.1.0 | `n123_k089_d07.txt` | `0e5db39d091d47b0` | 123 | 89 | 7 | 3 | 1, same bytes as 1.0.0 | 1.31 GB | 233.1 |
| turgut-1.1.0 | `n125_k091_d07.txt` | `676f0be867f7830c` | 125 | 91 | 7 | 3 | 1, same bytes as 1.0.0 | 1.39 GB | 248.5 |
| turgut-1.1.0 | `n132_k086_d09.txt` | `9dfd53b17ee8cdbd` | 132 | 86 | 9 | 4 | not run | 178.00 GB (estimated) |  |
| turgut-1.1.0 | `n133_k111_d05.txt` | `5bb683932d54748b` | 133 | 111 | 5 | 2 | 1, same bytes as 1.0.0 | 12.5 MB | 4.4 |
| turgut-1.1.0 | `n134_k088_d09.txt` | `fff18487b8041e99` | 134 | 88 | 9 | 4 | not run | 191.24 GB (estimated) |  |
| turgut-1.1.0 | `n135_k113_d05.txt` | `66b9c7be2a7808b8` | 135 | 113 | 5 | 2 | 1, same bytes as 1.0.0 | 13.0 MB | 3.8 |
| turgut-1.1.0 | `n136_k090_d09.txt` | `a81f7b0e7a1e18a3` | 136 | 90 | 9 | 4 | not run | 205.25 GB (estimated) |  |
| turgut-1.1.0 | `n136_k114_d05.txt` | `afedf1f8e3784847` | 136 | 114 | 5 | 2 | 1, same bytes as 1.0.0 | 13.3 MB | 3.5 |
| turgut-1.1.0 | `n139_k117_d05.txt` | `7352c669d4f6b679` | 139 | 117 | 5 | 2 | 1, same bytes as 1.0.0 | 14.1 MB | 5.2 |
| turgut-1.1.0 | `n140_k093_d09.txt` | `2472a56bbeccb8c4` | 140 | 93 | 9 | 4 | not run | 236.98 GB (estimated) |  |
| turgut-1.1.0 | `n143_k096_d09.txt` | `bb43ed6dbbc01070` | 143 | 96 | 9 | 4 | not run | 262.24 GB (estimated) |  |
| turgut-1.1.0 | `n143_k120_d05.txt` | `914ad05314882ed2` | 143 | 120 | 5 | 2 | 1, same bytes as 1.0.0 | 15.4 MB | 3.7 |
| turgut-1.1.0 | `n144_k097_d09.txt` | `e462c1f8f4570ed0` | 144 | 97 | 9 | 4 | not run | 271.11 GB (estimated) |  |
| turgut-1.1.0 | `n145_k098_d09.txt` | `a90da11e940985d7` | 145 | 98 | 9 | 4 | not run | 280.23 GB (estimated) |  |
| turgut-1.1.0 | `n145_k122_d05.txt` | `6d15f8b3af429f44` | 145 | 122 | 5 | 2 | 1, same bytes as 1.0.0 | 16.1 MB | 4.3 |
| turgut-1.1.0 | `n146_k099_d09.txt` | `8af80969e40c88b4` | 146 | 99 | 9 | 4 | not run | 289.59 GB (estimated) |  |
| turgut-1.1.0 | `n147_k100_d09.txt` | `25b4883b49a85f3c` | 147 | 100 | 9 | 4 | not run | 299.20 GB (estimated) |  |
| turgut-1.1.0 | `n147_k124_d05.txt` | `c58c130e7ff67981` | 147 | 124 | 5 | 2 | 1, same bytes as 1.0.0 | 16.7 MB | 4.3 |
| turgut-1.1.0 | `n148_k101_d09.txt` | `5e4640f9b107e7af` | 148 | 101 | 9 | 4 | not run | 309.06 GB (estimated) |  |
| turgut-1.1.0 | `n149_k102_d09.txt` | `6f272e1c03d0e0df` | 149 | 102 | 9 | 4 | not run | 319.18 GB (estimated) |  |
| turgut-1.1.0 | `n149_k126_d05.txt` | `a31f051067d16d59` | 149 | 126 | 5 | 2 | 1, same bytes as 1.0.0 | 17.4 MB | 4.7 |
| turgut-1.1.0 | `n150_k103_d09.txt` | `6b59f1103a32bd93` | 150 | 103 | 9 | 4 | not run | 329.56 GB (estimated) |  |
| turgut-1.1.0 | `n150_k127_d05.txt` | `f6d2d64b353a18ed` | 150 | 127 | 5 | 2 | 1, same bytes as 1.0.0 | 17.7 MB | 4.2 |
| turgut-1.1.0 | `n151_k128_d05.txt` | `68ea23793fe0f97f` | 151 | 128 | 5 | 2 | 1, same bytes as 1.0.0 | 18.0 MB | 3.3 |
| turgut-1.1.0 | `n152_k129_d05.txt` | `d330deaeb2c31473` | 152 | 129 | 5 | 2 | 1, same bytes as 1.0.0 | 18.4 MB | 4.9 |
| turgut-1.1.0 | `n153_k130_d05.txt` | `328913197345d358` | 153 | 130 | 5 | 2 | 1, same bytes as 1.0.0 | 18.7 MB | 4.7 |
| turgut-1.1.0 | `n154_k131_d05.txt` | `17a5335dcb25c59f` | 154 | 131 | 5 | 2 | 1, same bytes as 1.0.0 | 19.1 MB | 4.5 |
| turgut-1.1.0 | `n155_k132_d05.txt` | `c8b165554f695479` | 155 | 132 | 5 | 2 | 1, same bytes as 1.0.0 | 19.4 MB | 4.5 |
| turgut-1.1.0 | `n156_k133_d05.txt` | `dfc89a89bf09149e` | 156 | 133 | 5 | 2 | 1, same bytes as 1.0.0 | 19.8 MB | 5.8 |
| turgut-1.1.0 | `n157_k134_d05.txt` | `1b71c9a4f0ae4a91` | 157 | 134 | 5 | 2 | 1, same bytes as 1.0.0 | 20.2 MB | 3.9 |
| turgut-1.1.0 | `n158_k135_d05.txt` | `e7f346ff7e40f91c` | 158 | 135 | 5 | 2 | 1, same bytes as 1.0.0 | 20.5 MB | 7.2 |
| turgut-1.1.0 | `n159_k136_d05.txt` | `3caea4192a28e953` | 159 | 136 | 5 | 2 | 1, same bytes as 1.0.0 | 20.9 MB | 5.2 |
| turgut-1.1.0 | `n160_k137_d05.txt` | `a403c1b6726d07c2` | 160 | 137 | 5 | 2 | 1, same bytes as 1.0.0 | 21.3 MB | 5.3 |
| turgut-1.1.0 | `n161_k138_d05.txt` | `ff6c707361109602` | 161 | 138 | 5 | 2 | 1, same bytes as 1.0.0 | 21.7 MB | 5.4 |
| turgut-1.1.0 | `n162_k139_d05.txt` | `c9e3fef4a7a6ddf8` | 162 | 139 | 5 | 2 | 1, same bytes as 1.0.0 | 22.0 MB | 5.5 |
| turgut-1.1.0 | `n163_k140_d05.txt` | `fb0e0ea035ec8809` | 163 | 140 | 5 | 2 | 1, same bytes as 1.0.0 | 22.4 MB | 6.3 |
| turgut-1.1.0 | `n166_k143_d05.txt` | `60b95e85429f14f9` | 166 | 143 | 5 | 2 | 1, same bytes as 1.0.0 | 23.6 MB | 6.3 |
| turgut-1.1.0 | `n167_k144_d05.txt` | `7f630d28e070a3c8` | 167 | 144 | 5 | 2 | 1, same bytes as 1.0.0 | 24.1 MB | 6.5 |
| turgut-1.1.0 | `n168_k145_d05.txt` | `6c0b33cd061cceb9` | 168 | 145 | 5 | 2 | 1, same bytes as 1.0.0 | 24.5 MB | 6.5 |
| turgut-1.1.0 | `n169_k146_d05.txt` | `ee8a6bebcb09d33f` | 169 | 146 | 5 | 2 | 1, same bytes as 1.0.0 | 24.9 MB | 6.1 |
| turgut-1.1.0 | `n172_k149_d05.txt` | `5c9ef1997ed797d5` | 172 | 149 | 5 | 2 | 1 | 26.2 MB | 4.3 |
| turgut-1.1.0 | `n173_k124_d09.txt` | `7065a8eb685dabe1` | 173 | 124 | 9 | 4 | not run | 659.10 GB (estimated) |  |
| turgut-1.1.0 | `n173_k150_d05.txt` | `e1bd89dfa0fae4ec` | 173 | 150 | 5 | 2 | 1, same bytes as 1.0.0 | 26.6 MB | 6.5 |
| turgut-1.1.0 | `n174_k151_d05.txt` | `fda443c3d4bb07cf` | 174 | 151 | 5 | 2 | 1, same bytes as 1.0.0 | 27.1 MB | 7.4 |
| turgut-1.1.0 | `n175_k126_d09.txt` | `4509a7e393980b9d` | 175 | 126 | 9 | 4 | not run | 696.49 GB (estimated) |  |
| turgut-1.1.0 | `n177_k128_d09.txt` | `c2f270b17e3f6038` | 177 | 128 | 9 | 4 | not run | 735.56 GB (estimated) |  |
| turgut-1.1.0 | `n179_k130_d09.txt` | `67fff00112a2e42b` | 179 | 130 | 9 | 4 | not run | 776.35 GB (estimated) |  |
| turgut-1.1.0 | `n181_k132_d09.txt` | `6b7dc8d0ae39666a` | 181 | 132 | 9 | 4 | not run | 818.93 GB (estimated) |  |
| turgut-1.1.0 | `n182_k133_d09.txt` | `a9947e6caa87316d` | 182 | 133 | 9 | 4 | not run | 840.90 GB (estimated) |  |
| turgut-1.1.0 | `n187_k137_d09.txt` | `1facc4aa5b974113` | 187 | 137 | 9 | 4 | not run | 961.99 GB (estimated) |  |
| turgut-1.1.0 | `n189_k139_d09.txt` | `9b3c0a1b49eb3301` | 189 | 139 | 9 | 4 | not run | 1012.47 GB (estimated) |  |
| turgut-1.1.0 | `n191_k141_d09.txt` | `6046bdd6392b562e` | 191 | 141 | 9 | 4 | not run | 1065.06 GB (estimated) |  |
| turgut-1.1.0 | `n194_k144_d09.txt` | `a0bbd4a4209c5002` | 194 | 144 | 9 | 4 | not run | 1147.99 GB (estimated) |  |
| turgut-1.1.0 | `n195_k145_d09.txt` | `5b0c232ddeef1cf0` | 195 | 145 | 9 | 4 | not run | 1176.76 GB (estimated) |  |
| turgut-1.1.0 | `n197_k147_d09.txt` | `c83c26f33441c7ab` | 197 | 147 | 9 | 4 | not run | 1236.01 GB (estimated) |  |
| turgut-1.1.0 | `n198_k148_d09.txt` | `c74936347cfa5b2c` | 198 | 148 | 9 | 4 | not run | 1266.52 GB (estimated) |  |
| turgut-1.1.0 | `n200_k150_d09.txt` | `97359c8c4b9f553c` | 200 | 150 | 9 | 4 | not run | 1329.33 GB (estimated) |  |
| turgut-1.1.0 | `n206_k155_d09.txt` | `bb46a22a2bccae5c` | 206 | 155 | 9 | 4 | not run | 1538.79 GB (estimated) |  |
| turgut-1.1.0 | `n210_k159_d09.txt` | `40f8757360cf5a04` | 210 | 159 | 9 | 4 | not run | 1688.23 GB (estimated) |  |
| turgut-1.1.0 | `n213_k162_d09.txt` | `684cfe9a03d2dc7f` | 213 | 162 | 9 | 4 | not run | 1807.73 GB (estimated) |  |
| turgut-1.1.0 | `n214_k163_d09.txt` | `52f4ff40d1d3a033` | 214 | 163 | 9 | 4 | not run | 1849.04 GB (estimated) |  |
| turgut-1.1.0 | `n216_k165_d09.txt` | `a091f5a56d8270f2` | 216 | 165 | 9 | 4 | not run | 1933.90 GB (estimated) |  |
| turgut-1.1.0 | `n217_k166_d09.txt` | `7cedd6e8e8a65e48` | 217 | 166 | 9 | 4 | not run | 1977.49 GB (estimated) |  |
| turgut-1.1.0 | `n219_k168_d09.txt` | `6985e0ffa42e81c8` | 219 | 168 | 9 | 4 | not run | 2067.01 GB (estimated) |  |
| turgut-1.1.0 | `n221_k170_d09.txt` | `9550a76f65f84a95` | 221 | 170 | 9 | 4 | not run | 2159.73 GB (estimated) |  |
| turgut-1.1.0 | `n223_k185_d07.txt` | `2ac8a56f127ba02f` | 223 | 185 | 7 | 3 | 1, same bytes as 1.0.0 | 13.01 GB | 2292.0 |
| turgut-1.1.0 | `n226_k174_d09.txt` | `c2a7ad624ececbf8` | 226 | 174 | 9 | 4 | not run | 2414.77 GB (estimated) |  |
| turgut-1.1.0 | `n230_k178_d09.txt` | `c927198abb91e96a` | 230 | 178 | 9 | 4 | not run | 2628.27 GB (estimated) |  |
| turgut-1.1.0 | `n231_k192_d07.txt` | `96275bc347983cbb` | 231 | 192 | 7 | 3 | 1, same bytes as 1.0.0 | 14.96 GB | 2659.7 |
| turgut-1.1.0 | `n233_k181_d09.txt` | `8f9c3dfb40fcbe8d` | 233 | 181 | 9 | 4 | not run | 2798.08 GB (estimated) |  |
| turgut-1.1.0 | `n233_k194_d07.txt` | `ae96eca318fb95da` | 233 | 194 | 7 | 3 | 1, same bytes as 1.0.0 | 15.46 GB | 2705.9 |
| turgut-1.1.0 | `n235_k183_d09.txt` | `2fe6e19b39fb15e6` | 235 | 183 | 9 | 4 | not run | 2916.08 GB (estimated) |  |
| turgut-1.1.0 | `n235_k196_d07.txt` | `47c4242ad6a63c5f` | 235 | 196 | 7 | 3 | 1, same bytes as 1.0.0 | 15.98 GB | 2781.5 |
| turgut-1.1.0 | `n236_k197_d07.txt` | `00ddccdf74465eaf` | 236 | 197 | 7 | 3 | 1, same bytes as 1.0.0 | 16.25 GB | 2805.8 |
| turgut-1.1.0 | `n238_k186_d09.txt` | `b78cd9745bb8fa59` | 238 | 186 | 9 | 4 | not run | 3100.48 GB (estimated) |  |
| turgut-1.1.0 | `n239_k200_d07.txt` | `b40b4828538baf77` | 239 | 200 | 7 | 3 | 1, same bytes as 1.0.0 | 17.06 GB | 2825.4 |
| turgut-1.1.0 | `n240_k188_d09.txt` | `714aa5af5d300088` | 240 | 188 | 9 | 4 | not run | 3228.51 GB (estimated) |  |
| turgut-1.1.0 | `n240_k201_d07.txt` | `33d031e8f541e2ff` | 240 | 201 | 7 | 3 | 1, same bytes as 1.0.0 | 17.34 GB | 2671.0 |
| turgut-1.1.0 | `n242_k203_d07.txt` | `0e114ae8826b197f` | 242 | 203 | 7 | 3 | 1, same bytes as 1.0.0 | 17.90 GB | 2821.1 |
| turgut-1.1.0 | `n243_k218_d05.txt` | `fa16f329e3d95941` | 243 | 218 | 5 | 2 | 1, same bytes as 1.0.0 | 71.7 MB | 18.7 |
| turgut-1.1.0 | `n244_k205_d07.txt` | `3ee4d332936afd21` | 244 | 205 | 7 | 3 | 1, same bytes as 1.0.0 | 18.48 GB | 2863.1 |
| turgut-1.1.0 | `n244_k219_d05.txt` | `b989c556a3c07d0d` | 244 | 219 | 5 | 2 | 1, same bytes as 1.0.0 | 72.5 MB | 18.2 |
| turgut-1.1.0 | `n246_k207_d07.txt` | `367f786979339707` | 246 | 207 | 7 | 3 | 1, same bytes as 1.0.0 | 19.07 GB | 2945.7 |
| turgut-1.1.0 | `n246_k221_d05.txt` | `b0c0e21fd470c2a9` | 246 | 221 | 5 | 2 | 1, same bytes as 1.0.0 | 74.3 MB | 17.4 |
| turgut-1.1.0 | `n248_k209_d07.txt` | `015c76612df7155f` | 248 | 209 | 7 | 3 | 1, same bytes as 1.0.0 | 19.68 GB | 3019.2 |
| turgut-1.1.0 | `n248_k223_d05.txt` | `f1f10e33ed89ce85` | 248 | 223 | 5 | 2 | 1, same bytes as 1.0.0 | 76.0 MB | 24.3 |
| turgut-1.1.0 | `n249_k196_d09.txt` | `9074e3b0f499e1ac` | 249 | 196 | 9 | 4 | not run | 3870.68 GB (estimated) |  |
| turgut-1.1.0 | `n250_k211_d07.txt` | `c99a673c53467913` | 250 | 211 | 7 | 3 | 1, same bytes as 1.0.0 | 20.30 GB | 3203.8 |
| turgut-1.1.0 | `n250_k225_d05.txt` | `1e3ab8bd40a9313b` | 250 | 225 | 5 | 2 | 1, same bytes as 1.0.0 | 77.8 MB | 17.0 |
| turgut-1.1.0 | `n251_k212_d07.txt` | `00a6e0c4fed4c617` | 251 | 212 | 7 | 3 | 1, same bytes as 1.0.0 | 20.61 GB | 3245.6 |
| turgut-1.1.0 | `n252_k199_d09.txt` | `6c44511220ee9385` | 252 | 199 | 9 | 4 | not run | 4101.61 GB (estimated) |  |
| turgut-1.1.0 | `n252_k227_d05.txt` | `685e4395b2bac4a4` | 252 | 227 | 5 | 2 | 1, same bytes as 1.0.0 | 79.6 MB | 19.2 |
| turgut-1.1.0 | `n253_k200_d09.txt` | `1e2684524e3dd450` | 253 | 200 | 9 | 4 | not run | 4180.98 GB (estimated) |  |
| turgut-1.1.0 | `n253_k214_d07.txt` | `1cfffdf6a492bed6` | 253 | 214 | 7 | 3 | 1, same bytes as 1.0.0 | 21.26 GB | 3390.1 |
| turgut-1.1.0 | `n253_k228_d05.txt` | `8fa94303ab23deb0` | 253 | 228 | 5 | 2 | 1, same bytes as 1.0.0 | 80.6 MB | 18.8 |
| turgut-1.1.0 | `n254_k201_d09.txt` | `b335b3e92a48bb87` | 254 | 201 | 9 | 4 | not run | 4261.58 GB (estimated) |  |
| turgut-1.1.0 | `n254_k215_d07.txt` | `eb55536ab01b217e` | 254 | 215 | 7 | 3 | 1, same bytes as 1.0.0 | 21.58 GB | 3444.2 |
| turgut-1.1.0 | `n254_k229_d05.txt` | `e2da9cd0188155d4` | 254 | 229 | 5 | 2 | 1, same bytes as 1.0.0 | 81.5 MB | 12.9 |
| turgut-1.1.0 | `n255_k216_d07.txt` | `33a2fb995f99b39e` | 255 | 216 | 7 | 3 | 1, same bytes as 1.0.0 | 21.91 GB | 3566.6 |
| volokitin | `q2_n140_k118_d5_stabilizer.txt` | `b65a8d9d4345e256` | 140 | 118 | 5 | 2 | 1 | 14.4 MB | 2.4 |
| volokitin | `q2_n155_k135_d5_stabilizer.txt` | `84e4bab76437a062` | 155 | 135 | 5 | 2 | 1 | 19.1 MB | 4.7 |
| volokitin | `q2_n161_k139_d5_stabilizer.txt` | `10a7eda2c7935209` | 161 | 139 | 5 | 2 | 1 | 21.5 MB | 4.5 |
| volokitin | `q2_n164_k144_d5_stabilizer.txt` | `2253cf293a51d2d0` | 164 | 144 | 5 | 2 | 1 | 22.5 MB | 6.4 |
| volokitin | `q2_n175_k153_d5_stabilizer.txt` | `a3d5bfe0d36e1634` | 175 | 153 | 5 | 2 | 1 | 27.4 MB | 7.8 |
| volokitin | `q2_n184_k162_d5_stabilizer.txt` | `3a77d2dfe732a124` | 184 | 162 | 5 | 2 | 1 | 31.6 MB | 9.1 |
| volokitin | `q2_n207_k185_d5_stabilizer.txt` | `980aa2e538f4844c` | 207 | 185 | 5 | 2 | 1 | 44.5 MB | 13.0 |
| volokitin | `q2_n210_k188_d5_stabilizer.txt` | `f36dc0d406d67ef7` | 210 | 188 | 5 | 2 | 1 | 46.4 MB | 14.3 |
| volokitin | `q2_n252_k228_d5_stabilizer.txt` | `65eb1b9cce0998c5` | 252 | 228 | 5 | 2 | 1 | 79.4 MB | 26.2 |

### The exact distance

The distance checker gives a lower bound. The upper bound needs one logical operator of weight `d`: a Pauli that commutes with every row and is not a product of rows. A second proved program, the witness checker (`Proven/Witness.lean`, 26,517 bytes), checks one.

```sh
cd lean/proven
lake build witness && .lake/build/bin/witness Distance/out/witness Distance/out/Witness.lean
lake env lean Distance/out/Witness.lean      # the kernel compiles the witness checker again and checks every byte
python3 Distance/symplectic.py Distance/codes/girard-n062-k033-d07.txt | python3 Distance/witness.py 7 | Distance/out/witness      # prints 1
```

A witness starts with the header and the qubit lines of the distance certificate, read by the same reader (`rowsOf`, `halfOf` in `Proven/Code.lean`). Then come three things, each a line of `n` letters of `I X Y Z`: `P`, the logical operator; `Q`, a Pauli that commutes with every row and not with `P`; and the rows themselves, one line each, in order. As it reads, the checker computes the syndromes of `P` and `Q` from the tables of the qubit lines, as the distance checker does, and needs them zero; keeps the letters of `P` and computes the product of `P` and `Q` letter by letter, which must be 1; needs the weight of `P` at most `2t + 1`; computes the syndrome of each row line, which must be zero; and puts the row lines together column by column, so that by the last one each column is compared with the table of its qubit. Then nothing more. It holds `n` up to 256 and `m` up to 62, so a syndrome fits one machine word, and `t` up to 255.

In `Proven/Logical.lean`, in core Lean: `InGroup rows` is the stabilizer group up to phases, every product of rows; `Logical rows p` is `p` commuting with every row and not in the group; `Valid rows` is rows that commute with one another; and `DistanceIs rows d` is a logical operator of weight `d` and none lighter. `logical_of_witness` is the upper bound: if `p` and `q` commute with every row and not with each other, `p` is not in the group, since every product of rows commutes with `q` (`group_commutes`, from `omega_mul`), so `p` is a logical operator. `lower_of_quiet` is the lower bound from `NoQuietPauli`, and `exact_of_both` puts them together.

- `witness_correct` (`Proven/Witness.lean`): every fair run of the compiled bytes prints `witness.run input`. It is `compile_correct` for this machine.
- `witness_pass` (`Proven/WitnessCorrect.lean`): `witness.run input = 1 → Valid (rowsOf input) ∧ ∃ p, Logical (rowsOf input) p ∧ p.weight ≤ 2 * halfOf input + 1`. As for the distance checker, an invariant over the byte loop ties every variable to the lines read so far. The row lines are tied to the rows by their columns: the bits of a column are the X or Z parts of the row lines, and a column equal to the table of its qubit has the same bits (`bit_colW`, `testBit_binary`).
- `exact_distance` (`Proven/Exact.lean`): `checker.run a = 1 → witness.run b = 1 → SameCode a b → Valid (rowsOf a) ∧ DistanceIs (rowsOf a) (2 * halfOf a + 1)`, where `SameCode a b` says every word of the first `qubits a + 1` lines of `b` is the word of `a`.
- `Distance/out/Witness.lean`, written by `witness`, holds all 26,517 bytes and `program_witnesses`, both theorems for those bytes. The kernel checks it in about 13 seconds.

`Distance/witness_refusals.json` has what Lean says to four broken copies of that certificate: a bit of the program flipped, a claim of weight at most `2t`, the claim for every input and not only those that print 1, and a missing proof. `Distance/witness_differential.json` has the witness checker against `witness_check.py`, which reads the rows and the Paulis letter by letter and shares nothing with it, and a brute force over all `4^n` Paulis, on 1,220 cases from 244 random codes of 2 to 7 qubits with commuting rows: the lightest logical operator, a logical operator with a random partner, a member of the group, random Paulis, and rows that may not commute. Every verdict is what `witness_check.py` says holds, and every 1 comes with commuting rows and a logical operator the brute force finds. Twelve broken witnesses of Girard's [[62,33,7]] code get 0, and so do 257 qubits, 63 rows and a half distance of 256.

`Distance/exact.py` takes every code of `records.json` with a verdict, once (a file of version 1.1.0 with the bytes of one of version 1.0.0 is that code), finds a `P` of weight `d` and its `Q` (`Distance/witness.py`, not trusted: random Paulis of weight `t` and `t + 1` on separate qubits, matched on their syndromes, and Gaussian elimination for `Q`), writes the witness and streams it into the witness checker. **All 156 print 1**, each with a `P` of weight exactly `d`, in under two seconds each for `d` of 5 and 7 and under nine for `d = 9`, so for each code the distance is exactly the one published: 89 of distance 5, 60 of distance 7 and 7 of distance 9. No code was left without a witness. `Distance/exact.json` keeps, for each, `P` and `Q`, the sha256 of the witness and of its header and qubit lines, the verdict, the seconds and the witness checker's sha256; `witness_check.py` agrees with every one. For the 89 codes with `t = 2` the distance certificate was written again: each has the sha256 in `records.json` and starts with the witness's header and qubit lines, byte for byte. For the 67 with `t` of 3 or 4 the certificates (up to 56.6 GB) were not written again; both they and the witnesses take those lines from `certify.columns` on the same rows.

Distcert ([arXiv 2612.45820](https://arxiv.org/abs/2612.45820), December 29, 2026, found on December 31) also certifies exact distances, for CSS codes and at far larger sizes: upper and lower bounds on 169 codes of up to 5,278 qubits, each upper bound with an explicit logical operator and each lower bound with a branch-and-bound certificate that a separate checker verifies. That checker is a program, not a formal proof; here the proof covers the machine code that runs.

### The field's last week

`Distance/week.py` recounts every qubit code published from December 24 to 31, 2026 with a claimed distance of at most 7, in three records, each fetched at a pinned commit and checked against the hashes it lists. Version 1.1.0 of Turgut's record, also of that week, is recounted by `recount.py` above.

- Wayde Lyle, [740 certified code improvements over codetables.de](https://aixiv.science/abs/aixiv.261230.000011) (aiXiv, December 30; [repository](https://github.com/waydelyle/qecc-nonbinary-codetables-740) at `3b377ab`, MIT, doi:10.5281/zenodo.25768142): the 20 over GF(2). The other 720 are over GF(3), GF(4) and GF(5), which this checker does not read.
- Lyle, [three codes of distance 7 on 252 to 255 qubits](https://github.com/waydelyle/qecc-stabilizer-records-255) (December 29, `6721230`, MIT).
- The Unitary Foundation's [QEC Challenge](https://github.com/unitaryfoundation/qldpc-challenge) leaderboard (`96c32be`, Apache 2.0): every code with a claimed distance of at most 7.

For each code with d from 3 to 7 on at most 256 qubits and rows it writes the certificate at `t = (d - 1) / 2` and streams it into the checker, hashing it. A 1 shows the pure distance is at least `2t + 1`: d when d is odd, d - 1 when it is even. For `t = 3` the certificate is written by `Distance/fast.c` (build it first: `cc -O2 -o Distance/out/fast Distance/fast.c` in `lean/proven`) (not trusted, byte for byte what `certify.py` writes on 60 random codes), which first lists every two Paulis that share a syndrome: if there are any the checker must print 0, and the certificate is not streamed.

The checker's 0 proves nothing, so every 0 goes to `collide`, which is not proved: it multiplies every two Paulis of weight at most `t` that share a syndrome. Each product has weight at most `2t` and commutes with every row. If every product is a product of the rows, the code is degenerate and no logical operator is lighter than `2t + 1`. If one is not, it is a logical operator lighter than the claimed d, and it goes to the proved witness checker (up to 62 rows), whose 1 makes the claim false. `python3 Distance/week.py --exact` then takes every pass with an odd d and at most 62 rows, the record's own logical operator of weight d where it gives one, and runs the witness checker at the same `t`, so that `exact_distance` makes the distance exactly d.

Of the 6,698 codes, 1,471 claim d of 1 or 2 and 1,687 have more than 256 qubits or rows, so the checker has nothing to show for them. Of the other 3,540:

- **3,186 print 1.** For all 1,151 with an odd d and at most 62 rows, the witness checker also printed 1, so the distance is exactly the claimed one: all 20 of Lyle's binary codes, his three of distance 7 ([[252,214,7]], [[253,215,7]] and [[255,219,7]], certificates of 20 to 22 GB each), and 1,128 of the leaderboard's. For 3,062 of the leaderboard's 3,163 passes, the board's own certificate, from a SAT solver, already called the distance exact; this is a second route, through a proved program.
- **354 are degenerate**, so the pure-distance checker cannot pass them: `collide` finds that every product of two Paulis with one syndrome is a product of rows, so nothing lighter than `2t + 1` is logical, by a program that is not proved.
- **No claim was refuted, within what was searched.** For the 2,126 codes checked with an odd claimed d, no logical operator lighter than d was found; for the 1,414 with an even d, none lighter than d - 1, so one of weight d - 1 is not ruled out. The other 3,158 were not searched. There is no failing certificate to show.

The certificates came to 675 GB, streamed into the checker and hashed, never stored. Each row names the sha256 of the checker that gave it, and `week.py` reuses a row only from that same checker. This run's rows did not record it as they were written; one checker gave them all, `3c21b10a…`, built at 00:50 UTC before the first row at 00:52 and not rebuilt, and its hash was added to them afterwards.

### What you still trust

- **The reader.** `lines`, `wordOf`, `decimal`, `bit`, `rowsOf` and `halfOf` in `Proven/Code.lean`, about 40 lines with their comments, are what Lean takes the file to mean. Read them.
- **That the rows are the code.** The theorem is about the rows in the file. Whether they are the stabilizer generators of a published code is a step outside Lean: whoever wrote the file, `rows_of` in `Distance/recount.py`, which reads the three formats in about 20 lines, and `certify.py`, which is short.
- **The definition of the distance.** `DistanceIs` in `Proven/Logical.lean`, the least weight of a Pauli that commutes with every row and is not a product of rows, up to phases, is the textbook definition, in about 15 lines. Read it. The lower bound is the pure distance: a degenerate code, with a stabilizer element of weight at most `2t`, cannot pass, even if its distance is `2t + 1`. Only odd distances can be shown, `2t + 1`.
- **That the witness and the certificate share their first lines.** `exact_distance` asks for `SameCode`. For `t = 2` the certificates were written again and compared; for `t = 3` both come from `certify.columns` on the same rows, and the certificates were not kept.
- **The number of logical qubits.** `k` comes from the file's name. Neither checker counts the rank of the rows.
- **The model and Lean's kernel**, as for the counts above.

## Who else does this

[LeanExe](https://github.com/exaspec/leanexe) compiles programs written in a subset of Lean, including programs that read standard input, with theorems down to the machine code on several targets. It is broader and older than this. [Verified room rates](https://github.com/LukeLamb/verified-room-rates) proves a hotel's price rules in the Rattle language, and [FormSpec](https://github.com/shiqimei/formspec) proves code against written requirements. What is different here is narrow: the input is a sentence about a table that a person can read, and the output is one Linux file with one theorem from its bytes to that sentence.

Rattle's own compiler was not used. Building it takes 32 GiB of memory and four to six hours on 12 cores, by its guide, and this was built on 4 cores and 15 GB. Only its processor and Linux model is.

<!-- site: group=Proofs order=42 -->
