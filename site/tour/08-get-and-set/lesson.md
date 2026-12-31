chapter: accounts
title: get and set
check: ok
rust: ctx.accounts.counter.admin = ctx.accounts.payer.key();
---
`set!(counter.admin = value)` writes a field. `get!(payer)` reads an account, so `get!(payer).key()` is its address.

Both expand to `ctx.accounts`, so you never type it yourself.

**your move:** whoever creates the counter becomes its admin. In `create`, before `Ok(())`, add:

```
set!(counter.admin = get!(payer).key());
```
