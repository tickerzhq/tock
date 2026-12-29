chapter: refusals
title: units
check: ok
rust: amount: USDC
---
`unit USDC = 6;` names a kind of money and its decimals. In the Rust it is a plain `u64`, so it costs nothing to run.

`trade` compares an amount of SOL with a cap in USDC. Both are numbers, so Rust would allow it, and the cap would be off by 1,000 times. tock refuses it, with the code `SHI002`.

**your move:** the amount is meant to be in USDC. Change `amount: SOL` to `amount: USDC`.

That's the tour. To build for real: `cargo install --git https://github.com/tickerzhq/tock`, then `tock new my_program`.
