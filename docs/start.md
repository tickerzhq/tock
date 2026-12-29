# Get started

tock checks a program before it can lose money, and turns a counting rule into one number with a hash. You can
[try it in a browser](https://tock.tickerz.com/play) first. Nothing to install.

## Install

Needs Rust 1.85 or later.

```sh
cargo install --locked --git https://github.com/tickerzhq/tock
tock demo
```

`tock demo` works offline. It counts a day of real permit filings, takes one away, and shows the count break.

## Your first program

```sh
tock new counter
cd counter
tock check
```

`check` answers `ok`, or says what is wrong, on which line, and how to fix it. `tock explain SHI001` opens the page of a
[check](https://tock.tickerz.com/docs/shi001). `tock expand` shows the Rust your program becomes.

## Your first count

A `rule` says what is counted in words and in code, and `tock` refuses it when the two disagree. Tickerz's own rules are in the
repository:

```sh
git clone https://github.com/tickerzhq/tock
cd tock
tock rule rules/layoffs.tock
tock rule rules/layoffs.tock --emit hash
```

[Counting rules](rules.md) has the rest. Tickerz uses them for jobs, unemployment, inflation and city records.

## Two languages, one name

- **The one you install.** It reads like Rust, in [plain words](words.md), and becomes Anchor Rust or a counter. This is what these
  docs describe.
- **The experimental one.** An AI redesigned it for itself, and it compiles to native code. It draws the logo, speaks in the films and runs
  in [the benchmarks](../bench/compiler/hand/wide). [Change the logo](https://tock.tickerz.com/#run) to try it.

They become one when the second passes every check the first does.

## Give it to your AI

```sh
npx skills add tickerzhq/tock
```

Or paste this into any coding agent: "Set up tock from https://github.com/tickerzhq/tock and read its skill." The skill is
[one page](../skills/tock/SKILL.md).

<!-- site: group=Start order=1 -->
