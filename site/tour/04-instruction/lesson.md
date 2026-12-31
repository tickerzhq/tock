chapter: basics
title: instruction
check: ok
rust: checked_add
---
`instruction fn` is an instruction that writes. `ctx` is always the first parameter, `-> Result<()>` means it can fail, and `Ok(())` means it didn't.

`add!(counter.count)` adds one and `add!(counter.total, 10)` adds ten. Both fail on overflow, because this is money code.

**your move:** `increment` does nothing yet. Add `add!(counter.count);` before `Ok(())`.
