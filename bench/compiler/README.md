# A compiler for the redesigned language

The language a model redesigned (`g1b`, "Second Try", in [bench/solve](../solve/README.md)) ran on an interpreter in JavaScript that read the
whole program again for every input. This compiles it to native code, through Rust. On programs a model wrote, it went from 246
microseconds an input to 0.76, and it was the fastest of the six languages measured.

## Speed, 2026-12-25

The same model (gpt-oss-20b, low effort) wrote every program here, for [24 tasks no model had seen](../loop/tasks.mjs). Only right programs count,
up to three for each language and task, on the 14 tasks that every language has a right program for.

| Language | Microseconds an input, geometric mean | Median task | Time against tock | Fastest on |
|---|---|---|---|---|
| **tock, compiled** | 0.76 | 0.55 | 1.00 | 7 |
| Rust | 0.93 | 0.72 | 1.23 | 5 |
| Go | 1.11 | 1.02 | 1.47 | 1 |
| TypeScript | 1.43 | 1.18 | 1.89 | 1 |
| Python | 3.06 | 2.25 | 4.04 | 0 |
| Ruby | 5.65 | 4.84 | 7.47 | 0 |
| tock, interpreted | 245.86 | 247.76 | 325.20 | 0 |

What this does and does not say:

- These are programs a model wrote in one try, not the best program each language can have. A person who tunes the Rust would beat this.
- tock is slower than Rust on 5 of the 14 tasks. Fourteen tasks are too few to call its lead over Rust settled. The worst is a search that keeps its places in a map keyed by lists.
- Tock's memory for a run is one block that is thrown away at the end; what a call made is given back earlier where the compiler can tell that it is of no more use. The other languages manage memory as they do by default.
- Every program gets decoded JSON and gives back JSON values, in its own language's usual form. Building, starting and decoding are not timed.
- Building this way took longer than for Rust: 4.5 seconds a program against 1.1, because the runtime was built again each time. It no longer is on Linux for x86-64 (below).
- One machine, a shared one with 4 cores. Programs took turns over five rounds and the best round of each counts.

This table is from before the compiler was changed on 2026-12-28 and 2026-12-29 and has not been timed again since. Programs written by hand, with Blood among the languages, are
in [hand/](hand/README.md): there tock takes 4% less time than Blood and tock takes 14% less time than Rust.

`node bench/compiler/time.mjs 0 1` measures it again and `time.mjs table` prints it from `runs/`.

## What a build makes

On Linux for x86-64 a program is made without Rust's standard library. `bare.rs` has what it needs in its place: its own way in, system calls, memory that is taken from the system only as it is touched,
a stack of its own of 1 GB, of which only the used part takes room, and the few functions Rust expects of a C library. The program is one file that needs no other, not even the system's loader.

- A run that stops has to be left half way. With the standard library that is a panic, caught outside. Here it is one jump back to where the run began. Nothing has to be cleaned up on the way, because all that a run makes
  lies in one arena that is thrown away whole. `bare.rs` says next to the code why this is sound, and which part of it Rust's own rules do not promise.
- The runtime is made ahead, once for each version of it and of `rustc`, and kept in `~/.cache/tock`, as the C library and Rust's own are made ahead. A build then compiles the program alone. `quick` and `build` are the same there.
- Everywhere else, and with `TOCK_STD=1`, a program is made with the standard library, from `rt.rs` and `main.rs`. There `build` compiles the runtime with the program each time and `quick` keeps it. The films, the page
  and Miri use this build too: Miri cannot follow system calls and assembly, so `bare.rs` is not checked by it. What checks `bare.rs` is the comparison below, which runs every program through it.

## Does it do the same?

A compiled program must give the interpreter's answer, and must stop where the interpreter stops: by an error, by too many steps (about 3 million)
or by calls too deep (400).

- 3,370 programs that models wrote, on every hidden input: 217,427 results, 31,822 of them stops. The same, all of them run again after the last change of 2026-12-29.
- 2,068 programs written to be hard, 46,177 results: the same, with the platform's build and with the standard library. Every input is run from each compiled copy of its program (below), because one wrong guess would else hide
  the copy that guesses from all the inputs after it.
- Random programs, 200 at a time on six inputs each, found nothing more in the last version. They are not in this folder.
- Miri, Rust's checker of memory use, found no fault in 826 of these programs (`node bench/compiler/miri.mjs`), and on 2026-12-29 none in 295 that aim at memory given back and at lists of a byte an item, nor in 135 that aim at small lists kept as names, tables, parts of lists put together and keys looked up once. The whole set was not run again after that. `rt.rs` manages its memory by hand, so this is checked apart. It is the build with the standard library that Miri runs.

What this and a review found on the way, all fixed, each with cases that failed before:

- A function that changes a list, given to a built-in inside a loop over that list, by its own name, through a variable, a parameter or a list, or as the third value of `reduce`.
- Built-ins given more values than they take left the extra ones out, with whatever those would have done.
- A program that calls deeper than 400 only through functions written in place was not stopped.
- Lists that share their parts made the compiler, or the check of an answer, take twice as long with every level. So did calls inside calls to a name that hides a built-in.
- `desc` under another name, and a chain of more than 200 functions, which the compiler gave up on.

`node bench/compiler/check.mjs models` and `check.mjs cases` run both again, with the build of the platform, or with the standard library where `TOCK_STD=1` is set. This is testing, not a proof. The differences known:

- A map inside a key, or `push`, `slice`, `sort` or `reverse` called under another name, is reported as not compiled. So are inputs with numbers that are not whole.
- `sort` with a comparing function may compare in another order. That shows only if the function contradicts itself, or if the step limit falls inside the sort.
- A run may use 3 GB of memory, then it stops.

## How it works

`compile.mjs` reads a program with the interpreter's own parser and writes Rust. `rt.rs` is what the program runs on.

- A value is one word of 8 bytes. A number, a yes or no, null and a text of up to seven letters (three, if they need two bytes each) lie in the word itself, so two of them are the same when their words are.
  Everything else is a place in one arena, so nothing is counted or collected during a run.
- A call that answers a number, true, false or null, and under which nothing can be written to any list or map that was there before it, leaves nothing behind that can be reached. The arena then goes back to where it was.
  `compile.mjs` decides that by following every list and map that a name outside the call leads to, however deep. This is tested, also with the memory given back overwritten at once, and not proved.
- A list of true and false made by `repeat`, or by a `map` that answers one of them alone, takes a byte an item, if it keeps its length and nothing but reading a place, writing one and asking its length ever sees it.
- A place read out of one list to look into another is guessed to be a number where it is read.
- The bounds below hold for runs of 3,000,000 steps, the language's limit. A front end that gives a run more steps keeps the answers of programs whose numbers stay small, but a sum may then pass 9,007,199,254,740,991 without the stop.
- Before the run, `types.mjs` works out which names, answers of functions and places in lists and maps can only hold a number, a yes or no, a list, a map or a text. It goes over the
  whole program until nothing new comes out. A name proven to be a number becomes a bare whole number in the Rust, and a loop over a list nobody else can change reads its items where they are.
  A number stays exact up to 9,007,199,254,740,991 and stops beyond it, as in the interpreter, so sums are still held against that limit unless the program shows they cannot reach it.
- To show that, every number has a bound: what it starts from, and for each place of the program that adds to it, how much that place adds at most times how often a run of 3,000,000 steps can come by it. So a count, a
  running total or a number kept in a list needs no check. The rules for sums, quotients, remainders and indexes, and the sum behind this one, are proved in [`lean/Ranges.lean`](../../lean/Ranges.lean).
  That `types.mjs` applies them to the right places is tested, not proved.
- The first copy of a program also counts on every number of the input being within 67,108,864 (2^26) of 0. Whether one is further off is noted once, while the input is read. If one is, the run goes to the copy that does not count on it.
- What the input holds cannot be known then. Where the program does arithmetic on a value of the input, or looks into it, the code guesses its kind. The guesses about the input's own parts are checked while the input is read,
  as a typed language's reader checks a field, so the run does not ask again; the others are checked at their place, once.
  It also guesses that a text held against others inside a loop lies in its word. If a guess is wrong, the run is dropped and starts again from the input's own text, in a copy of the program that no
  longer guesses about texts, and after another in one that guesses nothing. That program then stays with the copy it came to.
  Dropping, reading the text and starting again all count as part of the run.
- Where nothing is proven, and no guess is worth it, a value is checked at every use. Counted before texts were guessed about: over the 3,370 programs of models, 74,326 names and answers of functions were looked at: 34% were proven to be numbers, 3% a yes or no,
  21% a list, a map or a text, and 42% stayed open. 2,336 of the programs guess something about their input, 10,523 guesses in all.
- A text is a view: taking a part of one copies nothing, and adding to the last one made extends it in place.
- Steps are added up when the program is compiled, for each stretch of code that always runs whole, and taken from the limit at each pass of a loop and at the end of a function.
  A program that runs out may do a little more work first, and then stops as the interpreter does.
- A list that is never made longer after it was made is read through its place and length, taken once. If it was also made with all its room at once, its items lie right after it and are read from there.
- Steps of a function come back with its answer and are added up by the caller, and a loop of a known number of passes pays for them before it starts.
- A loop copies its list first, unless nothing in the loop, or in the functions it calls, can change that list in place. Places such as `x[i]`, with `i` over a few numbers in a loop further in, are read once
  before the outer loop if nothing in it can change them.
- A place in a list or a map that only ever has a little added to it is not held against the largest whole number, as a name that counts is not.
- A function written in place is compiled into the built-in that calls it. A function that calls itself and first asks whether to go on is asked where it is called.
- A list taken apart, a loop with two names over a map, and `split` into names make no list on the way. Copies of short lists are four values at a time.
- A small list that is only looked into at known places, and never handed on, is not made: its items are plain names. One written out in the program that nothing changes is made once for all runs, and a loop over one with
  numbers alone reads them from a table.
- `m[k] = (m[k] ?? 0) + 1` looks the key up once. So do two looks at the same place of a list or map with nothing in between that could change it.
- `for k in range(x / v, -1, -1)` counts through how often `v` goes into `x`, so `k * v` and `x - k * v` lie no further from 0 than `x` and are not held against the limit (proved in `lean/Ranges.lean`).
- The sum of two lists, where one is a part of another, is made at once from where the parts lie.
- Small maps are searched in order, and sorting sets its items aside once. Numbers alone, or short texts alone, are sorted by their words.
- A loop over a text makes a list of its letters, and keeps it for the next time the same text is gone over.
- A program with several attempts at `main` runs its own examples once, when it starts, to choose the order. The interpreter did that for every input.

```sh
node bench/compiler/tock.mjs run program.txt input.json    # compile, run, print the answer
node bench/compiler/tock.mjs build program.txt ./program   # keep the native program
node bench/compiler/tock.mjs quick program.txt ./program   # the same answers, built sooner; on Linux for x86-64 it is what build does
```

It needs `rustc` 1.88 or newer. This is the language of the experiments in `bench/`, not the `.shi` language that the `tock` command compiles.
