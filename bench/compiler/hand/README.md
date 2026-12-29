# The same algorithm, by hand, in five languages

[The table one folder up](../README.md) times programs a small model wrote. That model has never seen Blood, so its programs cannot be set beside
hand-written ones. This is a separate set: one algorithm for each of the same 14 tasks, written by hand in tock, Rust, Blood, Go and TypeScript.
The two tables answer different questions and their numbers do not mix.

## Speed, 2026-12-29

These tables are from before the last change to tock (values of one word). It has not been timed on a quiet machine yet.

| Language | Microseconds an input, geometric mean | Three separate timings | Time against tock | Fastest on | Build, ms | Binary, KB | Stripped, KB |
|---|---|---|---|---|---|---|---|
| tock | 0.129 | 0.128 to 0.129 | 1.00 | 3 | 1557 | 4680 | 565 |
| Rust | 0.112 | 0.112 to 0.112 | 0.87 | 2 | 389 | 4546 | 449 |
| Blood | 0.100 | 0.099 to 0.100 | 0.78 | 9 | 529 | 268 | 268 |
| Go | 0.191 | 0.191 to 0.193 | 1.49 | 0 | 155 | 3847 | 2527 |
| TypeScript | 0.259 | 0.258 to 0.260 | 2.01 | 0 | none | none | none |

**Blood and Rust are still faster than tock overall.** Blood takes 78% of tock's time and Rust 87%. Go takes 1.5 times tock's time and TypeScript twice.

- Against Blood, tock is faster on 3 tasks (auction, relay and budget) and slower on 11. Loan is within the spread.
- Against Rust, it is faster on 7 and slower on 7. Knight is within the spread.
- Against Go, it is faster on 13 and slower on mastermind.
- Against TypeScript, it is faster on all 14.
- Its worst task is mastermind: 9 times the time of Blood and Rust, which keep three letters as three bytes where tock keeps a list of texts.

| Task | tock | Rust | Blood | Go | TypeScript |
|---|---|---|---|---|---|
| parking | 0.070 | 0.044 | 0.062 | 0.124 | 0.173 |
| auction | 0.072 | 0.162 | 0.127 | 0.107 | 0.108 |
| bowling | 0.043 | 0.064 | 0.039 | 0.097 | 0.063 |
| batches | 0.054 | 0.036 | 0.034 | 0.061 | 0.072 |
| seats | 0.107 | 0.064 | 0.073 | 0.283 | 0.259 |
| triage | 0.098 | 0.073 | 0.056 | 0.140 | 0.194 |
| mastermind | 2.384 | 0.268 | 0.265 | 0.826 | 3.490 |
| knight | 0.173 | 0.174 | 0.152 | 0.276 | 0.880 |
| chat | 0.110 | 0.121 | 0.103 | 0.267 | 0.164 |
| deck | 0.111 | 0.091 | 0.087 | 0.152 | 0.210 |
| relay | 0.385 | 0.569 | 0.465 | 0.584 | 0.579 |
| budget | 0.180 | 0.338 | 0.279 | 0.312 | 0.323 |
| coins | 0.129 | 0.087 | 0.080 | 0.178 | 0.398 |
| loan | 0.061 | 0.076 | 0.061 | 0.094 | 0.177 |

The load of the machine was 0.93, 0.94, 0.9 before the three timings. The low and high of each task are in `results.json`.

## The same instructions for every language

`blood build` uses the instructions of newer processors (x86-64-v3) without being asked. Above, the others keep to their own defaults, the oldest 64-bit ones.
Here Rust, tock and Go were told to use the newer ones too:

| Language | Microseconds an input, geometric mean | Three separate timings | Time against tock | Fastest on |
|---|---|---|---|---|
| tock | 0.132 | 0.132 to 0.132 | 1.00 | 4 |
| Rust | 0.116 | 0.115 to 0.116 | 0.88 | 3 |
| Blood | 0.103 | 0.102 to 0.103 | 0.78 | 7 |
| Go | 0.201 | 0.201 to 0.205 | 1.53 | 0 |
| TypeScript | 0.269 | 0.268 to 0.269 | 2.03 | 0 |

The order stays the same and the distances nearly so. This was timed right after the first table, with loads of 0.93, 0.92, 0.94. Every language came out a little slower in it, TypeScript and Blood too, for
which nothing had changed. So compare the languages within one table, not one table with the other. Every task is in `v3.json`.

## What changed in tock

Each time both compilers were timed in the same rounds, on these 14 tasks:

- 2026-12-28: 0.416 microseconds before, 0.199 after, 2.1 times as fast (`before-2026-12-28.json`).
- 2026-12-29: 0.206 before, 0.129 after, 1.6 times as fast (`before.json`). Every task gained, from 1.2 to 2.2 times.

The second change works out before the run which values can only be numbers, lists and so on. In these programs, 87 of 222 names and answers of functions were proven to be numbers, 5 a yes or no and
45 a list, a map or a text. 85 stayed open. The programs guess the kind of their input in 54 places, and no guess is wrong here.

The changes are general, and none knows about a task. But these are the tasks that were profiled, so expect less on other programs. How the changes work is in [the compiler's README](../README.md#how-it-works).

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

- These are small tasks: an input takes from 0.034 to 3.49 microseconds, over all tasks and languages. Nothing here is about large data, threads, files or networks.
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
