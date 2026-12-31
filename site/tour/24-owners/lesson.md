chapter: refusals
title: owners
check: ok
rust: has_one = admin
---
The vault stores its `admin`, and an `admin` signs. Nothing says they are the same person, so any wallet can sign as `admin` and change the limit. Cashio lost $52.8 million in 2022 to a check like this one that was missing.

Anchor compiles it. tock refuses it, with the code `SHI001`.

**your move:** tie the two together. Change `#[account(mut)]` to `#[account(mut, has_one = admin)]`.
