# tock on somebody else's benchmark: plb2

[plb2](https://github.com/attractivechaos/plb2) is a benchmark of programming languages by attractivechaos. We did not write it. This
folder builds its programs unchanged, with the flags of its Makefiles, at commit `1181b3b83fea`, and puts tock beside them on three of its four tasks.

tock here is the experimental language of `bench/`, compiled through Rust. It is not the `.shi` language that the `tock` command compiles.

**In short: tock prints exactly what the suite's C prints on all three, and is slower than C, Rust, Go, Nim, Swift and Julia on every one of them.** On nqueen it is
behind every language that ran here.

<!-- made by run.mjs readme: do not edit -->

## The numbers, 2026-12-29

A draft: 3 runs on a cloud machine whose 4 processors were shared with other heavy work. The numbers will be taken again on a quiet machine.

Seconds for the whole process, the median of 3 runs. In brackets is the place among the languages that have the task. Smaller is better. "none" means that the suite has no such program, or that it was not built here.

| Language | nqueen | sudoku | bedcov | all three |
| --- | --- | --- | --- | --- |
| Nim | 5.07 (1) | 2.84 (1) | 2.03 (3) | 9.94 |
| Swift | 5.29 (3) | 2.92 (2) | 2.21 (5) | 10.42 |
| C, gcc | 5.95 (6) | 3.26 (3) | 1.82 (1) | 11.04 |
| Go | 6.10 (7) | 3.70 (5) | 2.04 (4) | 11.84 |
| Rust | 5.37 (4) | 4.82 (7) | 1.92 (2) | 12.12 |
| Julia | 5.38 (5) | 3.65 (4) | 3.09 (6) | 12.12 |
| Java | 5.16 (2) | 4.56 (6) | 6.23 (9) | 15.95 |
| JavaScript on Bun | 6.29 (9) | 6.40 (8) | 7.03 (10) | 19.72 |
| JavaScript on Node | 7.58 (10) | 7.35 (9) | 5.43 (8) | 20.36 |
| tock | 15.85 (12) | 8.59 (10) | 4.73 (7) | 29.17 |
| LuaJIT | 13.45 (11) | 13.43 (11) | 29.80 (11) | 56.68 |
| OCaml | 6.13 (8) | none | none | none |

Against the others, tock is here:

- **nqueen**: place 12 of 12, 2.66 times the time of C with gcc and 2.95 times that of Rust. No language here takes longer.
- **sudoku**: place 10 of 11, 2.63 times the time of C with gcc and 1.78 times that of Rust. It takes less time than LuaJIT.
- **bedcov**: place 7 of 11, 2.60 times the time of C with gcc and 2.47 times that of Rust. It takes less time than JavaScript on Node, Java, JavaScript on Bun and LuaJIT.

Every program prints what the suite's C prints, except Rust on bedcov and Nim on sudoku.

### The middle half of the runs, seconds

| Language | nqueen | sudoku | bedcov |
| --- | --- | --- | --- |
| Nim | 4.97 to 5.45 | 2.73 to 2.97 | 1.82 to 2.16 |
| Swift | 5.24 to 5.76 | 2.83 to 3.54 | 2.02 to 2.60 |
| C, gcc | 5.09 to 5.95 | 2.88 to 3.46 | 1.53 to 1.86 |
| Go | 5.69 to 6.11 | 3.66 to 3.92 | 1.99 to 2.45 |
| Rust | 4.61 to 5.63 | 4.11 to 5.07 | 1.64 to 1.94 |
| Julia | 5.16 to 5.64 | 3.60 to 4.01 | 2.78 to 3.16 |
| Java | 5.00 to 5.95 | 4.44 to 6.10 | 5.41 to 7.18 |
| JavaScript on Bun | 5.77 to 7.12 | 6.31 to 7.42 | 6.21 to 7.51 |
| JavaScript on Node | 7.46 to 8.02 | 6.66 to 7.97 | 5.39 to 6.78 |
| tock | 15.42 to 17.78 | 8.00 to 9.01 | 4.17 to 5.13 |
| LuaJIT | 12.54 to 14.27 | 12.25 to 15.11 | 29.74 to 34.84 |
| OCaml | 6.04 to 7.07 | none | none |

### Peak memory, MiB, the most of any run

| Language | nqueen | sudoku | bedcov |
| --- | --- | --- | --- |
| Nim | 2 | 2 | 158 |
| Swift | 9 | 9 | 84 |
| C, gcc | 2 | 2 | 62 |
| Go | 2 | 3 | 64 |
| Rust | 2 | 2 | 78 |
| Julia | 199 | 264 | 356 |
| Java | 40 | 51 | 494 |
| JavaScript on Bun | 23 | 30 | 352 |
| JavaScript on Node | 42 | 50 | 316 |
| tock | 3 | 47 | 81 |
| LuaJIT | 3 | 3 | 577 |
| OCaml | 3 | none | none |

### What ran

Intel(R) Xeon(R) Processor @ 2.30GHz, 4 processors, 16 GiB, kernel 6.18.44-fc-v5796.

| Language | Version | How it was built |
| --- | --- | --- |
| C, gcc | gcc (conda-forge gcc 16.2.0-10) 16.2.0 | `gcc/bin/gcc -O3 -fwrapv -flto -o PROGRAM` |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) | `rustc -C debuginfo=0 -C opt-level=3 -o PROGRAM` |
| Go | go version go1.27.5 linux/amd64 | `go build -o PROGRAM` |
| Nim | Nim Compiler Version 2.4.4 [Linux: amd64] | `nim/bin/nim c -d:release -d:lto --bound_checks:off --overflow_checks:off -d:nimEmulateOverflowChecks --nimcache:PROGRAM.cache -o:$OUT/PROGRAM` |
| OCaml | 5.5.2 | `ocaml/bin/ocamlopt -unsafe -o PROGRAM` |
| Swift | Swift version 6.4.4 (swift-6.4.4-RELEASE) | `swift/usr/bin/swiftc -Ounchecked -o PROGRAM` |
| Java | openjdk version "27.0.1.1" 2026-11-17 | `jdk/bin/javac -d PROGRAM.classes` |
| Julia | julia version 1.13.6 | not built before |
| JavaScript on Node | v22.24.0 | not built before |
| JavaScript on Bun | 1.5.0 | not built before |
| LuaJIT | LuaJIT 2.1.1795877850 -- Copyright (C) 2005-2026 Mike Pall. https://luajit.org/ | not built before |
| tock | g1b, compiler 92bdc8196421, through rustc 1.100.1 (20ddd0171 2026-11-25) | `rustc --edition=2024 -O -Awarnings -o PROGRAM main.rs` |

Not built here: C, clang (nqueen, sudoku and bedcov), Zig (nqueen), Mojo (nqueen). The reasons are in `results.json`.

<!-- end of what run.mjs made -->

## Run it

```
node bench/outside/plb2/run.mjs
```

It clones the suite into `build/`, builds everything whose compiler it finds (in `/opt/langs`, or else on the PATH), runs each program once to compare its
output, then times them in turns and writes `results.json` and the tables above. It needs git, Node 22, GNU time, rustc and gcc. `RUNS` sets how many
times each program runs, 10 unless told otherwise. `ONLY=c,rust,go,tock` takes only those languages.

## What was left out

- **matmul** multiplies matrices of fractions. This language has whole numbers only. A version with scaled whole numbers would be another task, so there is none.
- **A language whose program no longer builds** is named under the tables. The suite last changed in January 2025, and Zig and Mojo have changed their syntax since.
  The clang on the drafting machine lacks the plugin that `-flto` needs.
- **Python, Ruby, PHP, Perl and the like** were not run, to save time: CPython takes 43 to 160 seconds a task in the suite's
  own table. **C#, Dart, Crystal, D, V and Fortran** were not tried.

## The programs

Each tock program follows the suite's C step for step: the same search in nqueen, the same exact cover tables in sudoku, and in bedcov the same generator, radix sort,
implicit tree and stack. The language has no bit operations, which changes how some steps are written:

- **nqueen** keeps a set of columns as a number with two bits a column, so sets are joined by adding. It also keeps what is left of each row's set, where the C
  shifts the whole set again each time, because that shift would be a division.
- **sudoku** adds 128 to a count where the C sets bit 7.
- **bedcov** reads an xor from a table of bytes, and shifts by multiplying and dividing.

`main.rs` runs the generated program once and prints its answer. The language stops a run after 3,000,000 steps. These programs need billions, so `main.rs` passes a larger
limit. The steps are still counted. The time is that of the whole process, as the suite measures it.

No compiler is told to use newer instructions, tock's included. Java, Julia, JavaScript and LuaJIT compile while they run, for the processor they find.

## Why tock is slower, and what would close it

Each line was tried by editing the generated Rust or the runtime by hand in a scratch folder, on smaller sizes, 2026-12-29. The compiler here has none of it. Seconds of
processor time, the lowest of a few runs, on a busy machine.

| Taken out or changed | nqueen, 13 queens | sudoku, 40 rounds | bedcov, 300,000 |
|---|---|---|---|
| tock as it is | 0.261 | 1.079 | 0.465 |
| divide whole numbers as whole numbers | 0.175 | 1.035 | 0.321 |
| no counting of steps | 0.279 | 0.945 | 0.446 |
| no check that a place is inside its list | 0.263 | 0.950 | 0.431 |
| no check that a number stays exact | 0.269 | 0.980 | 0.461 |
| all four | 0.128 | 0.819 | 0.232 |
| C, gcc | 0.085 | 0.410 | 0.144 |

The first is worth doing: it changes no answer. The other three are promises of the language, so the way there is to prove more of them needless, not to drop them.
In sudoku most of the gap stays after all four. Its tables take 8 bytes an item where the C uses 1 or 2, which is the likely reason. That was not tested.

## Limits

- Three tasks, one machine. The suite's author says that programs in languages other than C may be less than their best.
- The tock programs were written by us, for this. Nobody outside has read them yet.
- Where a program of the suite prints something else than the C, it is named and still timed. The Rust bedcov makes one interval fewer in each array. The Nim sudoku leaves out the
  empty lines.
