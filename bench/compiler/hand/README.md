# The same algorithm, by hand, in five languages

[The table one folder up](../README.md) times programs a small model wrote. That model has never seen Blood, so its programs cannot be set beside
hand-written ones. This is a separate set: one algorithm for each of the same 14 tasks, written by hand in tock, Rust, Blood, Go and TypeScript.
The two tables answer different questions and their numbers do not mix.

## Speed, 2026-12-28

The compiler has changed since: on 2026-12-29 it began to settle the kinds of values before the run. These tables are from before that and will be timed again.

| Language | Microseconds an input, geometric mean | Three separate timings | Time against tock | Fastest on | Build, ms | Binary, KB | Stripped, KB |
|---|---|---|---|---|---|---|---|
| tock | 0.199 | 0.198 to 0.200 | 1.00 | 2 | 1421 | 4674 | 556 |
| Rust | 0.110 | 0.110 to 0.111 | 0.55 | 2 | 364 | 4546 | 449 |
| Blood | 0.098 | 0.098 to 0.098 | 0.49 | 10 | 477 | 268 | 268 |
| Go | 0.187 | 0.186 to 0.190 | 0.94 | 0 | 148 | 3847 | 2527 |
| TypeScript | 0.254 | 0.253 to 0.254 | 1.28 | 0 | none | none | none |

**Blood and Rust are faster than tock on most tasks.** Blood takes about half of tock's time and Rust a little over half. Go is 6% ahead of tock overall. tock is ahead of TypeScript.

- Against Blood, tock is faster on auction, even on relay and slower on the other 12.
- Against Rust, it is faster on auction and relay, a little on budget, and slower on 11.
- Against Go, it is faster on 7 and slower on 7. Loan is within the spread.
- Against TypeScript, it is faster on 10 and slower on 4: batches, chat, budget by 1%, and bowling within the spread.
- Its worst task is mastermind: 12 times the time of Blood and Rust, which keep three letters as three bytes where tock keeps a list of texts.
- tock's count of 2 in the table includes relay, where Blood is level with it.

| Task | tock | Rust | Blood | Go | TypeScript |
|---|---|---|---|---|---|
| parking | 0.116 | 0.044 | 0.062 | 0.119 | 0.164 |
| auction | 0.087 | 0.158 | 0.126 | 0.103 | 0.103 |
| bowling | 0.064 | 0.062 | 0.038 | 0.097 | 0.063 |
| batches | 0.079 | 0.036 | 0.033 | 0.059 | 0.073 |
| seats | 0.201 | 0.062 | 0.072 | 0.272 | 0.255 |
| triage | 0.174 | 0.073 | 0.054 | 0.137 | 0.192 |
| mastermind | 3.138 | 0.268 | 0.261 | 0.811 | 3.484 |
| knight | 0.365 | 0.171 | 0.151 | 0.262 | 0.850 |
| chat | 0.174 | 0.117 | 0.099 | 0.256 | 0.158 |
| deck | 0.170 | 0.088 | 0.085 | 0.151 | 0.205 |
| relay | 0.451 | 0.553 | 0.452 | 0.573 | 0.567 |
| budget | 0.324 | 0.332 | 0.277 | 0.310 | 0.321 |
| coins | 0.191 | 0.086 | 0.079 | 0.177 | 0.390 |
| loan | 0.090 | 0.074 | 0.059 | 0.092 | 0.174 |

The load of the machine was 1.6, 1.2, 1.15 before the three timings. The low and high of each task are in `results.json`. A timing five minutes earlier, while others
used the machine (load 4 to 14), gave tock 0.202, Rust 0.111, Blood 0.099, Go 0.196 and TypeScript 0.258. It is not in the table.

## What changed in tock that day

The losses above were larger before. The compiler was profiled on these tasks and changed, and both compilers were timed in the same rounds (`before.json`):
**0.416 microseconds before, 0.199 after, 2.1 times as fast**. Every task gained, from 1.4 to 4.5 times. The changes are general, and none knows about a task. But these are the tasks that were
profiled, so expect less on other programs. How the changes work is in [the compiler's README](../README.md#how-it-works).

## How it was made

- **Who wrote it.** An AI wrote every program in every language in one sitting. One author means one idea of each task. It also means no expert
  in any of the languages has looked at them, and that author knows Rust, Go and TypeScript better than Blood, which is new. A better program is welcome.
- **The tasks** are the 14 of the table one folder up, fixed before anything was timed. None was left out.
- **One algorithm a task.** Same steps, same data structures: where one language keeps a list and scans it, all do. Words such as "in" and "buy" stay texts in
  every language. No unsafe code, no threads, no packages in the timed part.
- **Every answer is checked.** 14 tasks, 5 languages, each on every hidden input, before every timing. The run stops if one is wrong.
- **What goes in.** Rust, Go and Blood get typed records, as people write them, and making those is not timed. tock and TypeScript have no such step and read the decoded JSON as it is.
  Making the input, decoding and encoding are not timed. tock checks the kinds of the input while it runs, so its checks are inside the clock. If it guessed a kind wrong,
  reading the input again from its text and starting again would be inside the clock too. On these tasks no guess is wrong.
- **Memory.** Each language manages memory its own way inside the clock: Rust and Blood free, Go and TypeScript collect, tock throws its one block away.
- **What is timed.** Each program runs alone, a fifth of the repeats untimed first, then 1,000 passes over all inputs. The languages take turns
  over seven rounds and the best round counts. That whole timing is done three separate times: the tables give the middle one of the three.
- **tock** here is the experimental language of `bench/`, compiled through Rust. It is not the `.shi` language that the `tock` command compiles.

## Flags and what they hide

| Language | Version | Built with |
|---|---|---|
| tock | `compile.mjs` and `rt.rs` in this commit | `rustc --edition=2024 -O` on the Rust it writes |
| Rust | rustc 1.100.1 | `rustc --edition=2024 -O` |
| Blood | 0.0.26, before its first release | `blood build` |
| Go | 1.27.5 | `go build` |
| TypeScript | Node 22.24.0 | types stripped, then run as it is |

`blood build` uses the instructions of newer processors (x86-64-v3) without being asked. Rust, tock and Go keep to the oldest 64-bit ones unless told.
Those are each language's own defaults, so the table uses them. That may help Blood here. `CPU=v3` gives every language the same, and has not been timed yet.

C and Zig are left out: C has no map or growing list of its own, so the choice of library would decide the result, and Zig was not on the machine.

Build time is for one program with nothing kept from the last build, but serde (Rust's JSON) and Go's standard library are already built. tock builds its runtime every time.
Binary sizes include each program's JSON reading.

## What this does not say

- These are small tasks: an input takes from 0.033 to 3.48 microseconds, over all tasks and languages. Nothing here is about large data, threads, files or networks.
- Fourteen tasks and one machine, a shared one. Where two languages are within the spread, call it even.

## Run it again

```sh
node bench/compiler/hand/time.mjs check           # every program against every hidden input
node bench/compiler/hand/time.mjs time 3   # writes results.json, with five rounds; ROUNDS=7 was used above
CPU=v3 node bench/compiler/hand/time.mjs time 3   # writes v3.json, every language on the instructions Blood uses
node bench/compiler/hand/time.mjs table           # prints results.json
```

It needs `rustc`, `cargo`, `go`, `node` 22.13 or newer and `blood` on the path (or `BLOOD=/path/to/blood`). It waits for the machine to be quiet (a load under 1) before each timing, ten minutes at most, and
writes down the load. `results.json` has the date, the versions, the machine, the load, and every task's numbers for every language.
