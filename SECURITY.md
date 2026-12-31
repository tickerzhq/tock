# Security

Report a vulnerability by email to desk@tickerz.com. Please don't open a public issue for it.

Say what you found, which version or commit, and how to reproduce it. A `.tock` file that shows the problem is the best report.

## In scope

- The compiler: a `.tock` that turns into Rust that does something other than what the keyword says, or something the README doesn't disclose.
- A check that should stop a build and doesn't: an owner no signer is tied to, `#[immutable]`, `instruction fn`, the `// moves money` rule.
- The CLI: anything that reads or writes files it shouldn't, or runs commands it shouldn't.
- The release workflow and the binaries it publishes.

## Not in scope

- Bugs in your own program. tock compiles what you write.
- Anchor, Solana, rustc or other dependencies. Report those upstream. If tock makes one worse, that is in scope.

## What happens next

We reply within 3 business days. We aim to ship a fix within 30 days and will tell you the plan if it takes longer. We credit you in the release notes unless you'd rather we didn't.

Supported: the latest release and `main`.
