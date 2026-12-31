chapter: basics
title: account
check: ok
rust: pub total: u64
---
A program keeps its state in accounts. `account` describes what one holds. tock turns it into an Anchor `#[account]` struct and works out its size for you.

Every field is public. You never write `pub`.

**your move:** add a second field, `total: u64`, to `Counter`. Watch it show up in `lib.rs`.
