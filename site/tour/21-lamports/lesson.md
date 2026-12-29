chapter: money
title: lamports
check: ok
rust: lamports() >= size
---
`lamports!(account)` is an account's balance in lamports (a billionth of a SOL).

A check can name one of the six fixed errors: `ErrorCode::InsufficientLamports` is code 0x6 in every tock program.

`compact!(n)` writes a number like `1.23M`, for logs.

**your move:** don't let anyone trade more than they hold. Add `require!(lamports!(caller) >= size, ErrorCode::InsufficientLamports);` as the first line of `trade`.
