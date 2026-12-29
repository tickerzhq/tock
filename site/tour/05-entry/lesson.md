chapter: basics
title: entry
check: ok
rust: pub fn peek(ctx: Context<Peek>)
---
`instruction fn` promises a write. If none of its accounts can be written, it doesn't compile.

For an instruction that only reads, use `entry fn`. `get!(counter.count)` reads a field, and `log!` writes to the program's log, like `msg!`.

**your move:** `peek` only reads. Change `instruction fn` to `entry fn`.
