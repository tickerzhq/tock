# tock on somebody else's benchmark: lang-bench

[lang-bench](https://github.com/zifter/lang-bench) sets languages the same tasks and times them. We did not write it: its tasks, its inputs, its
checks, its timing script and its programs in C++, Rust, Go and Blood are its author's (Apache-2.0). This folder adds one language to it, in the way
its `CONTRIBUTING.md` asks for, and changes nothing else. It runs at commit `4c17c99c48e1` of 2026-12-28.

tock here is the experimental language of `bench/`, compiled through Rust. It is not the `.tock` language that the `tock` command compiles.

**In short: tock loses three of the five tasks by a wide margin, and cannot do the largest size of a fourth.** Its programs give the right answer on
every public and hidden case. The causes we found are things the language or its compiler does not have yet. They are named and measured further down.

<!-- made by run.mjs readme: do not edit -->

## The numbers, 2026-12-29

A draft: 5 runs on a cloud machine whose 4 processors were shared with other heavy work. The spread is wide, and the numbers will be taken again on a quiet machine.

Milliseconds inside the algorithm, the median of 5 runs after 1 warm-up round. Smaller is better.

| Task | Size | C++ | Rust | Go | Blood | tock | tock against Rust | tock's place of 5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sieve | S (1000000) | 1.63 | 2.16 | 1.97 | 1.86 | 21.7 | 10.0 times | 5 |
| sieve | M (10000000) | 80.2 | 89.3 | 125 | 97.6 | 304 | 3.40 times | 5 |
| sieve | L (100000000) | 1828 | 1333 | 2172 | 2095 | 4093 | 3.07 times | 5 |
| base64 | S (1048576) | 0.52 | 0.60 | 0.79 | 0.70 | 21.6 | 36.0 times | 5 |
| base64 | M (16777216) | 17.3 | 22.6 | 34.7 | 26.2 | 249 | 11.0 times | 5 |
| base64 | L (67108864) | 75.8 | 105 | 91.9 | 121 | 878 | 8.36 times | 5 |
| binary-trees | S (14) | 69.5 | 73.8 | 214 | 31.7 | 68.1 | 0.92 times | 2 |
| binary-trees | M (17) | 675 | 512 | 1459 | 304 | 717 | 1.40 times | 4 |
| binary-trees | L (20) | 7172 | 6157 | 15348 | 3111 | did not finish | none | none |
| k-nucleotide | S (100000) | 76.4 | 90.2 | 81.8 | 45.3 | 75.8 | 0.84 times | 2 |
| k-nucleotide | M (1000000) | 1752 | 480 | 1015 | 453 | 1136 | 2.37 times | 4 |
| k-nucleotide | L (10000000) | 16030 | 11251 | 10954 | 8764 | 15966 | 1.42 times | 4 |
| chacha20 | S (1048576) | 1.59 | 3.79 | 9.20 | 1.75 | 237 | 62.5 times | 5 |
| chacha20 | M (8388608) | 22.5 | 30.1 | 50.5 | 26.3 | 1885 | 62.6 times | 5 |
| chacha20 | L (33554432) | 51.9 | 100 | 238 | 92.6 | 5819 | 58.1 times | 5 |

tock is last of the five on 9 of the 14 cells it finished, and did not finish 1 of 15. It is ahead of somebody on 5:

- binary-trees S: ahead of C++, Rust and Go (clear of the spread only for Go).
- binary-trees M: ahead of Go.
- k-nucleotide S: ahead of C++, Rust and Go (within the spread of the timings).
- k-nucleotide M: ahead of C++.
- k-nucleotide L: ahead of C++ (within the spread of the timings).

### The middle half of the runs, milliseconds

| Task | Size | C++ | Rust | Go | Blood | tock |
| --- | --- | --- | --- | --- | --- | --- |
| sieve | S | 1.61 to 2.34 | 2.15 to 2.17 | 1.88 to 2.06 | 1.86 to 1.93 | 16.6 to 26.6 |
| sieve | M | 59.2 to 99.7 | 58.9 to 95.2 | 82.1 to 136 | 80.7 to 105 | 244 to 455 |
| sieve | L | 1466 to 2550 | 1152 to 1767 | 1004 to 2222 | 1381 to 2349 | 3349 to 4900 |
| base64 | S | 0.50 to 0.57 | 0.60 to 0.65 | 0.79 to 0.81 | 0.68 to 0.72 | 16.4 to 28.2 |
| base64 | M | 16.7 to 21.8 | 15.0 to 33.9 | 34.3 to 49.6 | 25.5 to 50.1 | 235 to 276 |
| base64 | L | 51.6 to 99.3 | 104 to 116 | 80.0 to 127 | 80.7 to 127 | 689 to 910 |
| binary-trees | S | 64.4 to 107 | 70.1 to 86.8 | 169 to 261 | 29.2 to 59.9 | 62.5 to 73.9 |
| binary-trees | M | 615 to 690 | 485 to 534 | 1354 to 1587 | 267 to 350 | 643 to 766 |
| binary-trees | L | 6613 to 7648 | 6012 to 6941 | 13927 to 17801 | 3111 to 3769 | did not finish |
| k-nucleotide | S | 68.4 to 102 | 80.8 to 120 | 67.0 to 114 | 38.9 to 91.4 | 32.2 to 82.2 |
| k-nucleotide | M | 1287 to 1910 | 476 to 568 | 897 to 1323 | 373 to 573 | 612 to 1267 |
| k-nucleotide | L | 15927 to 19243 | 5429 to 11415 | 9435 to 12722 | 7478 to 9448 | 15837 to 16257 |
| chacha20 | S | 1.56 to 1.64 | 1.72 to 5.75 | 8.22 to 9.68 | 1.74 to 1.79 | 222 to 238 |
| chacha20 | M | 20.8 to 22.5 | 18.8 to 30.5 | 45.2 to 50.5 | 25.7 to 34.3 | 1637 to 1886 |
| chacha20 | L | 51.7 to 79.1 | 89.8 to 138 | 170 to 257 | 92.1 to 94.5 | 5013 to 6885 |

### Peak memory, MiB, the most of any run

| Task | Size | C++ | Rust | Go | Blood | tock |
| --- | --- | --- | --- | --- | --- | --- |
| sieve | S | 4.4 | 3.0 | 3.0 | 2.9 | 9.9 |
| sieve | M | 13 | 12 | 12 | 12 | 79 |
| sieve | L | 99 | 97 | 98 | 97 | 765 |
| base64 | S | 5.3 | 3.9 | 4.0 | 3.6 | 8.1 |
| base64 | M | 33 | 30 | 31 | 30 | 94 |
| base64 | L | 123 | 114 | 115 | 114 | 370 |
| binary-trees | S | 5.6 | 4.1 | 19 | 2.9 | 101 |
| binary-trees | M | 20 | 18 | 31 | 10 | 917 |
| binary-trees | L | 132 | 130 | 146 | 68 | stopped at 3074 |
| k-nucleotide | S | 10 | 8.5 | 13 | 12 | 17 |
| k-nucleotide | M | 61 | 103 | 125 | 96 | 128 |
| k-nucleotide | L | 563 | 612 | 722 | 789 | 1353 |
| chacha20 | S | 5.5 | 3.1 | 3.2 | 3.9 | 8.9 |
| chacha20 | M | 19 | 10 | 10 | 18 | 51 |
| chacha20 | L | 67 | 34 | 34 | 66 | 195 |

### The suite's own variants, which ran along, milliseconds

| Task | Program | S | M | L |
| --- | --- | --- | --- | --- |
| base64 | rust-unchecked | 0.65 | 36.5 | 113 |
| base64 | rust-indexed | 0.77 | 29.1 | 95.1 |
| k-nucleotide | blood-securemap | 35.1 | 488 | 12810 |

### Lines of the algorithm, as the suite counts them

| Task | C++ | Rust | Go | Blood | tock |
| --- | --- | --- | --- | --- | --- |
| sieve | 15 | 15 | 18 | 23 | 21 |
| base64 | 26 | 26 | 28 | 31 | 16 |
| binary-trees | 32 | 28 | 29 | 43 | 24 |
| k-nucleotide | 21 | 16 | 29 | 31 | 21 |
| chacha20 | 32 | 46 | 45 | 51 | 123 |

### What ran

Intel(R) Xeon(R) Processor @ 2.30GHz, 4 processors, 16 GiB, Ubuntu 24.04.5 LTS, kernel 6.18.44-fc-v5796.

| Language | Version | How it was built | Cases passed: sieve, base64, binary-trees, k-nucleotide, chacha20 |
| --- | --- | --- | --- |
| C++ | clang version 23.1.7 (https://github.com/conda-forge/clangdev-feedstock cd9c8ad0adf2df63cc4dc1af6b42442fb303bcb6) | `tools/cxx -std=c++20 -O3 -march=x86-64-v3 -o .cache/build/01-sieve/cpp/main 01-sieve/cpp/solution/main.cpp` | 11/11, 15/15, 7/7, 8/8, 10/10 |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) | `rustc --edition 2024 -C opt-level=3 -C codegen-units=1 -C panic=abort -C target-cpu=x86-64-v3 -o .cache/build/01-sieve/rust/main 01-sieve/rust/solution/main.rs` | 11/11, 15/15, 7/7, 8/8, 10/10 |
| Go | go version go1.27.5 linux/amd64 | `go build -trimpath -o .cache/build/01-sieve/go/main 01-sieve/go/solution/main.go` | 11/11, 15/15, 7/7, 8/8, 10/10 |
| Blood | blood 0.0.25 (store vintage #e480e909) source 427981f4d5a5 | `tools/blood-build.sh 01-sieve/blood/solution .cache/build/01-sieve/blood/main` | 11/11, 15/15, 7/7, 8/8, 10/10 |
| tock | tock g1b, compiler 92bdc8196421, through rustc 1.100.1 (20ddd0171 2026-11-25) | `node run.mjs build 01-sieve/tock/solution/main.tock .cache/build/01-sieve/tock/main -C target-cpu=x86-64-v3` | 11/11, 15/15, 7/7, 8/8, 10/10 |

The tock line calls the compiler, which then calls `rustc --edition=2024 -O -Awarnings -Ctarget-cpu=x86-64-v3` on the Rust it wrote. Not the version the suite pins: C++ (pinned 23.1.8).

<!-- end of what run.mjs made -->

## Run it

```
node bench/outside/lang-bench/run.mjs
```

It clones the suite at the commit above into `build/`, adds tock, checks every program against the suite's public and hidden cases, times them with
the suite's own `tools/harness.py`, and writes `results.json` and the tables above. It needs git, Node 22, python3, GNU time, and the compilers on the
PATH. On a clean x86-64 Linux machine the suite installs the versions it pins:

```
git clone https://github.com/zifter/lang-bench && cd lang-bench && git checkout 4c17c99c48e1ac55ef0da0af723e304c2e523f18
sudo tools/install-toolchains.sh /opt/lang-bench && . /opt/lang-bench/env.sh
```

Blood comes from the suite's `tools/install-blood.sh`, which the script calls if `LANG_BENCH_BLOOD` is not set. It takes 0.6 GB. `RUNS` and `WARMUP` set
the rounds. They are 20 and 10 unless told otherwise, which is what the suite uses.

## What was left out

- **05-nbody** works with fractions. This language has whole numbers only, so there is no tock program for it.
- **07-inflate** is not part of the suite's own comparison of languages. It checks a claim about one zlib.
- **Python and Rattle** are in the suite and were not run here. Python was left out to save time, and Rattle has to be built from source.
- **binary-trees at L** is in the table as not finished. The suite's harness writes no results at all if a single run fails, so tock is not given that
  size there. The script runs it by itself and keeps what happened.

## How the timing works, and what tock's mains do

Every program starts as a new process, reads its input, and reports the time around the call of its algorithm: no reading, no parsing, no printing. The
harness shuffles all jobs in every round and compares every output.

The language cannot read files, so each task has a small Rust main, as the generated program is Rust. `front.rs` is shared by the five. They do
what the suite's Rust mains do: read the file, parse a number or split off a header, start the clock, call, stop the clock, print. In k-nucleotide the
main works out the percentages, outside the clock, as the other mains do. Three things are different, and here they are:

- **Bytes go in as a text and come out as a text**, one letter a byte. Nothing is copied on the way in: the text points at the bytes of the file.
- **The step limit is raised.** The language stops a run after 3,000,000 steps. These programs need billions, so the mains pass a larger limit, and the compiler is told.
  The steps are still counted, inside the clock.
- **Memory comes back only at some places.** What a call made is given back when the call answers a number, true, false or null and nothing it made can still be reached. All else stays until the
  program ends, and a program stops at 3 GB. That is how the language runs everywhere, not a setting for this.

The programs are written to be read, as the suite asks. They use the same algorithm as the others, with these differences:

- **sieve** marks `true` in a list, like the others. The compiler keeps such a list at a byte an item, as theirs are.
- **base64** looks letters up in a table of 256, like the others, and joins its output from pieces of three letters.
- **chacha20** has no bit operations to use. The xor of two bytes is read from a table of 65,536, which is made inside the clock. A word of 32 bits is
  held as two halves of 16, because the compiler divided numbers of 2,147,483,648 and up slowly when this was written. A plain version with whole words took about twice as long then.

All languages may use the instructions of x86-64-v3, as the suite sets it. tock gets the same: that is the one change to its compiler's usual flags.

## What was slow, and what changed

The suite was first run with the compiler as it was, on 2026-12-29. Each change below was then made by hand to the Rust that the compiler wrote, or to the runtime under it, in a
scratch folder, to see what it would give. **All but the xor and the single search of the map are in the compiler now**, and in the tables above. The times here are from those trials, the lowest of a few
runs on a busy machine: read them as sizes, not as results. "Rust" is the suite's Rust program in the same minutes.

| Change | Task | Before | After | Rust |
|---|---|---|---|---|
| Give memory back after an expression that answers a number and keeps nothing it made | binary-trees M | 815 ms, 916 MiB | 288 ms, 18 MiB | 634 ms, 18 MiB |
| the same | binary-trees L | did not finish | 4.2 s, 130 MiB | 7.7 s, 130 MiB |
| Lists of true and false at one byte an item instead of eight | sieve M | 216 ms, 78 MiB | 51 ms, 11 MiB | 39 ms, 11 MiB |
| Divide whole numbers as whole numbers. From 2,147,483,648 up they are now divided as fractions and rounded down | chacha20 S | 133 ms | 71 ms | 1.6 ms |
| the same, for the plain version with whole words | chacha20 S | 276 ms | 61 ms | 1.6 ms |
| the same, and a built-in xor in place of the table | chacha20 S | 276 ms | 17 ms | 1.6 ms |
| `ord` and `chr` written in place, not called through the table of built-ins | base64 M | 152 ms | 116 ms | 11 ms |
| the same, and the division above | base64 M | 152 ms | 92 ms | 11 ms |
| `m[k] = (m[k] ?? 0) + 1` with one search of the map instead of two | k-nucleotide M | 513 ms | 436 ms | 380 ms |

The division gives the same answers for every pair of numbers the language can hold.
What is left on base64 and chacha20 is that the others work on arrays of bytes and 32-bit words, several at a time, and this
language has no such thing.

## Limits

- Five tasks, one machine, one set of programs. The suite's own README says it well: these are comparisons of particular programs, not verdicts on
  languages.
- The tock programs were written by us, for this. The others were written by the suite's author. Nobody outside has read ours yet.
- Blood is version 0.0.25 here, because the suite pins it. Newer ones exist.
