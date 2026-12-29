# Can a search find cheaper keywords than plain English words?

**Barely. The best table a search found saves 0.69% of the tokens on 17 programs (9,381 against 9,446), so tock keeps its plain words.**

Run on 2026-12-14, and again on 2026-12-29 with the same result.

A model pays by the token, so a shorter word for a keyword ought to make programs cheaper. A dialect of tock is a table that gives a keyword another word
at the place where it counts. The search tries words for 29 keywords and 14 Rust forms, one at a time, and keeps the one that makes the 17 programs
shortest, until a whole round changes nothing. Tokens are counted with `o200k_base`.

A table is only accepted if the compiler reads all of its words, makes the same Rust byte for byte from every program that compiled before, and refuses
every program it refused before with the same check.

What came of it:

- **Common words are already one token.** That leaves almost nothing to win.
- **Invented words did not pay.** A file that uses one has to say so in its first line, and that line costs more than the words save.
- **Layout matters more than words.** `optimize.mjs` tries all 256 ways to combine eight choices of layout and wording on six programs. 64 give the same Rust and refuse the
  same seven broken programs, and 50 of those are shorter than where it started.

This ran on the compiler of its day, kept in [bench/old](../old), which still read the slang tock began with. Only what a program costs to read and write was
measured, not whether a model makes more mistakes with it.

```sh
node bench/native/neuralese.mjs    # the search, about 30 seconds
node bench/native/optimize.mjs     # the 256 layouts
```
