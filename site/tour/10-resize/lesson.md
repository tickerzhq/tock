chapter: accounts
title: resize
check: ok
rust: realloc = 8+Desk::INIT_SPACE+64
---
Accounts have a fixed size. To add fields later, the account has to grow. `resize = n` makes it `n` bytes, and `payer` pays for the extra room. It becomes Anchor's `realloc`.

`add!(desk.version)` counts the layout up by one, so you can tell old accounts from new ones.

**your move:** make `grow` actually grow. Add `resize = 8 + Desk::INIT_SPACE + 64` to the desk's `#[account(...)]`.
