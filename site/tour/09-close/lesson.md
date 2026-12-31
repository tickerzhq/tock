chapter: accounts
title: close
check: ok
rust: close = admin
---
Closing an account gives back the rent that was paid to keep it. `close = admin` closes it and sends that money to the admin.

`has_one = admin` says the desk's `admin` field must match the `admin` signing, so nobody else can close it.

**your move:** `retire` says it closes the desk but doesn't. Add `close = admin` to the desk's `#[account(...)]`.
