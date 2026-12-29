# tock on somebody else's benchmark: plb2

[plb2](https://github.com/attractivechaos/plb2) is a benchmark of programming languages by attractivechaos. We did not write it. This
folder builds its programs unchanged, with the flags of its Makefiles, at commit `1181b3b83fea`, and puts tock beside them on three of its four tasks.

tock here is the experimental language of `bench/`, compiled through Rust. It is not the `.tock` language that the `tock` command compiles.

**In short: tock prints exactly what the suite's C prints on all three, and is slower than C, Rust, Go, Nim, Swift and Julia on every one of them.** Over the three
together it takes less time than JavaScript and LuaJIT.

<!-- made by run.mjs readme: do not edit -->

## The numbers, 2026-12-29

Seconds for the whole process, the median of 10 runs. In brackets is the place among the languages that have the task. Smaller is better. "none" means that the suite has no such program, or that it was not built here.

| Language | nqueen | sudoku | bedcov | all three |
| --- | --- | --- | --- | --- |
| C, gcc | 3.20 (3) | 1.82 (2) | 0.87 (1) | 5.90 |
| Nim | 3.34 (4) | 1.71 (1) | 1.03 (3) | 6.07 |
| Swift | 3.34 (6) | 1.91 (3) | 1.22 (5) | 6.48 |
| Rust | 3.06 (1) | 2.52 (6) | 1.01 (2) | 6.59 |
| Go | 3.43 (7) | 2.40 (5) | 1.21 (4) | 7.03 |
| Julia | 3.07 (2) | 2.38 (4) | 1.59 (6) | 7.04 |
| Java | 3.34 (5) | 2.61 (7) | 2.36 (8) | 8.31 |
| tock | 5.11 (11) | 3.59 (8) | 1.82 (7) | 10.52 |
| JavaScript on Bun | 3.85 (8) | 4.06 (9) | 3.05 (9) | 10.96 |
| JavaScript on Node | 4.96 (10) | 4.77 (10) | 3.43 (10) | 13.16 |
| LuaJIT | 7.73 (12) | 7.36 (11) | 18.75 (11) | 33.84 |
| OCaml | 4.17 (9) | none | none | none |

Against the others, tock is here:

- **nqueen**: place 11 of 12, 1.59 times the time of C with gcc and 1.67 times that of Rust. It takes less time than LuaJIT.
- **sudoku**: place 8 of 11, 1.97 times the time of C with gcc and 1.43 times that of Rust. It takes less time than JavaScript on Bun, JavaScript on Node and LuaJIT.
- **bedcov**: place 7 of 11, 2.10 times the time of C with gcc and 1.81 times that of Rust. It takes less time than Java, JavaScript on Bun, JavaScript on Node and LuaJIT.

Every program prints what the suite's C prints, except Rust on bedcov and Nim on sudoku.

### The middle half of the runs, seconds

| Language | nqueen | sudoku | bedcov |
| --- | --- | --- | --- |
| C, gcc | 3.17 to 3.23 | 1.78 to 1.84 | 0.85 to 0.90 |
| Nim | 3.26 to 3.35 | 1.69 to 1.72 | 1.01 to 1.04 |
| Swift | 3.28 to 3.35 | 1.87 to 1.93 | 1.19 to 1.25 |
| Rust | 3.02 to 3.10 | 2.46 to 2.53 | 0.99 to 1.04 |
| Go | 3.33 to 3.44 | 2.36 to 2.41 | 1.17 to 1.31 |
| Julia | 3.04 to 3.10 | 2.35 to 2.39 | 1.54 to 1.61 |
| Java | 3.12 to 3.42 | 2.56 to 2.64 | 2.24 to 2.51 |
| tock | 5.06 to 5.13 | 3.56 to 3.63 | 1.74 to 1.94 |
| JavaScript on Bun | 3.80 to 3.89 | 3.98 to 4.12 | 2.94 to 3.33 |
| JavaScript on Node | 4.85 to 5.01 | 4.72 to 4.83 | 3.38 to 3.76 |
| LuaJIT | 7.61 to 7.81 | 7.22 to 7.44 | 18.34 to 18.99 |
| OCaml | 4.10 to 4.19 | none | none |

### Peak memory, MiB, the most of any run

| Language | nqueen | sudoku | bedcov |
| --- | --- | --- | --- |
| C, gcc | 2 | 2 | 62 |
| Nim | 2 | 2 | 158 |
| Swift | 9 | 9 | 84 |
| Rust | 2 | 2 | 78 |
| Go | 2 | 2 | 64 |
| Julia | 200 | 264 | 352 |
| Java | 41 | 52 | 1184 |
| tock | 3 | 46 | 159 |
| JavaScript on Bun | 22 | 30 | 336 |
| JavaScript on Node | 42 | 52 | 314 |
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
| tock | g1b, compiler 559f82f27df3, through rustc 1.100.1 (20ddd0171 2026-11-25) | `rustc --edition=2024 -O -Awarnings -o PROGRAM main.rs` |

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
