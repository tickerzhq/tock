chapter: money
title: moves money
check: ok
rust: system_program::transfer
---
`transfer_lamports!(caller => recipient, lamports)` moves SOL. Any instruction that moves money has to say `// moves money` on the line above it, or it doesn't compile.

The same goes for `transfer!`, `mint!`, `burn!` and `close!`, so a reviewer can find every one of them with a search.

**your move:** add `// moves money` on its own line, right above `instruction fn tip`.
