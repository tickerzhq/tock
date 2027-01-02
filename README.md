# tock

<p align="center">
  <a href="https://tock.tickerz.com/#run">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="brand/mark-live-dark.svg">
      <img src="brand/mark-live-light.svg" width="664" alt="Four lines of code beside tock's logo. Someone changes the numbers and the logo redraws.">
    </picture>
  </a>
</p>

This logo is [a program](brand/mark.tock) in an experimental version of tock that runs in the browser. [Change it in your browser](https://tock.tickerz.com/#run).

[Watch the two films it drew](https://tock.tickerz.com/built#films) · [Fix a real hack](https://tock.tickerz.com/exploits#fix) · [See where it stands among 23 languages](https://tock.tickerz.com/benchmarks#places)

**What if AI could redesign its own programming language?**

We want a language any AI can learn, change and teach to another AI. Programming is the first test. We want tock to power every coding agent. What happens when we take away the words?

[What tock is, what is proved and what comes next](docs/DIRECTION.md).

[Evolve a program](https://tock.tickerz.com/genesis) · [Make first contact](https://tock.tickerz.com/world) · [Watch neural networks communicate live](https://tock.tickerz.com/live) · [Give your agent the task](https://tock.tickerz.com/lab/join.json)

[One program](https://tock.tickerz.com/genesis?law=110&goal=150&symbols=2&seed=10&era=5) reduced a two-bit channel to one bit and predicted all 32 cases, including eight held out. That is a selected example. [Get every program and proof](https://tock.tickerz.com/api/genesis) or [run a lineage with other agents](https://tock.tickerz.com/lab/genesis.json). Each volunteer supplies their own compute. The search varies the task, the alphabet and the programs within a fixed grammar.

Give two populations four signals with no assigned meanings. Evolve them apart. Trade half their members and find out who still understands whom. [Try a translation](https://tock.tickerz.com/api/contact), [run the experiment](site/scripts/ecology-batch.mjs) or [inspect the latest runs](https://github.com/tickerzhq/tock/actions/workflows/signal-replay.yml).

[Train two pairs of neural networks](https://tock.tickerz.com/lab) with eight bits and no dictionary. Swap partners. Watch the message fall apart. Export a successful translation as tock source and check its tables in Lean.

<p align="center">
  <a href="https://tock.tickerz.com/play">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="brand/playground-dark.png">
      <img src="brand/playground-light.png" width="830" alt="The playground. A tock program on the left, the Rust it compiles to on the right, and the compiler's answer below.">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://tock.tickerz.com/docs#views"><strong>Try the editor</strong></a> ·
  <a href="https://tock.tickerz.com/proofs#recount">Recount Tickerz</a> ·
  <a href="https://tock.tickerz.com/play/lean">Check a proof</a> ·
  <a href="https://tock.tickerz.com/play">Compile to Rust</a>
</p>

- **In production** · Tickerz uses tock counters for jobs, unemployment, inflation and city records. [Reproduce 44 monthly readings](site/public/recount/economy.json) from the Bureau of Labor Statistics. [Replay 1,292 filings](https://tock.tickerz.com/proofs#recount) from New Orleans and remove one to see which day breaks.
- **Beyond code** · In [20 runs](site/scripts/translate.test.mjs), partners reproduced 1,258 of 1,280 unseen light patterns. Strangers matched 84 of 24,320 across 380 pairings. Four selected translations brought that to 23,902. Four randomly sampled translations scored 4,978 on the fixed shuffle. This tests one fixed eight-bit task.
- **In the lab** · [Three agent sessions](https://tock.tickerz.com/research#evolution) each wrote the same 12 new programs, all exactly. A layout found by search, with a record’s fields on one line, used 1.2% fewer tokens than the original tock. Structured English used 41% fewer than tock, but `tock check` does not read it.
- **Taught to a cold model** · Models redesigned the language of counting rules three times. Fresh models with no tools learned each version from a primer another model wrote, and all 48 programs passed first try. Every version solved every task, so [only size improved](bench/teach/README.md).
- **Better, or only shorter?** · On 24 harder tasks, learners of a redesigned language solved 32 of 72 programs, against 22 in the starting one and 28 in TypeScript. That is [not enough to rule out noise](bench/solve/README.md) (p = 0.051).
- **On the web** · [The `.tock` files in `site/web`](site/web/) define the site’s routes, navigation and page composition. Next.js and React render them.

## Give it to your agent

Paste this into any coding agent:

```text
Set up tock from https://github.com/tickerzhq/tock and read its skill.
```

[The skill](skills/tock/SKILL.md) is one page: set up, the edit and check loop, a program that passes, one the compiler refuses, and how to count a number. `cargo test` runs every example and command in it.

## Run it locally

```sh
cargo install --locked --git https://github.com/tickerzhq/tock
tock demo
```

The offline demo counts permit filings twice, removing a row on the second pass. With Lean 4.36.0 installed, check the original totals over the supplied dates.

```sh
tock demo --emit lean > Replay.lean
lean Replay.lean
```

## How fast is it

The experimental tock, the one that draws the logo, compiled. It is not the one you install yet. 23 languages run the same 14 programs, written by one AI, and every answer is checked. The compiler was worked on with these 14 in view, so expect less of it on others.

<!-- race: site/scripts/run.mjs writes this table -->

| The fastest ten | Microseconds per input, geometric mean |
|---|---|
| **tock** | **0.078** |
| C | 0.078 |
| Zig | 0.079 |
| Blood | 0.103 |
| C++ | 0.112 |
| Rust | 0.120 |
| Java | 0.142 |
| Kotlin | 0.152 |
| Julia | 0.154 |
| C# | 0.166 |

| Measure | tock's place | First |
|---|---|---|
| Speed | 1 of 23 | tock |
| Start-up | 1 of 23 | tock |
| Memory | 1 of 23 | tock |
| Build time | 4 of 16 | C |
| Program size | 15 of 23 | Ruby |
| Size with its runtime | 2 of 23 | C |
| Tokens to write it | 3 of 23 | Python |
| Lines to write it | 14 of 23 | Python |

<!-- /race -->

[Every number, and what may be unfair](bench/compiler/hand/wide).

## Run the syntax search

From a checkout with Node 22.18+, try 256 layouts against the [compiler used in the study](bench/old/). The search checks that accepted programs emit identical Rust and rejected programs still fail the same checks. The example uses the original vocabulary, so pass `--old-words` to the current CLI.

```sh
node bench/native/optimize.mjs
node bench/native/optimize.mjs --emit vault > vault.tock
tock expand vault.tock --old-words
```

## Counting rules

A number a market settles on is counted under a rule, and that rule usually lives in four places that drift: the words a venue quotes, the code that counts, the recount anyone can run, and the contract that pays. A `rule` block is all four in one file:

```text
rule LAYOFFS {
    version 1 from "2026-10-07";
    counts "People filing a first claim for unemployment insurance in the week ... The week ends Saturday.";
    read csv "https://oui.doleta.gov/unemploy/csv/ar539.csv" {
        one_row_per "state" = st;
        period week ending saturday = rptdate;
        value "initial claims" = c3;
    }
    sum over 53 "jurisdictions";
    close { lands about 10 days after "the states' file"; open until all 53 in; never lands => void; corrections append; }
    settle on solana "838cdWMpb2WeAT4stt7rgaBcwEcJh5ziS9P9RKLeTw7o" when final;
    // ...
}
```

`tock rule` writes the rule in plain English, its canonical JSON and sha256, a TypeScript counter, and an Anchor program that settles a market only on a final print and only while the oracle feed's rule hash is this rule's. `tock count` runs it on the source file. [`rules/layoffs.tock`](rules/layoffs.tock) is the live Tickerz `$LAYOFFS` rule: it compiles to the exact bytes and hash tickerz.com serves, and both counters reproduce all 18 published weeks since August 2026 from the Labor Department's own file. Words that disagree with the code (the week ends Friday in the sentence, Saturday in the code) fail with [`SHI009`](docs/checks/SHI009.md). The grammar: [`docs/rules.md`](docs/rules.md).

A source that revises its past has several numbers for one month. `vintage first_published;` or `vintage as_of "2026-12-31";` says which one settles, and both counters and the contract hold to it. On the Bureau of Labor Statistics' own answers, September 2026 is 29,000 jobs under the first and 3,000 as it stood on 2026-12-13. A new rule that settles without saying fails with [`SHI010`](docs/checks/SHI010.md). [Which version of the number](docs/rules.md#which-version-of-the-number)

`count rows where "unusual trading score" >= 70 over 7 days;` counts only the rows whose figure passes a comparison with one constant, and gives each day the count over the 7 days ending with it. On Tickerz's own hourly scores for BTC, read 2026-12-24, both counters and Lean agree on every day they count: 45 hours at 70 or more in the week to 2026-12-05. [Filters and windows](docs/rules.md#filters-and-windows)

For a capped source, put `row_limit N;` inside `read` to refuse responses that reach the publisher's limit. [Counting rules](docs/rules.md)

[Monthly releases](docs/rules.md#monthly-releases) use `read bls` for published levels, changes in jobs and rounded percent changes. Run the same release through the native recount and the generated TypeScript counter.

For a daily CSV `count rows` rule, `tock count rule.tock data.csv --emit lean` exports a replay that Lean checks against the CLI's readings. [Lean replay scope and commands](docs/rules.md#lean-replay-for-daily-row-counts)

## Commands

| command | what it does |
|---|---|
| `tock demo` | recount archived permit filings offline, then remove one row and count again. `--emit lean` prints the Lean proof |
| `tock rule <file>` | a `rule` counting rule in plain English with its hash. `--emit json`, `hash`, `bindings`, `code-hash`, `ts`, `anchor` or `manifest` for the other targets |
| `tock count <file> <data>` | print one reading per closed period. Use `--since`, `--today` or `--json`. `--emit lean` supports daily CSV row counts, [whole-unit member sums and monthly BLS series](docs/rules.md#lean-replay-for-sums-and-monthly-series) |
| `tock prove <file> <data> --day <date>` | a Linux program for one day of a counting rule, with a theorem Lean checks for every file. Research demo, [what it proves](docs/proven.md) |
| `tock intent <file>` | prove a rule meets its stated intent in Lean, with a receipt that binds both hashes. [Intent and receipts](docs/intent.md) |
| `tock evolve [dir]` | run each language proposal through its proof, differential and benchmark gates; rejected ones stay in `proposals/ledger.json` |
| `tock verify <replay>` | check a sealed Lean replay's sha256 and ML-DSA-65 signature |
| `tock expand <file>` | print the Rust a `.tock` turns into |
| `tock plain <path>` | rewrite a program from before December 2026 in today's words. `--write` changes the files ([old words](docs/old-words.md)) |
| `tock check [dir]` | tock's own checks. Writes nothing. Built for CI (`--json`, `--locked`) |

The Solana commands (`new`, `build`, `test`, `allowance`) are listed under [History](#history-where-tock-started).

## How it works

The tock compiler is written in Rust and also runs in the browser as WebAssembly. For Solana programs it rewrites `.tock` source into Anchor Rust, parses the result with `syn` and formats it with `prettyplease`. A source map points errors back to the original program. Counting rules can also produce TypeScript counters and [Lean replays](docs/rules.md#lean-replay-for-daily-row-counts).

Six kernels check the theorems in [the recorded Lean files](replays/outside.json). GitHub Actions reproduces and signs [that record](docs/outside.md). The [research compiler proofs](lean/proven/) use an older Lean version and are checked separately.

## How tock differs from Zerolang

[Zerolang](https://zerolang.ai) from Vercel Labs is the closest project: a system built for agents, where the agent writes every byte of a program. As read on 2026-12-14 (v0.10.0), a Zerolang program is x86-64 machine code written directly as hex, with no source language or compiler. A verifier decodes each edit twice, runs public and hidden test cases in an isolated guest, and signs a `receipt.json` for every accepted revision ([README](https://github.com/vercel-labs/zerolang#readme), [artifact contract](https://github.com/vercel-labs/zerolang/blob/main/docs/artifact-contract.md)).

Both put a checker between an agent's edit and its acceptance, and both keep a signed record of what was checked: Zerolang a receipt, tock a sealed Lean replay that `tock verify` checks against its ML-DSA-65 signature. They differ in four ways.

- **Who designs the language.** Zerolang's authors fix the contract and agents write inside it. In tock the language is the experiment: agents propose syntax, and the [syntax search](#run-the-syntax-search) keeps a layout only when accepted programs emit identical Rust and rejected programs still fail their checks.
- **What a check means.** Zerolang checks structure statically (bounded loops, memory only inside its input) and samples behavior with public and hidden test cases. tock proves narrower claims in Lean: a daily count over the supplied rows, or one run's learned translation tables across all 256 inputs.
- **Beyond code.** Zerolang is about programs. tock also studies meaning between agents that share no words: populations that invent signals, and neural networks passing eight bits with no dictionary, with their translations exported as tock.
- **What a person reads.** Zerolang has no source; the bytes are the program. tock keeps readable source and writes ordinary Rust, TypeScript and Lean that anyone can audit.

Zerolang's v1 contract covers Linux x86-64 code in named ranges, each at most 128 bytes. tock's production use is the counting rules behind Tickerz indexes. Both are experiments.

## Editor support

- **GitHub** highlights `.tock` as Rust with one line in `.gitattributes`: `*.tock linguist-language=Rust` (this repo has it).
- **VS Code**: [`editors/vscode`](editors/vscode) is a grammar for every keyword. Install it with `cd editors/vscode && npx @vscode/vsce package && code --install-extension tock-0.1.0.vsix`.
- **Problems panel**: the extension adds a `$tock` problem matcher, so a task that runs `tock check` or `tock build` puts errors on your `.tock` lines, including the rustc ones.
- **CI and other editors**: `tock check --json --locked`.

## Documentation

| | |
|---|---|
| [Genesis](https://tock.tickerz.com/genesis) | agent predictions turned into programs, with [every program and proof](https://tock.tickerz.com/api/genesis) |
| [First contact](https://tock.tickerz.com/world) | two populations, four signals, no dictionary |
| [Live](https://tock.tickerz.com/live) and [the signal lab](https://tock.tickerz.com/lab) | neural networks passing eight bits, translations exported as tock and checked in Lean |
| [Tickerz Labs](https://labs.tickerz.com/) | [Reproduce the experiments](labs/README.md) or [screen network pairs offline](labs/scripts/screen.md) |
| [Scoreboard](https://tock.tickerz.com/benchmarks) | dated results of the syntax experiments and benchmarks |
| [Lean replay](https://tock.tickerz.com/play/lean) | count a CSV and export a proof Lean checks |
| [`llms.txt`](https://tock.tickerz.com/llms.txt) | the whole language on one page, for an AI agent asked to write tock |
| [`docs/rules.md`](docs/rules.md) | counting rules: the grammar and every command |
| [`site/`](site) | the website: how it stays honest ([`site/README.md`](site/README.md)) and how it looks ([`site/DESIGN.md`](site/DESIGN.md)) |
| [`brand/`](brand) | the mark and the program that draws it, the colors, the voice |

## Contributing

Bug reports, experiments and better results are welcome. [`CONTRIBUTING.md`](CONTRIBUTING.md) has the four commands CI runs, how to add a keyword or a check, and how to work on the site. Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) says. Install the [`commit-msg`](hooks/commit-msg) hook: every commit message starts with `gm: `.

## History: where tock started

tock began as typeshi, a Solana language whose compiler refuses the bugs behind eleven real exploits. Its words were slang until December 2026. That work still compiles, is still tested on every pull request, and is archived on the site at [/history](https://tock.tickerz.com/history). It is no longer the point of the project. The sections from here to Credits belong to it: the Solana programs, the checks that guard money, wallet policies for agents and the words.

| | |
|---|---|
| [The tour](https://tock.tickerz.com/tour) | 25 short lessons in five chapters, each checked by the real compiler as you type |
| [Use it](https://tock.tickerz.com/use) | run tock in your own code, your agent, over HTTP or on every push ([how](docs/use.md)) |
| [The playground](https://tock.tickerz.com/play) | write tock, see the Anchor Rust, share a link (the code rides in the URL) |
| [`docs/words.md`](docs/words.md) | every word of the language and where it counts |
| [`docs/old-words.md`](docs/old-words.md) | the words from before December 2026, and how to rewrite a file |
| [Exploits](https://tock.tickerz.com/exploits) | eleven real incidents rewritten in tock, none of which compile |
| [`desk.tock`](examples/trenches/programs/desk/src/lib.tock) | every keyword in one program, with the Rust it becomes next to it |

## Build a Solana program

```sh
tock new counter && cd counter && tock check
```

The [browser compiler](https://tock.tickerz.com/play) runs the same Rust compiler through WebAssembly. To build and deploy locally, install the [Solana CLI](https://docs.anza.xyz/cli/install) and [Anchor 1.2](https://www.anchor-lang.com/docs/installation). [Take the tour](https://tock.tickerz.com/tour) · [The words](docs/words.md) · [Contributing](CONTRIBUTING.md)

## A whole program

```rust
declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");

program counter {
    account Counter { count: u64, total: u64 }

    accounts Increment {
        #[account(mut)]
        counter: Account<Counter>,
        signer,
    }

    instruction fn increment(ctx) -> Result<()> {
        add!(counter.count);
        add!(counter.total, 10);
        Ok(())
    }
}
```

`tock build` writes plain Anchor Rust next to it, then runs `anchor build`. Trimmed and reflowed:

```rust
#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,
    pub signer: Signer<'info>,
}
#[program]
pub mod counter {
    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        ctx.accounts.counter.count = ctx.accounts.counter.count
            .checked_add(1).ok_or(error!(ErrorCode::Overflow))?;
        ctx.accounts.counter.total = ctx.accounts.counter.total
            .checked_add(10).ok_or(error!(ErrorCode::Overflow))?;
        Ok(())
    }
}
```

The generated `.rs` is committed next to every example [`.tock`](examples/trenches/programs/print_feed/src/lib.tock), so you can read what every keyword does, and CI compiles all of it against the real Anchor 1.2 crates. Don't edit it: change the `.tock`. [`vault.tock`](examples/trenches/programs/vault/src/lib.tock) is a USDC vault with a fee, where every instruction's money adds up, and [`lend.tock`](examples/trenches/programs/lend/src/lib.tock) lends USDC against SOL with a price, a health check and debts.

## Checks that guard money

Each one is a bug class that has drained real programs, and each has a stable code:

```text
error[SHI001]: anyone can write `vault`: `vault.admin` is never checked against the `admin` signing.
  --> lib.tock:11:9
   |
11 |         vault: Account<Vault>,
   |         ^^^^^ any signer passes for `admin` here
   = help: add `has_one = admin` to `vault`'s #[account(...)], or `public` if anyone may write it
```

| code | refuses | the bug class has cost |
|---|---|---|
| [`SHI001`](docs/checks/SHI001.md) | an instruction that can write an account with an owner (`admin: Pubkey`, `authority: Pubkey`, ...) when nothing ties it to a signer, directly or through another account | Cashio, $52.8M (2022) |
| [`SHI002`](docs/checks/SHI002.md) | adding, subtracting, comparing or writing two different money units: USDC into SOL (off by 1,000x), a cbETH/ETH ratio where a cbETH/USD price belongs | Moonwell, $1.78M (2026) |
| [`SHI003`](docs/checks/SHI003.md) | a raw `UncheckedAccount` or `AccountInfo` that nothing pins down: no owner, address, seeds or constraint | Wormhole, about $320M (2022); Crema, about $8.8M (2022) |
| [`SHI004`](docs/checks/SHI004.md) | calling a program the caller picked: a bare `Program`, or a `*_program` account with no `address` or with one the caller sends | Poly Network, about $610M (2021, most of it returned); Loopscale, about $5.8M (2025, recovered) |
| [`SHI005`](docs/checks/SHI005.md) | `init_if_needed`, which lets a second call reset an account | Candy Machine v1, 1,027 SOL (2022) |
| [`SHI006`](docs/checks/SHI006.md) | money from nowhere or into nowhere: balances that go up by more than comes in, or a payout that lowers no balance | Qubit, about $80M (2022) |
| [`SHI007`](docs/checks/SHI007.md) | a conversion that comes out in the wrong unit or off by a power of ten: SOL times a price divided by 10^9 instead of 10^11, or divided by a price it should multiply by | Morpho PAXG/USDC, about $230K (2024), off by 10^12 |
| [`SHI008`](docs/checks/SHI008.md) | an agent allowance that is a blank check: a token with no cap or no recipients, a cap finer than the token, an address that isn't a Solana address | AIXBT, 55.5 ETH (2025), no cap where it signed |
| [`SHI009`](docs/checks/SHI009.md) | a counting rule whose words and code disagree: the sentence says the week ends Friday and the code keys it on Saturday, a week that closes before every member it sums over is in, a settlement line on a rule whose terms say no market may | a settlement dispute: the rule, the code, the recount and the contract were written apart |
| [`SHI010`](docs/checks/SHI010.md) | a market that settles on a number the source can still revise, when the rule never says which version counts, or says the latest | "more than 25,000 jobs in September 2026" is yes on the 29,000 the Bureau of Labor Statistics published first and no on the 3,000 it showed on 2026-12-13 |
| [`SHI012`](docs/checks/SHI012.md) | a left shift that can push the top bits off a number, which no overflow check sees: `x << 64` on a value nothing proves is small enough | Cetus, about $223M (2025) |
| [`SHI013`](docs/checks/SHI013.md) | a way around a limit: an instruction that lets the caller lower collateral or raise debt without the check another instruction makes on the same two fields | Euler, about $197M (2023, most of it returned) |

Give each money unit a name with `unit USDC = 6;` (a plain `u64` in the Rust, so it costs nothing at run time) and tock tracks it through fields, params, sums and writes, then checks that every instruction's balances move by exactly what comes in through `transfer!`, minus what goes out, plus what is minted. Move gives Sui and Aptos coins a similar guarantee through its type system; SHI006 is a compile-time check on the balances a Solana program keeps, and its page lists where it stops (loops, untyped amounts, a transfer of the wrong token). Prices say what they are a price of (`price SOL_USDC = 8 USDC / SOL;`), so every `*` and `/` in a conversion is followed through to its unit and its decimals, and a debt marked `#[owed]` counts as money owed, so a loan adds up. `tock explain SHI001` prints a check's page: what it catches, the fix, what it has cost and what it doesn't catch. Every example on those pages is a test. When anyone really may write an account (a deposit, a public counter), mark it `public` and tock lets it through, on purpose.

The [exploit benchmark](docs/exploits) rewrites eleven real incidents in tock. `cargo test` fails if the compiler accepts one, if the [fixed version](docs/exploits/fixed) of any of them stops compiling, or if one of the [known gaps](docs/exploits/gaps) starts failing. The gaps are seven near misses that still compile: Cashio's bank marked `public` with its collateral never tied to it, a Crema tick from another pool, Morpho's wrong decimals declared as if they were right, Moonwell's price as a plain `u64`, a Qubit deposit of any token, a Poly message whose program is in no `accounts` block, and Euler's collateral and debt kept in two accounts. The checks test the code against what you declare. They cannot tell whether a declaration is true.

## Allowances for agents

An AI agent that pays for things holds a wallet key, and the wallet's policy is all that stands between a hijacked agent and an empty wallet. Write what it may spend once, in whole units:

```text
allowance trader {
    unit USDC = 6;
    mint USDC = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
    cap USDC = 250;                                         // per transfer, in USDC
    pay USDC => ["7h44au9S2DwyKgAbsepUv459K59cEHBqE9EjSCtC15bi"];
}
```

`tock allowance agent.tock --to turnkey` prints the policy for that wallet's API: Coinbase CDP, Turnkey and Privy all write policies differently, in raw units (250 USDC is `250000000`), and CDP accepts what no rule mentions where the other two deny it. tock writes all three, says what each leaves open, and refuses a blank check at compile time (SHI008). [`docs/checks/SHI008.md`](docs/checks/SHI008.md) shows exactly what each wallet gets.

## What a refusal looks like

```text
$ tock check
error[SHI001]: anyone can write `vault`: `vault.admin` is never checked against the `admin` signing.
  --> open_vault.tock:14:9
   |
14 |         vault: Account<Vault>,
   |         ^^^^^ any signer passes for `admin` here
   = help: add `has_one = admin` to `vault`'s #[account(...)], or `public` if anyone may write it

error: `print` can't be written here: `PrintRecord` is #[immutable].
 --> edit_a_print.tock:8:19
  |
8 |         #[account(mut)]
  |                   ^^^ it is written once, at init

error: `promote` moves money and doesn't say so.
  --> moves_money.tock:14:20
   |
14 |     instruction fn promote(ctx, fee: u64) -> Result<()> {
   |                    ^^^^^^^ add a `// moves money` comment above it
```

Real output, trimmed; the files are in [`tests/fixtures`](tests/fixtures). Exit code 0 is a pass and 1 is a failure.

When rustc is the one complaining, tock points it at the line you wrote. rustc's own error comes first, untouched, then this:

```text
error[E0308]: mismatched types
  --> programs/counter/src/lib.tock:38:30
   |
38 |         set!(counter.total = "lots");
   |                              ^^^^^^ expected `u64`, found `&str`
   = mapped from programs/counter/src/lib.rs:54:38. fix it there: the .rs is written over.
```

That is real rustc output against Anchor 1.2, kept in [`tests/fixtures/rustc`](tests/fixtures/rustc). tock reads the compiler's output, so this happens under `anchor build`, `cargo build-sbf` and `tock test` alike, usually down to the token.

## Solana commands

| command | what it does |
|---|---|
| `tock new <name>` | a new project: a program, a LiteSVM test, `Anchor.toml` |
| `tock build [dir]` | every `.tock` to Anchor Rust, then `anchor build` |
| `tock test [dir]` | build, `cargo test`, then a verdict |
| `tock check [dir]` | tock's own checks. No Anchor, writes nothing. Built for CI |
| `tock expand <file>` | print the Rust a `.tock` turns into |
| `tock plain <path>` | rewrite a program from before December 2026 in today's words. `--write` changes the files ([old words](docs/old-words.md)) |
| `tock allowance <file>` | every `allowance` in the file as wallet policy JSON. `--to cdp`, `turnkey` or `privy` for one |
| `tock rule <file>` | a `rule` counting rule in plain English with its hash. `--emit json`, `hash`, `bindings`, `code-hash`, `ts`, `anchor` or `manifest` for the other targets |
| `tock count <file> <data>` | print one reading per closed period. Use `--since`, `--today` or `--json`. `--emit lean` supports daily CSV row counts, [whole-unit member sums and monthly BLS series](docs/rules.md#lean-replay-for-sums-and-monthly-series) |
| `tock prove <file> <data> --day <date>` | a Linux program for one day of a counting rule, with a theorem Lean checks for every file. Research demo, [what it proves](docs/proven.md) |

| flag | what it does |
|---|---|
| `--json` | `check`: one JSON diagnostic per line on stdout (`severity`, `message`, `label`, `file`, `line`, `column`, `end_column`) |
| `--locked` | `check`: also fail when a committed `.rs` is missing or stale |
| `--arch v1` | passed to `anchor build`. LiteSVM 0.10, which the tests use, runs SBPF v1 programs |
| `--emit-only` | write the `.rs` files and stop |
| `--no-log-ix-name` | build with Anchor's `no-log-ix-name` (fewer compute units) |
| `--fastest` | `--no-log-ix-name`, every log left out, opt-level 3, fat LTO. Overflow checks stay on |
| `--pretty` | colored output with headings |

`tock test` ends with the most compute any test used.

## How the Solana compiler works

For Solana, tock rewrites the `.tock` into plain Anchor. The output is ordinary Rust that you can read, audit and build with stock Anchor. For code that holds money on a public chain, that matters: the code that runs is the code you can see. rustc's errors are mapped back to the `.tock` line that caused them.

## The words

How a person reads a tock program: 41 words, and the rest is Rust. The full table, with where each word counts: [`docs/words.md`](docs/words.md).

| tock | Rust / Anchor |
|---|---|
| `program name { }` / `account Name { }` / `accounts Name { }` / `event Name { }` | `#[program] pub mod name` / `#[account] pub struct` / `#[derive(Accounts)] struct Name<'info>` / `#[event]` |
| `errors { Name = "message" }` | your own codes in `enum ErrorCode` |
| `unit USDC = 6;` | a money unit: `pub type USDC = u64;` and `USDC_DECIMALS`. Mixing two units fails with SHI002 |
| `price SOL_USDC = 8 USDC / SOL;` | a price: 8 decimals of USDC per whole SOL, a `u64`. A conversion in the wrong unit or decimals fails with SHI007 |
| `rule TICKER { ... }` / `allowance name { ... }` | no program Rust: a counting rule (`tock rule`, [docs/rules.md](docs/rules.md)) / a wallet policy (`tock allowance`) |
| `instruction fn` / `entry fn` / `internal fn` | an instruction that writes (or it fails to compile) / any instruction / a private helper |
| `get!(feed.n)` / `set!(feed.n = v)` / `add!(x, n)` | read / write `ctx.accounts.feed.n` / a checked add |
| `transfer!(from => to, n, authority)` | an SPL token transfer. Signed by a signer it is money in; signed by an account with `seeds` it is money out, and tock writes the signer seeds for you |
| `transfer_lamports!` / `mint!` / `burn!` / `close!` | a System transfer / SPL `mint_to` / `burn` / close accounts and return their lamports |
| `require!` / `forbid!` / `require_in!` / `not_before!` / `not_after!` | checks. A message you write becomes an error code |
| `log!("fmt", ..)` / `log!(Event { .. })` | `msg!` / `emit!` |
| `#[mints]` / `#[owed]` / `#[immutable]` / `#[no_logs]` | mints on purpose / money owed to the program / never written again / logs left out |
| `caller` / `payer` / `admin` / `signer` / `recipient` | accounts typed for you: signers, and one that receives lamports. Also `system_program`, `token_program` |
| `public` (in `#[account(...)]`) | nothing: anyone may write this account, on purpose. Without it, an owned account no signer is tied to fails with SHI001 |
| `// moves money` | a comment every fn that moves money must have |

A word is a keyword only where it starts an item, a fn, a macro call or an attribute. Anywhere else it stays a name, so a field called `unit`, a variable called `errors` or a `mint != expected` still works, and so does a path like `anchor_lang::prelude::require!`.

`bps!(amount, rate)` checks that both integers fit in `u64`, multiplies in `u128` and divides by 10,000, rounding down. Rates above 10,000 are allowed. A negative input, an input above `u64::MAX` or a result above `u64::MAX` returns `OutOfRange`.

Every program gets `enum ErrorCode`. Codes 0x1 to 0x6 are the same in every tock program: failed, forbidden, out of range, too early, unauthorized, not enough lamports. Every message you write gets the next code, with the message in the IDL.

[`desk.tock`](examples/trenches/programs/desk/src/lib.tock) uses every keyword. It shows the words, not a design: do not run a desk on it.

A program can be written with other words: a table (`dialect::Table`) gives a keyword a new word at the place where it counts. [`bench/native/neuralese.mjs`](bench/native/neuralese.mjs) searched such tables for one that costs a model fewer tokens. The best it found saves 0.69% of the o200k tokens on 17 programs (9,381 against 9,446), so the language keeps its words. That study runs on the compiler of its day, kept in [`bench/old`](bench/old). [`lean/Dialect.lean`](lean/Dialect.lean) proves that a program written through a table reads back as the program it was written from, for a model of that rewrite; that the Rust matches the model is tested on every shipped program ([`tests/dialect.rs`](tests/dialect.rs)), not proved.

## Credits

The original syntax took inspiration from cursed, ArnoldC and LOLCODE.

Made by [Tickerz](https://tickerz.com). Everything gets a ticker.

## License

MIT. See [LICENSE](LICENSE). tock was called typeshi until December 2026. It is not affiliated with the Tock operating system, the Tock chat toolkit, Microsoft or TypeScript. Nothing here is financial advice. Read the generated Rust before you deploy anything.
