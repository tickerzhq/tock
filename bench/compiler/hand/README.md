# The same algorithm, by hand, in five languages

[The table one folder up](../README.md) times programs a small model wrote. That model has never seen Blood, so its programs cannot be set beside
hand-written ones. This is a separate set: one algorithm for each of the same 14 tasks, written by hand in tock, Rust, Blood, Go and TypeScript.
The two tables answer different questions and their numbers do not mix.

**This race was replaced by [the one with 23 languages](wide/README.md), which has the numbers of today.** What is below is kept as it was measured, before
the third change of 2026-12-29.

## Speed, 2026-12-29

| Language | Microseconds an input, geometric mean | Three separate timings | Time against tock | Fastest on | Build, ms | Binary, KB | Stripped, KB |
|---|---|---|---|---|---|---|---|
| tock | 0.096 | 0.095 to 0.097 | 1.00 | 8 | 1693 | 4697 | 582 |
| Rust | 0.112 | 0.112 to 0.113 | 1.17 | 1 | 375 | 4546 | 449 |
| Blood | 0.100 | 0.099 to 0.102 | 1.04 | 5 | 541 | 268 | 268 |
| Go | 0.199 | 0.198 to 0.200 | 2.08 | 0 | 161 | 3847 | 2527 |
| TypeScript | 0.262 | 0.260 to 0.265 | 2.73 | 0 | none | none | none |

**Over all 14 tasks, tock takes 4% less time than Blood, and tock takes 14% less time than Rust.**

- Against Blood: faster on 8 (parking, auction, bowling, knight, chat, relay, budget, loan), slower on 6 (batches 1.18 times, seats 1.11 times, triage 1.37 times, mastermind 2.31 times, deck 1.06 times, coins 1.30 times), within the spread on 0.
- Against Rust: faster on 8 (parking, auction, bowling, knight, chat, relay, budget, loan), slower on 5 (batches 1.06 times, seats 1.32 times, mastermind 2.29 times, deck 1.03 times, coins 1.18 times), within the spread on 1 (triage).
- Against Go: faster on 14, slower on 0, within the spread on 0.
- Against TypeScript: faster on 14, slower on 0, within the spread on 0.

| Task | tock | Rust | Blood | Go | TypeScript |
|---|---|---|---|---|---|
| parking | 0.043 | 0.045 | 0.064 | 0.132 | 0.180 |
| auction | 0.070 | 0.163 | 0.127 | 0.110 | 0.106 |
| bowling | 0.035 | 0.064 | 0.039 | 0.102 | 0.064 |
| batches | 0.039 | 0.037 | 0.033 | 0.069 | 0.073 |
| seats | 0.083 | 0.063 | 0.075 | 0.284 | 0.262 |
| triage | 0.075 | 0.074 | 0.055 | 0.150 | 0.199 |
| mastermind | 0.618 | 0.269 | 0.267 | 0.836 | 3.524 |
| knight | 0.146 | 0.171 | 0.153 | 0.279 | 0.882 |
| chat | 0.083 | 0.119 | 0.102 | 0.274 | 0.167 |
| deck | 0.093 | 0.091 | 0.088 | 0.159 | 0.207 |
| relay | 0.354 | 0.559 | 0.461 | 0.588 | 0.602 |
| budget | 0.147 | 0.339 | 0.284 | 0.335 | 0.330 |
| coins | 0.103 | 0.087 | 0.079 | 0.184 | 0.400 |
| loan | 0.057 | 0.075 | 0.061 | 0.097 | 0.178 |

The load of the machine was 0.99, 0.97, 0.98 before the three timings. The low and high of each task are in `results.json`.

## The same instructions for every language

`blood build` uses the instructions of newer processors (x86-64-v3) without being asked. Above, the others keep to their own defaults, the oldest 64-bit ones.
Here Rust, tock and Go were told to use the newer ones too:

| Language | Microseconds an input, geometric mean | Three separate timings | Time against tock | Fastest on |
|---|---|---|---|---|
| tock | 0.098 | 0.096 to 0.099 | 1.00 | 8 |
| Rust | 0.115 | 0.113 to 0.115 | 1.17 | 2 |
| Blood | 0.102 | 0.100 to 0.103 | 1.04 | 4 |
| Go | 0.202 | 0.198 to 0.203 | 2.06 | 0 |
| TypeScript | 0.266 | 0.263 to 0.267 | 2.71 | 0 |

The order stays the same and the distances nearly so. This was timed right after the first table, with loads of 0.82, 0.95, 0.84. Every language came out a
little slower in it, TypeScript and Blood too, for which nothing had changed. So compare the languages within one table, not one table with the other. Every task is in `v3.json`.

## What changed in tock

Each time both compilers were timed in the same rounds, on these 14 tasks:

- 2026-12-28: 0.416 microseconds before, 0.199 after, 2.1 times as fast (`before-2026-12-28.json`).
- 2026-12-29, first change: 0.203 before, 0.121 after, 1.7 times as fast (`before-2026-12-29.json`).
- 2026-12-29, second change: 0.123 before, 0.096 after, 1.28 times as fast (`before.json`).

| Task | Before | After | Times as fast |
|---|---|---|---|
| parking | 0.071 | 0.043 | 1.65 |
| auction | 0.072 | 0.070 | 1.04 |
| bowling | 0.043 | 0.035 | 1.21 |
| batches | 0.054 | 0.039 | 1.38 |
| seats | 0.106 | 0.083 | 1.28 |
| triage | 0.098 | 0.075 | 1.30 |
| mastermind | 1.252 | 0.618 | 2.03 |
| knight | 0.179 | 0.146 | 1.23 |
| chat | 0.111 | 0.083 | 1.34 |
| deck | 0.108 | 0.093 | 1.16 |
| relay | 0.387 | 0.354 | 1.09 |
| budget | 0.178 | 0.147 | 1.21 |
| coins | 0.132 | 0.103 | 1.29 |
| loan | 0.061 | 0.057 | 1.07 |

The last change makes a value one word, keeps short texts in it, and reads less in loops. Tried and left out, since no time came of it: reading a list without asking whether the place is there, in a loop over that list's own places,
and a separate loop for each kind of text.

The first change of 2026-12-29 works out before the run which values can only be numbers, lists and so on. In these programs, 87 of 222 names and answers of functions were proven to be numbers, 5 a yes or no and
45 a list, a map or a text. 85 stayed open. The programs guess the kind of their input in 54 places, and no guess is wrong here.

The changes are general, and none knows about a task. But these are the tasks that were profiled, so expect less on other programs. [`fresh/`](fresh/) has ten programs of other kinds with C twins, written before anyone looked at what
the compiler makes of them, and `fresh/time.mjs` times two versions of the compiler and C in turns on both sets. The tables on this page are from before the third change of 2026-12-29 and have not been timed again since. How the changes work is in [the compiler's README](../README.md#how-it-works).

## How it was made

- **Who wrote it.** An AI wrote every program in every language in one sitting. One author means one idea of each task. It also means no expert
  in any of the languages has looked at them, and that author knows Rust, Go and TypeScript better than Blood, which is new. A better program is welcome.
- **The tasks** are the 14 of the table one folder up, fixed before anything was timed. None was left out.
- **One algorithm a task.** Same steps, same data structures: where one language keeps a list and scans it, all do. Words such as "in" and "buy" stay texts in
  every language. No unsafe code, no threads, no packages in the timed part.
- **Every answer is checked.** 14 tasks, 5 languages, each on every hidden input, before every timing. The run stops if one is wrong.
- **What goes in.** Rust, Go and Blood get typed records, as people write them, and making those is not timed. tock and TypeScript had no such step here and read the decoded JSON as it is (tock has one since the third change of 2026-12-29).
  Making the input, decoding and encoding are not timed. tock checks the kinds of the input while it runs, so its checks are inside the clock. One is not since the third change of 2026-12-29: whether a number
  of the input is further than 2^26 from 0 is noted while the input is decoded. If it guessed a kind wrong,
  reading the input again from its text and starting again would be inside the clock too. On these tasks no guess is wrong.
- **Memory.** Each language manages memory its own way inside the clock: Rust and Blood free, Go and TypeScript collect, tock throws its one block away.
- **What is timed.** Each program runs alone, a fifth of the repeats untimed first, then 1,000 passes over all inputs. The languages take turns
  over seven rounds and the best round counts. That whole timing is done three separate times: the tables give the middle one of the three.
- **tock** here is the experimental language of `bench/`, compiled through Rust. It is not the `.tock` language that the `tock` command compiles.

## Flags and what they hide

| Language | Version | Built with |
|---|---|---|
| tock | `compile.mjs`, `types.mjs` and `rt.rs` in this commit | `rustc --edition=2024 -O` on the Rust it writes |
| Rust | rustc 1.100.1 | `rustc --edition=2024 -O` |
| Blood | 0.0.26, before its first release | `blood build` |
| Go | 1.27.5 | `go build` |
| TypeScript | Node 22.24.0 | types stripped, then run as it is |

`blood build` uses the instructions of newer processors (x86-64-v3) without being asked. Rust, tock and Go keep to the oldest 64-bit ones unless told.
Those are each language's own defaults, so the first table uses them. The second small table gives every language the same.

C, C++, Zig, Swift, Java, Python and twelve more languages have the same 14 programs in [`wide/`](wide/README.md), measured on more than time. That run has its own harness, so its numbers are not to be mixed with the ones here.

Build time is for one program with nothing kept from the last build, but serde (Rust's JSON) and Go's standard library are already built. tock builds its runtime every time.
Binary sizes include each program's JSON reading.

## What this does not say

- These are small tasks: an input takes from 0.033 to 3.524 microseconds, over all tasks and languages. Nothing here is about large data, threads, files or networks.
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

<!-- site: off -->
