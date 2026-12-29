chapter: rules
title: fail
check: ok
rust: return err!(ErrorCode::TooBig);
---
You don't need an `errors` block for every error. `fail!("message")` returns an error on the spot, and your message becomes a new error code, named for you.

`err!("message")` is the same error as a value, without the return.

**your move:** reject huge trades. Inside the `if` block, add `fail!("too big");`. Then find `TooBig` in `lib.rs`.
