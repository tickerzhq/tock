chapter: rules
title: internal
check: ok
rust: let fee = fee_on(size)?;
---
Not every function is an instruction. `internal fn` is a private helper: no `ctx`, and nobody outside can call it.

`-> Result<u64>` means it returns a `u64` or an error, and `Ok(fee)` returns the value. Call it with `?` so an error stops the instruction.

**your move:** `fee_on` exists but nobody calls it. In `trade`, replace `bps!(size, FEE_BPS)` with `fee_on(size)?`.
