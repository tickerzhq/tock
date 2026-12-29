# The old words

Until December 2026 `.shi` programs were written in slang. Now a person reads and writes them in one
set of plain words ([words.md](words.md)). A program that still uses an old one is refused with
[SHI011](checks/SHI011.md), which names the word to write.

## Rewrite a file

```sh
tock plain lib.shi           # print it in today's words
tock plain lib.shi --write   # rewrite the file
tock plain programs --write  # rewrite every .shi in a folder
```

Names, comments and layout stay. The Rust a program becomes does the same thing. Three things in it
change, and a client may read them:

- An account that had no type gets its new name (`ser` is `caller`). The command says so for each.
  When the new name is taken, the old one stays with its type written out.
- The error enum is `ErrorCode`. The first six codes keep their numbers and have plain messages.
- Four macros that also wrote a joke to the log no longer do.

The command exits 1 when a word is left that only a person can replace.

## The words

Tested against the tables in `src/old.rs`, the only code that knows these words.

| old | now |
|---|---|
| `stealth_launch` | `program` |
| `frame` | `account` |
| `term_sheet` | `account` |
| `cap_table` | `accounts` |
| `alpha_leak` | `event` |
| `no_cap` | `rule` |
| `pocket_money` | `allowance` |
| `cope` | `errors` |
| `ticker` | `unit` |
| `lock_in` | `instruction` |
| `ape` | `entry` |
| `few_understand` | `internal` |
| `gm` | `declare_id` |
| `this_is_fine` | `panic_handler` |
| `send_it` | `transfer` |
| `full_send` | `transfer_lamports` |
| `kol_promo` | `transfer_lamports` |
| `printer_go_brrr` | `mint` |
| `lp_burned` | `burn` |
| `mint_revoked` | `revoke_mint` |
| `freeze_revoked` | `revoke_freeze` |
| `liquidated` | `close` |
| `layoffs` | `close` |
| `per_my_last_email` | `get` |
| `mark_to_market` | `set` |
| `hostile_takeover` | `set` |
| `number_go_up` | `add` |
| `aura_farm` | `add` |
| `ascend` | `add` |
| `trust_me_bro` | `require` |
| `funds_are_safu` | `require` |
| `fren` | `require_in` |
| `margin_call` | `forbid` |
| `wen` | `not_before` |
| `hodl` | `not_before` |
| `touch_grass` | `not_after` |
| `bags` | `lamports` |
| `probably_nothing` | `log` |
| `its_so_over` | `fail` |
| `rekt` | `fail` |
| `seethe` | `or_fail` |
| `fired` | `panic` |
| `looksmaxx` | `compact` |
| `were_so_back` | `Ok(())` |
| `bundled` | `{ }` |
| `mew` | `()` |
| `bullish` | `unwrap_or_default()` |
| `printer_go_brrr` | `mints` |
| `iou` | `owed` |
| `on_god` | `immutable` |
| `tokenmaxx` | `no_logs` |
| `bull` | `if` |
| `bear` | `else` |
| `mogs` | `>` |
| `diamond_hands` | `true` |
| `paper_hands` | `false` |
| `W` | `Result<()>` |
| `ebitda` | `Result<()>` |
| `deadass` | `pub const` |
| `type_shi` | `pub type` |
| `cuz` | only the message |
| `rent_free` | `init` |
| `golden_parachute` | `close` |
| `graduate` | `resize` |

Accounts that needed no type:

| old | now |
|---|---|
| `ser` | `caller` |
| `exit_liquidity` | `payer` |
| `cabal` | `admin` |
| `anon` | `signer` |
| `kol` | `recipient` |

Removed, with what to write instead:

| old | now |
|---|---|
| `vc_unlock` | write `mint!(mint => account, amount, authority)` |
| `vc_backed` | write `not_before!(unix_time)` in the fn |
| `airdrop` | write `log!("...")`, or delete it |
| `audit` | write `log!("...")`, or delete it |
| `trust_the_dev` | delete it: this check never ran |
| `sell_the_bottom` | write `if price <= worst { ... }` |
| `buy_the_top` | write `if price >= worst { ... }` |
| `rug` | delete it |
| `honeypot` | delete it |
| `insider_trading` | delete it |
| `dev_sold` | delete it |
| `exit_scam` | delete it |
| `ponzi` | delete it |
| `deploy_on_friday` | delete it |

## Reading a record as it was written

A record keeps the words it was written in: a published counting rule, a program in a finished
experiment, a round of the live loop. One path reads them, `tock::old::rewrite`, in memory and only
when asked:

- `--old-words` on any command that reads a `.shi`: `tock rule old.shi --emit hash --old-words`.
- `plain(src)` in the WebAssembly build.

A rule's hash is over its canonical JSON, not its text, so a rule has the same hash in either
spelling. `tests/old.rs` checks that.

These use it:

| who | for what |
|---|---|
| `bench/evolve/check.mjs` | the study's programs, which are written in the old words, checked by today's compiler |
| `site/experiments/compiler.mjs` | the same study, and the recorded answers of the syntax study, in the WebAssembly build |
| `site/src/lib/server-compile.ts` | a shared program at `/p/<code>` and rounds of the live loop from before the change |
| `site/src/components/Playground.tsx`, `TourLesson.tsx`, `ProgramViews.tsx` | a share link, a saved draft, a saved lesson or a program link from before the change, opened in today's words |
| `site/scripts/sync.mjs` | the benchmark's programs, to prove the site's copy of its renderer against the compiler |
| `film/data.mjs` | the rounds of the live loop the film shows |

These do not. They run the compiler they were made with, so their results can be made again:

| who | which compiler |
|---|---|
| `bench/native`, `bench/evolve/teach.mjs` | `bench/old/tock.wasm`, the last build that read the old words. `tests/old.rs` pins its sha256 |
| `bench/teach` | built from the commit `bench/teach/compiler.sh` names. `bench/old/teach.sh` grades it again on the rules of that commit |
