chapter: money
title: events
check: ok
rust: emit!(Traded
---
Programs can announce what happened so apps and indexers can follow along. `event Name { }` declares an event, Anchor's `#[event]`.

`log!` with a string writes to the log. Give it an event instead, `log!(Traded { size })`, and it becomes `emit!`.

**your move:** announce the trade. Before `Ok(())` in `trade`, add `log!(Traded { size });`.
