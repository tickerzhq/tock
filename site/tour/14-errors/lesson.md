chapter: rules
title: errors
check: ok
rust: return err!(ErrorCode::DeskClosed)
---
Name your own errors in an `errors` block: `DeskClosed = "the desk is closed"`. Each one gets the next code in `enum ErrorCode`, with your message in the IDL.

`fail!(ErrorCode::DeskClosed)` returns that error and ends the instruction.

**your move:** the desk has an error but never uses it. Inside the `if` block, add `fail!(ErrorCode::DeskClosed);`.
