chapter: rules
title: time
check: ok
rust: unix_timestamp <=
---
Programs can read the clock. `not_before!(ts)` fails before `ts`: the desk isn't open yet (error 0x4).

`not_after!(deadline)` fails after `deadline`. Both compare against the chain's Unix timestamp.

**your move:** the desk opens but never closes. Under the `not_before!` line, add `not_after!(get!(desk.closes_at));`.
