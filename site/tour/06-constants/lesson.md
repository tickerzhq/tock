chapter: basics
title: constants
check: ok
rust: pub const FEE_BPS: Bps = 250;
rust: __tock_bps(size, FEE_BPS)
---
`pub const NAME: Type = value;` is a constant and `pub type Name = Type;` is another name for a type, both as in Rust. `Bps` is basis points: 250 means 2.5%.

`bps!(amount, rate)` takes that share of an amount, with overflow checked.

The bare `250` in `trade` doesn't say what it is.

**your move:** add `pub const FEE_BPS: Bps = 250;` at the top of the program, then use `FEE_BPS` instead of `250` in `bps!`.
