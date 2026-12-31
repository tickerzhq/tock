---
name: tock
description: Write, check and explain tock (.tock) code. Use for .tock files, for a Solana program whose compiler should refuse missing owners, mixed units and lost money, and for a counting rule that turns a CSV or JSON source into one number with a hash.
---

# tock

tock reads `.tock` files and writes plain Anchor 1.2 Rust. Its checks stop bugs that drain money: an account nobody owns, two units added together, money that appears or disappears. A `rule` block is a counting rule and compiles to its words, its hash and its counter.

## Set up

Needs Rust 1.85 or later. `check`, `rule` and `count` need nothing else. `tock build` and `tock test` also need Anchor 1.2 and the Solana CLI.

```sh
cargo install --locked --git https://github.com/tickerzhq/tock
tock demo
```

## Loop

1. Edit the `.tock`. Never edit the `.rs` beside it: it is written from the `.tock`.
2. Run `tock check --json`: one JSON object per problem, with its code, file and line. Exit 0 means it passed, 1 means it did not.
3. On a code such as `SHI001`, run `tock explain SHI001`. It gives the bug, an example and the fix. Fix the cause. Do not add `public` to get past SHI001 unless anyone at all may make that write.
4. When it passes, run `tock expand <file>` and read the Rust before anyone deploys it. A passing check is not an audit.

## Write a program

A `.tock` file is Rust with 41 plain words added so a person can read it: [the table](https://github.com/tickerzhq/tock/blob/main/docs/words.md). If a file fails with SHI011 it was written before December 2026: `tock plain <file> --write` rewrites it.

```tock
declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");

program counter {
    account Counter {
        owner: Pubkey,
        total: u64,
    }

    accounts Add {
        #[account(mut, has_one = owner)]
        counter: Account<Counter>,
        owner: Signer,
    }

    instruction fn add(ctx, amount: u64) -> Result<()> {
        add!(counter.total, amount);
        Ok(())
    }
}
```

`has_one = owner` ties the stored owner to the signer. Without it, any wallet can write the account, and the compiler refuses the file with SHI001:

```tock,fail=SHI001
declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");

program counter {
    account Counter {
        owner: Pubkey,
        total: u64,
    }

    accounts Add {
        #[account(mut)]
        counter: Account<Counter>,
        owner: Signer,
    }

    instruction fn add(ctx, amount: u64) -> Result<()> {
        add!(counter.total, amount);
        Ok(())
    }
}
```

## Count a number

Start from a rule in [`rules/`](https://github.com/tickerzhq/tock/tree/main/rules) and change it. From a checkout:

```sh
tock rule rules/layoffs.tock
tock rule rules/layoffs.tock --emit hash
tock count rules/jobs.tock tests/fixtures/rules/bls-2026-12-13.json --since 2026-01-01 --today 2026-12-13 --json
```

`rule` prints the words a person approves. The hash changes when the rule does. `count --json` gives scaled integers: divide by 10 to the rule's `decimals`. A source revises its past, so say which version of a number the rule means (`vintage`). Matching a count does not make it settle a market.

## Run a program with no install

The experimental language, for exact work such as dates, prices and parsing: JSON in, JSON out, nothing else in reach. The MCP server at `https://tock.tickerz.com/mcp` has `learn_tock`, `run_tock` and `check_tock`. [In your own code and over HTTP](https://tock.tickerz.com/docs/use).

## Read next

- [Every word and where it counts](https://github.com/tickerzhq/tock/blob/main/docs/words.md)
- [Counting rules](https://github.com/tickerzhq/tock/blob/main/docs/rules.md)
- [What is proven, and what is not](https://github.com/tickerzhq/tock/blob/main/docs/proven.md)
- [Language reference in one file](https://tock.tickerz.com/llms.txt)

<!-- site: group=Start slug=agents order=2 title="For your agent" -->
