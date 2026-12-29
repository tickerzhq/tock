chapter: rules
title: allowlist
check: ok
rust: .iter()
---
`require_in!(key in list)` fails unless `key` is in `list`. Here the desk keeps four traders in a fixed-size array.

`get!(caller).key()` is the caller's address.

**your move:** let only those four trade. Add this as the first line of `trade`:

```
require_in!(get!(caller).key() in get!(desk.traders));
```
