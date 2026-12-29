# tock on somebody else's benchmark: plb2

[plb2](https://github.com/attractivechaos/plb2) is a benchmark of programming languages by attractivechaos. We did not write it. This
folder builds its programs unchanged, with the flags of its Makefiles, at commit `1181b3b83fea`, and puts tock beside them on three of its four tasks.

tock here is the experimental language of `bench/`, compiled through Rust. It is not the `.shi` language that the `tock` command compiles.

**In short: tock prints exactly what the suite's C prints on all three, and is slower than C, Rust, Go, Nim, Swift and Julia on every one of them.** Over the three
together it takes less time than JavaScript and LuaJIT.

<!-- made by run.mjs readme: do not edit -->

## The numbers, 2026-12-29

A cloud machine with 4 processors, quiet while this ran.

Seconds for the whole process, the median of 10 runs. In brackets is the place among the languages that have the task. Smaller is better. "none" means that the suite has no such program, or that it was not built here.

| Language | nqueen | sudoku | bedcov | all three |
| --- | --- | --- | --- | --- |
| C, gcc | 3.23 (3) | 1.83 (2) | 0.89 (1) | 5.96 |
| Nim | 3.35 (4) | 1.72 (1) | 1.03 (3) | 6.09 |
| Swift | 3.37 (5) | 1.93 (3) | 1.22 (5) | 6.53 |
| Rust | 3.10 (2) | 2.54 (6) | 1.03 (2) | 6.67 |
| Go | 3.43 (7) | 2.41 (5) | 1.20 (4) | 7.04 |
| Julia | 3.09 (1) | 2.39 (4) | 1.58 (6) | 7.05 |
| Java | 3.39 (6) | 2.64 (7) | 2.25 (8) | 8.28 |
| tock | 5.28 (11) | 3.63 (8) | 1.90 (7) | 10.82 |
| JavaScript on Bun | 3.89 (8) | 4.10 (9) | 3.15 (9) | 11.14 |
| JavaScript on Node | 4.99 (10) | 4.84 (10) | 3.46 (10) | 13.29 |
| LuaJIT | 7.86 (12) | 7.46 (11) | 18.34 (11) | 33.65 |
| OCaml | 4.19 (9) | none | none | none |

Against the others, tock is here:

- **nqueen**: place 11 of 12, 1.64 times the time of C with gcc and 1.70 times that of Rust. It takes less time than LuaJIT.
- **sudoku**: place 8 of 11, 1.98 times the time of C with gcc and 1.43 times that of Rust. It takes less time than JavaScript on Bun, JavaScript on Node and LuaJIT.
- **bedcov**: place 7 of 11, 2.12 times the time of C with gcc and 1.85 times that of Rust. It takes less time than Java, JavaScript on Bun, JavaScript on Node and LuaJIT.

Every program prints what the suite's C prints, except Rust on bedcov and Nim on sudoku.

### The middle half of the runs, seconds

| Language | nqueen | sudoku | bedcov |
| --- | --- | --- | --- |
| C, gcc | 3.23 to 3.23 | 1.83 to 1.84 | 0.88 to 0.90 |
| Nim | 3.34 to 3.35 | 1.72 to 1.73 | 1.02 to 1.04 |
| Swift | 3.37 to 3.38 | 1.93 to 1.94 | 1.21 to 1.24 |
| Rust | 3.10 to 3.11 | 2.53 to 2.55 | 1.00 to 1.08 |
| Go | 3.42 to 3.45 | 2.40 to 2.48 | 1.17 to 1.22 |
| Julia | 3.09 to 3.10 | 2.38 to 2.40 | 1.57 to 1.60 |
| Java | 3.20 to 3.43 | 2.61 to 2.65 | 2.19 to 2.39 |
| tock | 5.28 to 5.29 | 3.63 to 3.64 | 1.72 to 1.94 |
| JavaScript on Bun | 3.89 to 3.91 | 4.09 to 4.11 | 3.05 to 3.27 |
| JavaScript on Node | 4.99 to 5.01 | 4.82 to 4.84 | 3.38 to 3.61 |
| LuaJIT | 7.83 to 7.88 | 7.42 to 7.48 | 18.02 to 19.63 |
| OCaml | 4.18 to 4.20 | none | none |

### Peak memory, MiB, the most of any run

| Language | nqueen | sudoku | bedcov |
| --- | --- | --- | --- |
| C, gcc | 2 | 2 | 62 |
| Nim | 2 | 2 | 158 |
| Swift | 9 | 9 | 84 |
| Rust | 2 | 2 | 78 |
| Go | 2 | 2 | 64 |
| Julia | 200 | 264 | 352 |
| Java | 41 | 52 | 1181 |
| tock | 3 | 47 | 159 |
| JavaScript on Bun | 22 | 30 | 366 |
| JavaScript on Node | 42 | 51 | 313 |
| LuaJIT | 3 | 4 | 577 |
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
| tock | g1b, compiler f2f6c61f33ba, through rustc 1.100.1 (20ddd0171 2026-11-25) | `rustc --edition=2024 -O -Awarnings -o PROGRAM main.rs` |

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
limit, and the compiler is told, since what it proves about the size of numbers depends on it. The steps are still counted. The time is that of the whole process, as the suite measures it.

No compiler is told to use newer instructions, tock's included. Java, Julia, JavaScript and LuaJIT compile while they run, for the processor they find.

## Why tock is slower

The suite was run twice on 2026-12-29. Before the second run, which is the one in the tables above, each line below was tried by editing the generated Rust or the runtime by hand in a
scratch folder, on smaller sizes. Seconds of processor time, the lowest of a few runs, on a busy machine: read them as sizes, not as results.

| Taken out or changed | nqueen, 13 queens | sudoku, 40 rounds | bedcov, 300,000 |
|---|---|---|---|
| tock as it was then | 0.261 | 1.079 | 0.465 |
| divide whole numbers as whole numbers | 0.175 | 1.035 | 0.321 |
| no counting of steps | 0.279 | 0.945 | 0.446 |
| no check that a place is inside its list | 0.263 | 0.950 | 0.431 |
| no check that a number stays exact | 0.269 | 0.980 | 0.461 |
| all four | 0.128 | 0.819 | 0.232 |
| C, gcc | 0.085 | 0.410 | 0.144 |

The first is in the compiler now: it changes no answer. The other three are promises of the language, so none was dropped. The compiler proves more of the checks needless instead,
with the rules in [`lean/Ranges.lean`](../../../lean/Ranges.lean), and leaves those out. Steps are still counted everywhere, and a place it cannot prove is still checked.
In sudoku most of the gap stayed after all four. Its tables take 8 bytes an item where the C uses 1 or 2, which is the likely reason. That was not tested.

## Limits

- Three tasks, one machine. The suite's author says that programs in languages other than C may be less than their best.
- The tock programs were written by us, for this. Nobody outside has read them yet.
- Where a program of the suite prints something else than the C, it is named and still timed. The Rust bedcov makes one interval fewer in each array. The Nim sudoku leaves out the
  empty lines.
