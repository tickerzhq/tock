chapter: money
title: mint
check: ok
rust: mint_to(
---
Tokens on Solana are SPL tokens. A mint makes them and a token account holds them. `mint!(mint => tokens, amount, admin)` mints `amount` new tokens into `tokens`, signed by `admin`.

`burn!` destroys them. `revoke_mint!` and `revoke_freeze!` give up those powers for good. They all need the `// moves money` line, which is already there.

**your move:** add `mint!(mint => tokens, amount, admin);` inside `issue`.
