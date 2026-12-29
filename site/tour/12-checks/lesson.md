chapter: rules
title: checks
check: ok
rust: require!(
---
`require!(condition, "message")` stops the instruction unless the condition holds.

Your message becomes an error code. tock names it and adds it to `enum ErrorCode`, the program's list of errors, after the six every program has.

**your move:** reject empty trades. Add `require!(size > 0, "zero is not a trade");` as the first line of `trade`. Then find `ZeroIsNotATrade` in `lib.rs`.
