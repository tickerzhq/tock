# Meaning in Lean

**Can an AI invent a language and say what it means in Lean, as well as it does in JavaScript?**

In [bench/wordless](../wordless/README.md) the inventor writes its interpreter in JavaScript. That interpreter is the only
definition of what the notation means, and nobody checks it. If the inventor writes it in Lean instead, every program in the
language has a meaning Lean can reason about: two programs can be proved to do the same thing, and a learner's program can
be proved right on every list, not only the 27 it is run on. This run asks the first question that has to be answered
before any of that: does writing the meaning in Lean make the language worse?

## Fixed before the first run (2026-12-31)

- **The task is bench/wordless's,** unchanged: the same 15 shown behaviours, the same 12 asked ones, the same lists, the same
  veil of random braille cells, the same prompts to learners.
- **The one change:** the inventor's interpreter is a Lean 4 block (version 4.33.1, core library only, no imports) defining
  `def run (program : String) (list : List Int) : List Int`. `partial def` is allowed. The file may only define:
  `#eval`, IO, `unsafe`, `extern`, macros and the like are refused before Lean reads it, and Lean runs with no network.
- **Inventors:** four write in Lean (`ash`, `birch`, `cedar`, `dune`) and two in JavaScript on the same day (`elm`, `fern`), as
  the control for the day and the model.
- **Gate:** the inventor's own 15 programs must be right on the 27 hidden lists of each shown behaviour, run by its own
  interpreter. A refused invention is kept and counted.
- **Learners:** for each invention that passes, two `veiled` learners (the result) and two `scrambled` learners (the control:
  programs beside another program's results). One try each.
- **Solved:** the learner's program, run by the inventor's interpreter, gives the right output on all 27 hidden lists.

## It worked if

1. at least 3 of the 4 Lean inventions pass the gate,
2. over the Lean inventions that pass, veiled learners solve at least half of their questions and scrambled learners at most
   one in ten, and
3. the Lean veiled rate is no more than 10 points below the JavaScript veiled rate of the same day.

If it works, the next run proves learner programs equal to the asked behaviour on every list, with its rules written before
it runs. If it fails, the result and the reason stay here.

## Run it

```sh
node bench/meaning/run.mjs invent ash lean
node bench/meaning/run.mjs learn ash
node bench/meaning/run.mjs grade
```

The raw answers are in `runs/` and are never edited. `results.json` is written from them.
