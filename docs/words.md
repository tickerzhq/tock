# The words

Two minds that share no words invent a signal, understand each other, and teach it to a stranger.
That is [what tock is for](DIRECTION.md), and it needs none of the words below. They are how a person
reads a tock program: 41 of them, each saying what it does, like `program`, `account`,
`instruction fn`, `transfer!` and `rule`. Everything else in a `.tock` file is Rust.

```rust
declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");

program vault {
    account Vault {
        admin: Pubkey,
        balance: u64,
    }

    accounts Withdraw {
        #[account(mut, has_one = admin)]
        vault: Account<Vault>,
        admin,
    }

    instruction fn withdraw(ctx, amount: u64) -> Result<()> {
        set!(vault.balance = get!(vault.balance) - amount);
        Ok(())
    }
}
```

This is the fix from [SHI001](checks/SHI001.md).

## The table

Each word and the position in which it is a keyword. The table is `tock::dialect::WORDS`;
`cargo test` fails if the two disagree.

| word | what it is |
|---|---|
| `program Name { }` | the program, `#[program] pub mod name` |
| `account Name { }` | account data, `#[account] #[derive(InitSpace)] pub struct` |
| `accounts Name { }` | an instruction's accounts, `#[derive(Accounts)]`, lifetimes added for you |
| `event Name { }` | an event, `#[event]` |
| `rule Name { }` | a counting rule, compiled by `tock rule` ([rules.md](rules.md)). Words that disagree with the code fail with SHI009 |
| `allowance Name { }` | an AI agent's allowance, compiled by `tock allowance` to wallet policies. One with no cap fails with SHI008 |
| `errors { }` | your own error codes, in `enum ErrorCode`. tock writes that enum, so a file can't hold its own |
| `unit Name = ...;` | a money unit, `unit USDC = 6;`: `pub type USDC = u64;` and `USDC_DECIMALS`. Mixing two units fails with SHI002 |
| `price Name = ...;` | a price, `price SOL_USDC = 8 USDC / SOL;`: a `u64`. A conversion in the wrong unit or decimals fails with SHI007 |
| `instruction fn` | an instruction that writes an account, or it fails to compile |
| `entry fn` | any instruction |
| `internal fn` | a private helper, not an instruction |
| `declare_id!` | the program's address |
| `get!` | `get!(vault.balance)` reads `ctx.accounts.vault.balance` |
| `set!` | `set!(vault.balance = v)` writes `ctx.accounts.vault.balance` |
| `add!` | `add!(vault.count)` adds one, `add!(x, n)` adds `n`: a checked add |
| `transfer!` | `transfer!(from => to, n, authority)`: an SPL token transfer. Signed by a signer it is money in; signed by an account with `seeds` it is money out, and the signer seeds are written for you |
| `transfer_lamports!` | `transfer_lamports!(a => b, n)`: a System Program transfer. It fails with 0x6 when the payer has too little |
| `mint!` | `mint!(mint => account, n, authority)`: SPL `mint_to` |
| `burn!` | `burn!(account => mint, n, authority)`: SPL `burn` |
| `close!` | `close!(a, b => to)` closes accounts and sends their lamports to `to` |
| `revoke_mint!` | `revoke_mint!(mint, authority)`: nobody can mint again |
| `revoke_freeze!` | `revoke_freeze!(mint, authority)`: nobody can freeze an account again |
| `lamports!` | an account's lamports |
| `require!` | `require!(cond, "msg")`: Anchor `require!`, the message becoming a new error code |
| `require_in!` | `require_in!(key in list)`: fails unless the list has it |
| `forbid!` | fails when the condition is true (0x2) |
| `not_before!` | fails before a Unix timestamp (0x4) |
| `not_after!` | fails after a deadline |
| `fail!` | `return err!`, the message becoming a new error code |
| `err!` | the same error as a value, without the `return` |
| `or_fail!` | `or_fail!(x, "msg")`: the value inside, or the error |
| `log!` | `msg!`, or `emit!` for an event |
| `bps!` | `bps!(amount, 250)`: 2.5% of an amount, multiplied before it is divided |
| `bonding_curve!` | `bonding_curve!(supply, base, slope)`: `base + slope * supply`, overflow checked |
| `compact!` | `compact!(1_234_567)` is `"1.23M"` |
| `panic_handler!` | a panic handler for `--features custom-panic` |
| `#[mints]` | on an instruction: it mints or burns on purpose, so SHI006 does not require its balances to add up |
| `#[owed]` | on an account field: money owed to the program, so SHI006 counts it the other way, and SHI013 asks for the limit on it wherever the caller can raise it |
| `#[immutable]` | on an account: any `mut` on it fails to compile |
| `#[no_logs]` | on an instruction: its logs are left out. Events stay |

A fn that moves money says so in a comment above it: `// moves money`.

Seven accounts need no type, because their name says it: `caller`, `payer`, `admin` and `signer` are
signers, `recipient` receives lamports, and `system_program` and `token_program` are the programs.
Inside `#[account(...)]`, `public` says anyone may write the account on purpose, and `resize = n`
changes its size.

## Where a word is a keyword

A word is a keyword only in the position the table shows:

- `program`, `account`, `accounts`, `event`, `rule`, `allowance`: the word, a name, then `{`.
- `errors`: the word at the start of an item, then `{`.
- `unit`, `price`: the word, a name, then `=`.
- `instruction`, `entry`, `internal`: the word, then `fn`.
- the macros: the word, then `!`.
- `mints`, `owed`, `immutable`, `no_logs`: the only word inside `#[...]`.

Anywhere else it is an ordinary name. Fields called `unit`, `errors` and `program`, an argument
called `unit` and a variable called `errors` compile as they read:

```rust
program names {
    account Book { unit: u64, errors: u64, program: u64 }
    accounts Touch {
        #[account(mut)]
        book: Account<Book>,
    }
    instruction fn touch(ctx, unit: u64) -> Result<()> {
        let errors = get!(book.errors);
        if errors > unit { set!(book.program = unit); } else { add!(book.unit, unit); }
        Ok(())
    }
}
```

The converse matters for review. In a keyword position the word belongs to the language: a call to
`transfer!`, `mint!`, `require!`, `log!` or any other macro in the table is tock's macro, not one
of your own with the same name.

## Older programs

Until December 2026 tock had other words. [old-words.md](old-words.md) lists each one with the
word for it now, and the command that rewrites a file.

<!-- site: group=Language order=10 -->
