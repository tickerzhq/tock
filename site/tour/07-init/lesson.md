chapter: accounts
title: init
check: ok
rust: init,
---
An account doesn't exist until someone pays to create it. `init` creates it.

It needs three more things: `payer` (who pays the rent), `space` (how many bytes: 8 for Anchor's tag plus `Counter::INIT_SPACE`, which tock works out) and `seeds` with `bump`, so the account lives at an address the program can find again.

The compiler says `create` writes nothing, and it's right: without `init`, the counter is only read. Its hint says to use `entry fn`. Not this time.

**your move:** `create` is meant to create the counter. Add `init, ` at the start of the `#[account(...)]` list.
