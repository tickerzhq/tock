chapter: basics
title: accounts
check: ok
rust: pub struct Increment<'info>
---
An instruction lists the accounts it uses. That list is `accounts`, and its name matches the instruction: `fn increment` uses `accounts Increment`. tock adds the lifetimes Anchor wants.

Some names come with their type: `signer` is anyone who signs, `caller` signs and pays the fee, `admin` signs, `payer` pays for new accounts.

**your move:** `increment` has no accounts. Add them above it:

```
accounts Increment {
    #[account(mut)]
    counter: Account<Counter>,
    signer,
}
```
