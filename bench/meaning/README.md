# Meaning in Lean

**Four AIs each invented a language with no words and wrote what it means in Lean. Fresh AIs learned each one from examples
alone and wrote 96 of 96 new programs that work. A third AI, with no tools, then proved every one of them right on every
list, 48 of 48, and Lean's kernel checked each proof.** Run on 2026-12-31, with each step's rules committed before it ran.

| total definitions (the run that counts) | |
|---|---|
| inventions through the gate | 4 of 4 |
| veiled learners, the result | 96 of 96 |
| `foreign` learners, the control | 0 of 96, every one answered null |
| programs proved right on every list | 48 of 48, all in the first round |

- **What is proved:** `∀ l : List Int, run "<program>" l = refQk l`, where `run` is the inventor's Lean, the program is the
  learner's, and `refQk` is the asked behaviour, written by us. Our statements, not the prover's. The only axioms are
  `propext`, `Classical.choice` and `Quot.sound`. Among them: each inventor's own sort proved equal to Lean's merge sort, by
  sortedness and permutation lemmas the provers wrote.
- **What it took:** telling the inventor to write total definitions. In the first run, two of three languages used
  `partial def`, which Lean's logic cannot see into, and nothing about them could be proved (below).
- **What is still trusted:** that `refQk` means what the question showed. That is 23 lines of Lean, `REFS` in `prove.mjs`,
  checked against bench/wordless on its 27 hidden lists per question. And the Lean kernel.
- **What it is not:** inventors, learners and provers are one model family, and the programs are small: two to five steps,
  no conditions or loops. The grammar is the easiest kind, one symbol per operation.

**Can an AI invent a language and say what it means in Lean, as well as it does in JavaScript?**

In [bench/wordless](../wordless/README.md) the inventor writes its interpreter in JavaScript. That interpreter is the only
definition of what the notation means, and nobody checks it. If the inventor writes it in Lean instead, every program in the
language has a meaning Lean can reason about: two programs can be proved to do the same thing, and a learner's program can
be proved right on every list, not only the 27 it is run on. This run asks the first question that has to be answered
before any of that: does writing the meaning in Lean make the language worse?

## Result (2026-12-31): with a control that holds, it worked

| | Lean | JavaScript, same day |
|---|---|---|
| inventions that passed the gate | 3 of 4 | 2 of 2 |
| veiled learners, the result | 71 of 72 | 48 of 48 |
| `foreign` learners, the second control | 0 of 72 | 0 of 48 |
| `scrambled` learners, the first control | 24 of 72 | 24 of 48 |

**An AI can invent a language, write what it means in Lean, and other minds learn it from examples as well as when the
meaning is in JavaScript.** With the second control in place, all three bars hold. Nine of the ten foreign learners answered
null to every question and one tried four, so the 0 shows there was nothing to learn, not that guesses fail. The first
control, below, broke and stays on record. Next: a learner's program proved equal to the asked behaviour on every list,
with its rules written before it runs.

## Two more companies, fixed before it ran (2026-12-31)

The run above used one model family to invent, learn and prove. This one keeps the four total Lean inventions (`gale`,
`heath`, `isle`, `juniper`) and their proofs, and asks learners from two companies that took no part: OpenAI's gpt-oss-20b
and Alibaba's qwen3-coder-30b, on Amazon Bedrock, through `.github/workflows/meaning-bedrock.yml` and the role bench/world
uses. The prompts are the same text the Claude learners got, written by `families.mjs prompts` into `families/` before any call.
Answers are graded here by each inventor's own Lean, as before. The spending cap is 1 USD (`families/stage.json`).

- **Phase 1, 72 calls:** for each invention and each family, 2 `veiled`, 2 `foreign` and 5 `scrambled` learners. That is 40
  learners on the scrambled control, the number an outside review asked for before the broken control can be reported.
- **Phase 2:** every scrambled learner that solved half or more is shown its own answer and asked which list block it paired
  each program with. `truePairing` in `families.mjs` rebuilds the shuffle, checked against the prompts. A solver **found the
  pairing** if at least 12 of its 15 pairs are right.
- **A family has learned the languages** if its veiled learners solve at least half of their questions and its foreign
  learners at most one in ten. A family whose veiled learners solve under one in ten is **too weak to tell**, as bench/world
  found for one of them.
- **The scrambled control is broken for a family** if its scrambled learners solve more than one in ten, and that is said
  plainly, with the pairing result beside it.

### Result: too weak to tell, for both companies (2026-12-31)

| | gpt-oss-20b | qwen3-coder-30b |
|---|---|---|
| veiled learners, the result | 0 of 96 | 0 of 96 |
| `foreign` learners, the control | 0 of 96 | 0 of 96 |
| `scrambled` learners, the first control | 0 of 240 | 0 of 240 |
| replies with no text, cut off at the token limit | 34 of 36 | 0 of 36 |

- **By the bar fixed before it ran, both families are too weak to tell:** their veiled learners solve under one in ten. This
  says nothing either way about whether a learner from another company can learn these languages.
- **gpt-oss-20b mostly never answered.** 34 of its 36 calls used all 32,000 output tokens and returned no text. Of the two
  that answered, one gave 12 nulls and the other listed the program blocks back.
- **qwen3-coder-30b answered every time and mostly copied the question.** 323 of its 365 entries that were not null are
  program blocks shown above, and 30 of 36 replies were not the array asked for. Read after the fact in whatever shape they
  came, which is not the frozen grade, they still solve 0.
- **No phase 2:** none of the 40 scrambled learners solved half, so there was no pairing to ask about.
- 72 calls, 0.37 USD of the 1 USD cap (`families/calls-1.json`). Replies are in `families/replies/`, unedited, and
  `families/results.json` is written from them. Grading needs Lean 4.33.1 installed first: without it every program fails.

## Total definitions: it worked (2026-12-31)

All three bars hold: 4 of 4 through the gate, 96 of 96 veiled against 0 of 96 foreign, and 48 of 48 proved. The
`scrambled` arm also ran, by default, and scored 0 of 96: with these languages, learners gave up on it.

### Its rules, fixed before it ran

- **The one change from the first run:** the Lean inventor is told every definition must be total (no `partial def`), and
  the gate refuses one that is not. Four inventors: `gale`, `heath`, `isle`, `juniper`.
- **Then as before:** two veiled and two `foreign` learners for each invention that passes, then one prover for each, with
  the proof step's rules below unchanged.
- **It worked if** at least 3 of 4 pass the gate, veiled learners solve at least half and foreign ones at most one in ten,
  and at least half of the theorems are proved.

## The proof step: it did not work, and why (2026-12-31)

| invention | `partial def` | proved, of 12 | rounds |
|---|---|---|---|
| `ash` | none | **12** | 1 |
| `birch` | 1 | 0 | 4 |
| `cedar` | 2 | 0 | 4 |

- **12 of 36, under the bar of half.** By the rule fixed before it ran, the proof step did not work.
- **Where the language allows it, every program is proved right on every list.** For `ash`, a fresh mind with no tools
  proved all 12 learners' programs equal to the asked behaviour in one try. That includes the lemma that `ash`'s own
  insertion sort equals Lean's merge sort on every list. Lean's kernel checked each one against our statements, with no
  axiom beyond the three usual ones.
- **Where it does not, nothing can be proved, and the provers said so.** `birch` and `cedar` run programs through a
  `partial def`. Lean compiles it, but in the logic it is an opaque constant, so no statement about what it returns can be
  proved. Both provers gave up for exactly that reason and explained it. That is a limit of the language as invented, not
  of the prover.
- **So the gap is in the inventor's instructions, not the method.** The next run asks for total definitions, with no
  `partial def`, and measures what that costs in gate passes and learning. Its rules come first.

## The proof step's rules, fixed before it ran (2026-12-31)

- **What is proved:** for each of the three Lean inventions and each of the 12 questions a veiled learner solved, that the
  learner's program does what was asked on every list: `∀ l : List Int, run "<program>" l = refQk l`. Learner 1's program
  where it solved the question, otherwise learner 2's.
- **The statements are ours.** `refQk` is written by us from `bench/wordless/world.mjs` (`REFS` in `prove.mjs`). A prover
  writes only lemmas and proofs, and every theorem is checked by `theorem check : <our statement> := <its theorem>`, so a
  weaker statement fails.
- **Accepted:** Lean 4.33.1's kernel accepts it, and `#print axioms` names nothing beyond `propext`, `Classical.choice` and
  `Quot.sound`. `sorry`, `admit`, `axiom`, `#eval`, macros and IO are refused before Lean reads the answer.
- **The prover:** one fresh mind for each invention, with no tools, writing one Lean file for all of its theorems. It gets up
  to four rounds, and every round after the first gets Lean's errors from the one before. 12 model calls at most.
- **Expected to be hard:** `birch` has one `partial def` and `cedar` two. Lean says nothing about what a `partial def`
  computes, so a theorem that needs one cannot be proved. How many AI-invented languages can be reasoned about at all is part
  of the result.
- **It worked if** at least half of the theorems are proved, over the three inventions.

## The first control broke

| | Lean | JavaScript, same day |
|---|---|---|
| inventions that passed the gate | 3 of 4 | 2 of 2 |
| veiled learners, the result | 71 of 72 | 48 of 48 |
| scrambled learners, the control | 24 of 72 | 24 of 48 |

- **Bars 1 and 3 hold.** Writing the meaning in Lean cost one invention of four: `dune`'s Lean did not compile, because
  it defined `cond`, a name Lean's core library already has. The languages that passed were as learnable as JavaScript's.
- **Bar 2 fails, in both languages.** The scrambled arm shows each program beside another program's results. That is a
  permutation of the right pairs, and 4 of 10 scrambled learners undid it and solved all 12 questions. In bench/wordless on
  2026-12-24, scrambled learners gave up instead. So with today's model this control no longer separates learning a
  language from solving a matching puzzle, and no learnability number from this task means what it was meant to.
- **So the proof step does not run on this task.** A new control comes first, with its own rules written before it runs:
  results from behaviours that no program in the language computes, so no permutation explains them.
- One model family as inventor and learner. Six inventors, twenty learners.

## The second control, fixed before it ran (2026-12-31)

- **`foreign`:** the same veiled programs, each shown beside what a behaviour from outside the language does to the same
  lists: absolute value, triple, halve, mod 3, rotate, double each entry, max, min and seven pairs of them. None of the 15
  tables matches any program of one to three of the eleven parts on its lists (1,463 programs checked), so no reshuffling of
  the pairs explains them.
- **Two fresh learners for each of the five inventions that passed,** graded as before.
- **It works as a control if** foreign learners solve at most one in ten. If it does, bars 1 to 3 are read again with it in
  place of `scrambled`, and the proof step's rules are written next. If it does not, this style of test is past its ceiling
  for today's model, and that is the result.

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
