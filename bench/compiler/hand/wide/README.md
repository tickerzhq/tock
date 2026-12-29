# The same algorithm, by hand, in every language that would install

[The five language run](../README.md) sets tock beside Rust, Blood, Go and TypeScript, on time alone. This one takes the same 14 tasks and the same
algorithms to the other languages people use, and measures more than time: how soon a program starts, how much memory it takes, how long it takes to build,
how much has to be shipped, how long it is to write, and what the language does about four common mistakes.

tock here is the experimental language of `bench/`, compiled through Rust. It is not the `.shi` language that the `tock` command compiles.
Its numbers here are not to be mixed with those of the five language run: that one has its own harness and its own timing.

<!-- made by wide.mjs readme: do not edit -->

## The numbers, 2026-12-29

23 languages, 14 tasks, 322 programs, 20585 answers checked. In brackets is the place in the column, where 1 is the best. Smaller is better everywhere.

| Language | Run, microseconds | Start, ms | Memory, MB | Build, ms | Program | With its runtime | Tokens | Lines |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| C | 0.078 (1) | 1.1 (3) | 1.8 (3) | 103 (1) | 15 KB (11) | 15 KB (1) | 8197 (23) | 672 (22) |
| Zig | 0.080 (2) | 0.6 (2) | 0.83 (2) | 13530 (16) | 536 KB (19) | 536 KB (6) | 6080 (22) | 494 (16) |
| tock | 0.095 (3) | 0.3 (1) | 0.10 (1) | 190 (4) | 60 KB (14) | 60 KB (2) | 3502 (3) | 436 (14) |
| Blood | 0.105 (4) | 1.7 (10) | 2.0 (4) | 378 (7) | 217 KB (17) | 217 KB (4) | 5192 (21) | 648 (21) |
| C++ | 0.113 (5) | 1.7 (9) | 4.0 (10) | 1399 (12) | 23 KB (12) | 2.7 MB (11) | 4770 (17) | 464 (15) |
| Rust | 0.121 (6) | 1.3 (6) | 2.2 (7) | 289 (5) | 359 KB (18) | 359 KB (5) | 4982 (19) | 643 (20) |
| Java | 0.147 (7) | 31.8 (20) | 40.2 (19) | 551 (9) | 6 KB (8) | 52 MB (15) | 4869 (18) | 504 (17) |
| Julia | 0.154 (8) | 359.0 (23) | 233.8 (23) | none | 2 KB (5) | 1003 MB (23) | 3942 (4) | 555 (19) |
| Kotlin | 0.156 (9) | 50.2 (21) | 44.5 (20) | 3325 (15) | 9 KB (9) | 54 MB (16) | 4248 (9) | 414 (9) |
| C# | 0.168 (10) | 19.3 (17) | 23.8 (18) | 1885 (14) | 44 KB (13) | 80 MB (19) | 4383 (12) | 431 (12) |
| Nim | 0.191 (11) | 1.2 (5) | 2.1 (6) | 1801 (13) | 95 KB (16) | 95 KB (3) | 4079 (7) | 429 (10) |
| Go | 0.209 (12) | 1.2 (4) | 2.1 (5) | 119 (2) | 1.4 MB (21) | 1.4 MB (8) | 4670 (15) | 733 (23) |
| Mojo | 0.213 (13) | 7.6 (15) | 11.2 (14) | 808 (10) | 66 KB (15) | 8.5 MB (12) | 4733 (16) | 551 (18) |
| OCaml | 0.234 (14) | 1.6 (7) | 3.7 (9) | 136 (3) | 1.5 MB (22) | 1.5 MB (9) | 4387 (13) | 373 (5) |
| TypeScript on Node | 0.330 (15) | 24.7 (19) | 48.0 (21) | none | 2 KB (3) | 147 MB (21) | 4073 (5) | 402 (6) |
| Swift | 0.359 (16) | 2.0 (12) | 8.4 (12) | 1360 (11) | 6.8 MB (23) | 9.2 MB (13) | 4219 (8) | 412 (8) |
| Haskell | 0.431 (17) | 1.7 (11) | 4.3 (11) | 532 (8) | 1.2 MB (20) | 1.7 MB (10) | 4556 (14) | 360 (3) |
| Lua on LuaJIT | 0.501 (18) | 1.7 (8) | 2.6 (8) | none | 3 KB (7) | 581 KB (7) | 4282 (10) | 433 (13) |
| PHP | 0.515 (19) | 6.3 (14) | 14.0 (16) | none | 3 KB (6) | 47 MB (14) | 4352 (11) | 429 (10) |
| Elixir | 0.555 (20) | 128.7 (22) | 53.0 (22) | 321 (6) | 10 KB (10) | 75 MB (17) | 5010 (20) | 323 (2) |
| JavaScript on Bun | 0.601 (21) | 5.5 (13) | 17.2 (17) | none | 2 KB (3) | 152 MB (22) | 4073 (5) | 402 (6) |
| Ruby | 1.572 (22) | 24.4 (18) | 13.8 (15) | none | 2 KB (1) | 102 MB (20) | 3046 (2) | 368 (4) |
| Python | 1.854 (23) | 10.9 (16) | 10.0 (13) | none | 2 KB (2) | 77 MB (18) | 2731 (1) | 306 (1) |

### Where tock stands

- **Run time: 3 of 23.** Ahead of it: C and Zig. No language beats it on 3 of the 14 tasks: parking, auction and budget.
- **Start: 1 of 23.** No language is ahead of it. No language beats it on 14 of the 14 tasks: parking, auction, bowling, batches, seats, triage, mastermind, knight, chat, deck, relay, budget, coins and loan.
- **Memory: 1 of 23.** No language is ahead of it. No language beats it on 14 of the 14 tasks: parking, auction, bowling, batches, seats, triage, mastermind, knight, chat, deck, relay, budget, coins and loan.
- **Build time: 4 of 16.** Ahead of it: C, Go and OCaml. On every task some language beats it.
- **Size of the program: 14 of 23.** Ahead of it: Ruby, Python, TypeScript on Node, JavaScript on Bun, Julia, PHP, Lua on LuaJIT, Java, Kotlin, Elixir, C, C++ and C#. On every task some language beats it.
- **Size with the runtime it needs: 2 of 23.** Ahead of it: C. On every task some language beats it.
- **Length in tokens: 3 of 23.** Ahead of it: Python and Ruby. On every task some language beats it.
- **Length in lines: 14 of 23.** Ahead of it: Python, Elixir, Haskell, Ruby, OCaml, TypeScript on Node, JavaScript on Bun, Swift, Kotlin, Nim, PHP, C# and Lua on LuaJIT. On every task some language beats it.

Its worst tasks by run time: mastermind (place 10, 2.3 times the time of C++), bowling (place 3, 1.8 times the time of C) and triage (place 4, 1.6 times the time of Zig).

### Run time of each task, microseconds an input

| Language | parking | auction | bowling | batches | seats | triage | mastermind | knight | chat | deck | relay | budget | coins | loan |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| C | 0.054 | 0.065 | 0.022 | 0.044 | 0.065 | 0.052 | 0.302 | 0.086 | 0.106 | 0.059 | 0.265 | 0.153 | 0.084 | 0.054 |
| Zig | 0.065 | 0.072 | 0.022 | 0.041 | 0.066 | 0.049 | 0.289 | 0.115 | 0.058 | 0.083 | 0.282 | 0.159 | 0.102 | 0.043 |
| tock | 0.045 | 0.059 | 0.038 | 0.042 | 0.081 | 0.078 | 0.582 | 0.131 | 0.087 | 0.088 | 0.330 | 0.140 | 0.104 | 0.063 |
| Blood | 0.069 | 0.133 | 0.043 | 0.033 | 0.076 | 0.063 | 0.274 | 0.157 | 0.107 | 0.091 | 0.436 | 0.296 | 0.087 | 0.064 |
| C++ | 0.075 | 0.117 | 0.075 | 0.049 | 0.087 | 0.088 | 0.249 | 0.186 | 0.099 | 0.096 | 0.360 | 0.253 | 0.104 | 0.055 |
| Rust | 0.050 | 0.169 | 0.055 | 0.037 | 0.087 | 0.088 | 0.280 | 0.182 | 0.120 | 0.093 | 0.623 | 0.366 | 0.107 | 0.081 |
| Java | 0.134 | 0.086 | 0.046 | 0.134 | 0.110 | 0.081 | 0.581 | 0.367 | 0.227 | 0.080 | 0.419 | 0.368 | 0.105 | 0.055 |
| Julia | 0.126 | 0.125 | 0.058 | 0.089 | 0.121 | 0.099 | 0.656 | 0.140 | 0.142 | 0.139 | 0.588 | 0.410 | 0.153 | 0.066 |
| Kotlin | 0.111 | 0.100 | 0.044 | 0.135 | 0.113 | 0.085 | 0.579 | 0.327 | 0.221 | 0.198 | 0.424 | 0.396 | 0.106 | 0.057 |
| C# | 0.219 | 0.113 | 0.080 | 0.092 | 0.131 | 0.116 | 1.411 | 0.188 | 0.166 | 0.148 | 0.357 | 0.318 | 0.109 | 0.063 |
| Nim | 0.101 | 0.215 | 0.061 | 0.049 | 0.270 | 0.248 | 0.456 | 0.170 | 0.218 | 0.174 | 0.564 | 0.536 | 0.218 | 0.100 |
| Go | 0.147 | 0.125 | 0.105 | 0.067 | 0.312 | 0.144 | 0.757 | 0.301 | 0.284 | 0.156 | 0.723 | 0.367 | 0.195 | 0.103 |
| Mojo | 0.150 | 0.188 | 0.124 | 0.093 | 0.169 | 0.155 | 0.352 | 0.333 | 0.195 | 0.240 | 0.638 | 0.440 | 0.272 | 0.110 |
| OCaml | 0.155 | 0.237 | 0.049 | 0.108 | 0.118 | 0.126 | 2.278 | 0.292 | 0.118 | 0.182 | 1.227 | 0.895 | 0.176 | 0.180 |
| TypeScript on Node | 0.160 | 0.279 | 0.071 | 0.098 | 0.299 | 0.163 | 3.429 | 0.737 | 0.172 | 0.433 | 1.140 | 0.629 | 0.398 | 0.221 |
| Swift | 0.193 | 0.422 | 0.129 | 0.117 | 0.223 | 0.218 | 1.516 | 0.551 | 0.456 | 0.877 | 1.261 | 0.909 | 0.231 | 0.114 |
| Haskell | 0.265 | 0.188 | 0.077 | 0.168 | 0.532 | 0.306 | 2.728 | 0.424 | 0.173 | 1.630 | 0.901 | 0.434 | 1.315 | 0.429 |
| Lua on LuaJIT | 0.261 | 0.169 | 0.305 | 0.191 | 0.571 | 0.459 | 7.195 | 1.321 | 0.446 | 0.680 | 0.768 | 0.528 | 0.626 | 0.128 |
| PHP | 0.518 | 0.222 | 0.116 | 0.300 | 0.884 | 0.433 | 5.470 | 0.824 | 0.418 | 0.507 | 1.282 | 0.505 | 0.602 | 0.162 |
| Elixir | 0.493 | 0.372 | 0.058 | 0.259 | 0.526 | 0.266 | 7.704 | 1.896 | 1.080 | 0.292 | 1.667 | 1.000 | 0.381 | 0.234 |
| JavaScript on Bun | 0.825 | 0.299 | 0.135 | 0.315 | 0.426 | 0.477 | 5.843 | 1.154 | 0.453 | 0.708 | 1.019 | 0.627 | 0.791 | 0.340 |
| Ruby | 1.202 | 1.249 | 0.525 | 0.591 | 1.695 | 1.773 | 13.670 | 3.726 | 1.817 | 0.790 | 3.045 | 2.587 | 1.315 | 0.530 |
| Python | 2.233 | 0.646 | 1.306 | 0.712 | 1.941 | 1.915 | 23.093 | 3.161 | 1.135 | 0.887 | 2.789 | 1.803 | 2.939 | 1.042 |

Load of the machine before and after: time 0.92 and 1.31, time 0.94 and 1.03, time 0.95 and 1.25, start and memory 0.69 and 2.02. The machine: Intel(R) Xeon(R) Processor @ 2.30GHz, 4 cores, 16 GB, Linux 6.18.44-fc-v5796, shared with other work. The low and high of every number are in `wide.json`.

### Versions and flags

| Language | Version | Flags | How it runs | What it needs besides Linux |
| --- | --- | --- | --- | --- |
| C | gcc (conda-forge gcc 16.2.0-10) 16.2.0 | `gcc -std=c23 -O3` | machine code made before | nothing |
| Zig | zig 0.17.1 | `zig build-exe -O ReleaseFast` | machine code made before | nothing |
| tock | compile.mjs, types.mjs, rt.rs, bare.rs and bare.ld with sha256 6315b423f8bd | `--edition=2024 -O -Awarnings --cfg bare -Cpanic=abort -Crelocation-model=static -Cforce-unwind-tables=no -Ccodegen-units=4 -Clto=off -Cstrip=symbols -Clinker=ld -Clinker-flavor=ld -Clink-arg=--gc-sections -Clink-arg=-znoexecstack -Clink-arg=-Tbare.ld on the Rust it writes` | machine code made before | nothing |
| Blood | blood 0.0.26 (#9278c48e, store vintage #33f2e756) | `blood build` | machine code made before | nothing |
| C++ | g++ (conda-forge gcc 16.2.0-10) 16.2.0 | `g++ -std=c++23 -O3` | machine code made before | libstdc++.so.6, 2.7 MB |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) | `--edition=2024 -O -Awarnings` | machine code made before | nothing |
| Java | openjdk version "27.0.1.1" 2026-11-17 | `none` | machine code made while it runs | a Java of java.base only, made with jlink, 52 MB |
| Julia | julia version 1.13.6 | `--startup-file=no` | machine code made while it runs | Julia, 1004 MB |
| Kotlin | Kotlin 2.5.0 | `none` | machine code made while it runs | a Java of java.base only, made with jlink and kotlin-stdlib, 54 MB |
| C# | .NET 11.0.101 | `dotnet publish -c Release` | machine code made while it runs | the .NET runtime, 80 MB |
| Nim | Nim Compiler Version 2.4.4 [Linux: amd64] | `nim c -d:release` | machine code made before | nothing |
| Go | go version go1.27.5 linux/amd64 | `go build` | machine code made before | nothing |
| Mojo | Mojo 1.3.0 (421b1046) | `mojo build` | machine code made before | libKGENCompilerRTShared.so, libstdc++.so.6, libAsyncRTRuntimeGlobals.so, libMSupportGlobals.so and libLLVMSupport.so, 8.4 MB |
| OCaml | OCaml 5.5.2 | `ocamlopt -O3` | machine code made before | nothing |
| TypeScript on Node | node v26.15.1, types stripped | `none` | machine code made while it runs | Node, 147 MB |
| Swift | Swift version 6.4.4 (swift-6.4.4-RELEASE) | `swiftc -O -wmo -static-stdlib` | machine code made before | libstdc++.so.6, 2.5 MB |
| Haskell | The Glorious Glasgow Haskell Compilation System, version 9.14.2 | `ghc -O2` | machine code made before | libgmp.so.10, 522 KB |
| Lua on LuaJIT | LuaJIT 2.1.1795877850 -- Copyright (C) 2005-2026 Mike Pall. https://luajit.org/ | `none` | machine code made while it runs | LuaJIT, 578 KB |
| PHP | PHP 8.6.1 (cli) (built: Dec 29 2026 03:59:33) (NTS) | `OPcache with its tracing JIT` | machine code made while it runs | PHP, 47 MB |
| Elixir | Elixir 1.20.5 on Erlang/OTP 29 | `elixirc` | machine code made while it runs | the Erlang runtime with kernel, stdlib and compiler, and Elixir's own library, 75 MB |
| JavaScript on Bun | bun 1.5.0, types stripped | `none` | machine code made while it runs | Bun, 152 MB |
| Ruby | ruby 4.1.0 (2026-12-25 revision 149c31e378) +PRISM [x86_64-linux] | `--yjit` | machine code made while it runs | Ruby and its standard library, no gems, 102 MB |
| Python | Python 3.15.3 | `none` | read by an interpreter | Python and its standard library, 77 MB |

C has no map, so its programs share one of their own, `programs/table.h`, and it counts in the length of each program that uses it. Without it C is at 6545 tokens.

### Is the warm-up long enough, 2026-12-29

Microseconds an input, geometric mean of the tasks, best of three, after so many untimed passes over all inputs:

| Language | 200 | 1,000 | 2,000 | 5,000 | 20,000 |
| --- | --- | --- | --- | --- | --- |
| Java | 0.294 | 0.220 | 0.141 | 0.151 | 0.130 |
| Kotlin | 0.336 | 0.239 | 0.163 | 0.147 | 0.128 |
| C# | 0.781 | 0.714 | 0.771 | 0.239 | 0.162 |
| Julia | 0.148 | 0.150 | 0.148 | 0.149 | 0.153 |
| TypeScript on Node | 0.363 | 0.348 | 0.337 | 0.330 | 0.324 |
| JavaScript on Bun | 0.485 | 0.506 | 0.505 | 0.540 | 0.556 |
| Lua on LuaJIT | 0.478 | 0.488 | 0.489 | 0.484 | 0.476 |
| PHP | 0.489 | 0.489 | 0.487 | 0.493 | not run |
| Ruby | 1.531 | 1.518 | 1.512 | 1.498 | not run |
| Python | 1.771 | 1.751 | 1.760 | 1.756 | not run |
| Elixir | 0.530 | 0.527 | 0.521 | 0.519 | not run |

### The others at their leanest, 2026-12-29

Above, each language is built the way its own guide says. For C that means a program that finds the system's library when it starts, which takes time and memory that tock does not spend. Here the languages without a runtime of their own are built again to start fast and take little, beside the same tock programs. Median of the tasks, and for time the geometric mean:

| Language | Flags | Start, ms | Memory, MB | Program | Run, microseconds |
| --- | --- | --- | --- | --- | --- |
| tock | as above | 0.25 | 0.10 | 60 KB | 0.090 |
| Zig | `zig build-exe -O ReleaseSmall -fstrip -fsingle-threaded` | 0.49 | 0.20 | 164 KB | 0.151 |
| Rust | `rustc -Copt-level=s -Cpanic=abort -Clto=fat -Ccodegen-units=1 -Ctarget-feature=+crt-static -Cstrip=symbols` | 0.97 | 1.07 | 1.1 MB | 0.123 |
| C | `gcc -std=gnu23 -O2 -static -s` | 1.00 | 0.64 | 642 KB | 0.075 |
| C++ | `g++ -std=c++23 -O2 -static -s` | 1.02 | 0.77 | 794 KB | 0.098 |

### Safety, as facts, 2026-12-29

Each answer links to the page of the maker it rests on. The words taken from that page are in `safety.json`. The loop was started here in every language.

| Language | Memory safe by default | A whole number too large | An endless loop | Checked before it runs |
| --- | --- | --- | --- | --- |
| tock | yes | stops above 9,007,199,254,740,991 | stopped after about 3 million steps | the form only |
| C | [no](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n3220.pdf) | [undefined](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n3220.pdf) | runs on | [names and types](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n3220.pdf) |
| C++ | [no](https://eel.is/c++draft/expr.add) | [undefined](https://eel.is/c++draft/expr.pre) | runs on | [names and types](https://eel.is/c++draft/intro.compliance.general) |
| Zig | [no in the mode used here: its checks are off](https://ziglang.org/documentation/0.17.1/) | [undefined in the mode used here, stops in the safe one](https://ziglang.org/documentation/0.17.1/) | runs on | [names and types, only in code that is used](https://ziglang.org/documentation/0.17.1/) |
| Rust | [yes, outside unsafe](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html) | [starts again from the smallest, stops in a debug build](https://doc.rust-lang.org/book/ch03-02-data-types.html) | runs on | [names, types and who owns what](https://doc.rust-lang.org/book/ch03-02-data-types.html) |
| Blood | [yes](https://blood-lang.org/) | stops (`blood guide perf`) | runs on | [names, types and what a function may touch](https://blood-lang.org/) |
| Go | [yes, without data races or unsafe](https://go.dev/doc/faq) | [starts again from the smallest](https://go.dev/ref/spec) | runs on | [names and types](https://go.dev/doc/faq) |
| Swift | [yes, outside unsafe types](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/MemorySafety.md) | [stops](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/AdvancedOperators.md) | runs on | [names and types](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/TheBasics.md) |
| Nim | [yes, without pointers](https://nim-lang.org/faq.html) | [stops, unless -d:danger](https://nim-lang.org/faq.html) | runs on | [names and types](https://nim-lang.org/faq.html) |
| OCaml | [yes, without -unsafe](https://ocaml.org/manual/5.5/native.html) | [starts again from the smallest](https://ocaml.org/manual/5.5/api/Int.html) | runs on | [names and types](https://ocaml.org/about) |
| Haskell | [yes, outside functions named unsafe](https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/safe_haskell.html) | [starts again from the smallest for Int, grows for Integer](https://hackage.haskell.org/package/base/docs/Data-Int.html) | runs on | [names and types](https://www.haskell.org/) |
| Mojo | [yes, outside unsafe](https://mojolang.org/docs/manual/values/ownership/) | [starts again from the smallest](https://mojolang.org/docs/manual/types/) | runs on | [names, types and who owns what](https://mojolang.org/docs/manual/basics/) |
| Java | [yes](https://docs.oracle.com/javase/specs/jls/se25/html/jls-1.html) | [starts again from the smallest](https://docs.oracle.com/javase/specs/jls/se25/html/jls-4.html) | runs on | [names and types](https://docs.oracle.com/javase/specs/jls/se25/html/jls-1.html) |
| Kotlin | [yes](https://kotlinlang.org/docs/arrays.html) | [starts again from the smallest](https://kotlinlang.org/docs/numbers.html) | runs on | [names, types and null](https://kotlinlang.org/docs/faq.html) |
| C# | [yes, outside unsafe](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/unsafe-code) | [starts again from the smallest, unless checked](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/statements/checked-and-unchecked) | runs on | [names and types](https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/types/) |
| Julia | [yes, outside @inbounds](https://docs.julialang.org/en/v1/manual/performance-tips/) | [starts again from the smallest](https://docs.julialang.org/en/v1/manual/integers-and-floating-point-numbers/) | runs on | [the form only](https://docs.julialang.org/en/v1/manual/types/) |
| TypeScript on Node | [yes](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Memory_management) | [loses the last digits above 9,007,199,254,740,991](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER) | runs on | [the form only: Node takes the types out unread, a separate tool checks them](https://nodejs.org/api/typescript.html) |
| JavaScript on Bun | [yes](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Memory_management) | [loses the last digits above 9,007,199,254,740,991](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER) | runs on | [the form only: Bun takes the types out unread, a separate tool checks them](https://bun.com/docs/runtime) |
| Lua on LuaJIT | [yes, without the ffi library](https://www.lua.org/about.html) | [loses the last digits above 9,007,199,254,740,992](https://www.lua.org/manual/5.1/manual.html) | runs on | [the form only](https://www.lua.org/about.html) |
| PHP | [yes](https://www.php.net/manual/en/language.types.array.php) | [becomes a number with a decimal point and loses the last digits](https://www.php.net/manual/en/language.types.integer.php) | runs on | [the form only](https://www.php.net/manual/en/language.types.declarations.php) |
| Ruby | [yes](https://www.ruby-lang.org/en/about/) | [cannot happen: the number grows](https://docs.ruby-lang.org/en/master/syntax/literals_rdoc.html) | runs on | [the form only](https://www.ruby-lang.org/en/documentation/ruby-from-other-languages/to-ruby-from-python/) |
| Python | [yes](https://docs.python.org/3/library/exceptions.html) | [cannot happen: the number grows](https://docs.python.org/3/library/stdtypes.html) | runs on | [the form only](https://docs.python.org/3/library/typing.html) |
| Elixir | [yes](https://hexdocs.pm/elixir/lists-and-tuples.html) | [cannot happen: the number grows](https://www.erlang.org/doc/system/memory.html) | runs on | [names, and types where they are sure to clash](https://hexdocs.pm/elixir/gradual-set-theoretic-types.html) |

What tock does, shown by the programs in `safety/tock`:

- `outside.tock` given `[1,2,3]`: answers `null`. Reading past the end of a list gives null. Nothing in the language names a place in memory. Its runtime is Rust with unsafe parts, so this is a claim about programs, not a proof about the runtime.
- `overflow.tock` given `9007199254740990`: answers `9007199254740991`. The largest whole number is still exact.
- `overflow.tock` given `9007199254740991`: stopped. One more stops the program.
- `forever.tock` given `1`: stopped. An endless loop is stopped after about 3 million steps. An honest program that needs more is stopped too.
- `deep.tock` given `1`: stopped. So is a function that calls itself for ever, after 400 calls.
- `broken.tock` given `1`: refused. A program with a bracket missing is refused.
- `unknown.tock` given `1`: answers `1`. A name that does not exist is not found before the run: this program answers, and stops only for an input that reaches the name.
- `unknown.tock` given `101`: stopped. Here is that input.
- `kinds.tock` given `1`: answers `1`. The same for a number added to a list.
- `kinds.tock` given `101`: stopped. Here is that input.

<!-- end -->

## What each column is

- **Run.** Each program runs alone on every hidden input, some passes untimed first and then the timed ones. The table gives the middle one
  of three separate runs. One number for a language is the geometric mean of the 14 tasks.
- **Start.** A whole process that reads one input, answers it and ends, by the wall clock. The middle one of ten starts, after one that is not counted.
- **Memory.** The resident memory of such a process: the larger of the most the system saw it have, and what it has at its end, counted page by page. For a language with a
  runtime this is mostly the runtime. Until 2026-12-29 this was what the system reports to whoever started the program. That number cannot fall below the starter's own memory, 588 KB,
  so it was too high for tock and right for the others. A program that does nothing now measures 28 KB.
- **Build.** One program from its source to what is run, with nothing kept from the last build. Standard libraries that come built with the tools stay built, as the C library and those of
  Go and Rust do. So does tock's runtime, `rt.rs` and `bare.rs`, which is made once before the clock starts. What is inside the clock for tock is its own compiler, then `rustc` on the program and on the harness, and linking.
  "None" is a language that runs its source.
- **Program.** The bytes of the program, symbols taken out, with the lines that read inputs and write answers. For a language that runs its source it is the source.
- **With its runtime.** The same, and what else has to be on a plain Linux for it to run, from the last column of the versions table. C, libm and the other parts of the system's own C library are not counted for anybody.
- **Tokens and lines.** The program alone, without the harness and without comments, in o200k tokens and in lines that are not blank. Lines say little: people break them as their language's formatter does. Tokens are the fairer of the two.

No category was left out because of where tock came in it, and none was added for that reason. The script that works out the places (`ranks.mjs`) reads `wide.json` and nothing else.

## What may be unfair

- **One author.** An AI wrote every program in every language in a few hours, and none of them has been read by an expert in its language. It knows some of these languages far better than others.
  Expect a good programmer of Zig, Mojo, OCaml or Haskell to find something to improve. A better program is welcome, and would only have to pass `check`.
- **tock's compiler was worked on with these 14 tasks in view.** No other language had that. It knows nothing about any one task, but expect less of it on other programs.
- **One algorithm.** Where one program scans a list, all do. This suits languages with fast lists. An Elixir or Haskell programmer would often choose other steps: here they keep the steps and use the data structures of their language, so
  Haskell and Elixir use linked lists and trees where the others change a list in place.
- **C has no growing list and no map.** Its programs use arrays of a size known beforehand, which is faster than a growing list, and one small table shared by the programs that need it. Java and Kotlin use plain arrays where the size is known, for the same reason.
- **Python, PHP, Ruby and Lua** use what is built in where it does the same steps, such as counting a letter in a text. This helps them.
- **Input.** Languages with types get typed records, made before the clock starts. The others, and tock, read plain lists and maps. tock checks the kinds of its input while the clock runs, but whether one of its numbers is further than 2^26 from 0 is noted while it is read.
  The other languages read lines of text and tock reads JSON, because its runtime reads nothing else. This is outside the clock in the run column and inside it for start and memory.
- **Letters.** The inputs are plain English letters. Languages differ in what a letter is, and none of these programs would treat accents or emoji the same way.
- **The system.** On Linux for x86-64 tock's programs are made without Rust's standard library and without the system's C library, and ask the system for memory, files and the time themselves. That is how `tock.mjs` builds any program there, and not only these.
  It is most of why they start soon and take little memory. A C or Rust program can be made that way too, by a programmer who gives up those libraries. Here each language is built as its makers tell people to.
- **Checks.** Zig was built without its safety checks and C has none. Blood, Swift and Nim stop when a number grows too large, and pay for looking. Rust would too in a debug build. tock always looks, unless its compiler can show the number stays small.
- **Processors.** `blood build` and `zig build-exe` use every instruction of a newer processor without being asked. The others keep to the oldest 64-bit ones. All of them keep their own defaults here.
- **OCaml** was built with `-O3`, which its standard compiler accepts and ignores. The compiler that uses it, flambda, is a separate build and was not tried.
- **Warm-up.** Languages that make machine code while they run get 20,000 untimed passes, and the slow ones among them (PHP, Ruby, Elixir) 2,000, as does Python, which tunes itself while it runs. The others get a fifth of the timed ones. The table above shows what more passes give:
  where its last number is still well below the one before it, as for C#, a program that runs for longer may get faster than the run column says.
  In real use a program that answers one question and ends gets no warm-up at all: that is the start column.
- **Python** has a compiler that works while it runs, but it is off in the version its makers call stable, so it is off here. PyPy, GraalVM, TruffleRuby and Java compiled ahead of time were not tried.
- **Garbage.** Making the inputs leaves garbage, and a language that cleans up now and then may do so while the clock runs. LuaJIT, Ruby, Julia, Haskell and OCaml are asked to clean up just before it, because that made them faster in a test on a busy machine.
  In the same test Go and Bun got slower, and C#, Node and Elixir went both ways, so those five are left alone. For the rest it was not tried. Some languages clean up on another core. Only the wall clock is counted.
- **One shared machine and small tasks.** Nothing here is about large data, threads, files or networks, where some of these languages are at their best. Where two languages are close, call it even.

## Left out

- **Zero** ([zerolang.ai](https://zerolang.ai/docs)): its documentation says it "is a set of tools and conventions for writing machine code. It is not a programming language", and that no tool in it compiles.
  There is nothing to write the 14 programs in. Read on 2026-12-29.

## Where the tools came from

Each is the current stable release of its maker on 2026-12-29, not the package of an old distribution. They are looked for in `/opt/langs/<name>`, or in the folder that `LANGS` names.
Nothing of theirs is in this repository, and each keeps its own licence. The programs were written for this comparison and copied from nowhere.

| Tool | From |
|---|---|
| gcc | conda-forge, since the GNU project gives out source only |
| Zig | ziglang.org |
| Rust | static.rust-lang.org, by rustup |
| Blood | blood-lang.org, as in the five language run |
| Go | go.dev |
| Swift | download.swift.org |
| Nim | nim-lang.org |
| OCaml | caml.inria.fr, built from source |
| Haskell | GHC from downloads.haskell.org |
| Mojo | the package its makers put on PyPI |
| Java | OpenJDK from download.java.net |
| Kotlin | the compiler its makers put on Maven Central |
| C# | the .NET SDK from builds.dotnet.microsoft.com |
| Julia | julialang-s3.julialang.org |
| Node | nodejs.org |
| Bun | the package its makers put on npm |
| Lua | LuaJIT from luajit.org, built from source. It has no numbered releases, only a branch |
| PHP | php.net, built from source with OPcache and little else |
| Ruby | cache.ruby-lang.org, built from source with YJIT |
| Python | conda-forge, built with the optimizations its makers recommend |
| Elixir | builds.hex.pm, with Erlang/OTP from there too |

## Run it again

```sh
export BLOOD=/path/to/blood
node bench/compiler/hand/wide/wide.mjs all      # builds what changed, checks every answer, measures, writes wide.json and the numbers in this file
node bench/compiler/hand/wide/wide.mjs check c  # one language, or several, against every hidden input
node bench/compiler/hand/wide/wide.mjs warm     # how much more warm-up gives, writes warm.json
node bench/compiler/hand/wide/safety.mjs run    # the safety programs, writes safety.json
node bench/compiler/hand/wide/ranks.mjs         # the places in every category, one below the other
```

`all` can be stopped and started again: it goes on where it was. Built programs are kept in `target/wide` while their source, harness, tools and flags stay the same, so after a change to tock's compiler only tock is built
again, and then everything is timed again, since places only mean something within one timing. `FRESH=1` starts from nothing.
