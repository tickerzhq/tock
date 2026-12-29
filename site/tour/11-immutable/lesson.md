chapter: accounts
title: immutable
check: error
error: is #[immutable]
---
`#[immutable]` on an account means it is written once, when it is created, and never again. The compiler enforces it. Any `mut` on that account, or any write to it, fails to compile.

Sometimes the lesson is the error.

**your move:** break it on purpose. In `accounts Edit`, put `#[account(mut)]` on the line above `print` and read what the compiler says.
