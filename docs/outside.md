# Checked by people who didn't write it

Numbers and proofs from the people who made a thing are easy to doubt. So these are checked with tools other people wrote, on a machine
we don't own, and the machine signs the result.

## The Lean proofs

A Lean proof is only as good as the program that checks it, the kernel. Every `.lean` file here goes through six:

- Lean's own, and the same one built to stop when its memory is damaged.
- [lean4lean](https://github.com/digama0/lean4lean) and [nanoda](https://github.com/ammkrn/nanoda_lib), written by other people, in Lean and in Rust.
- [con-leche](https://github.com/leanprover/con-leche), from the Lean team, which is itself proven never to accept a proof of `False`, and
  [con-ron](https://github.com/leanprover/con-ron), the same in Rust.

All six [come with Lean](http://leodemoura.github.io/blog/2026-10-15-lean-now-ships-with-verified-kernels/) 4.36, which runs them as
`lake check --paranoid`. It also refuses any axiom but Lean's three standard ones.

**492 theorems in 28 files, accepted by all six.** The count includes the small ones Lean derives by itself. Two more files hold no theorem.
A false proof goes in first, one that says `False` is true, and all six have to refuse it, or the run counts for nothing.

`replays/outside.json` lists every file with its sha256, its theorems and its axioms. GitHub's machine makes the same record again from
the source (`.github/workflows/outside.yml`), fails if one byte is different, and signs it. Ask GitHub who made it:

```sh
gh attestation verify replays/outside.json --repo tickerzhq/tock
```

Or run it yourself, with Lean 4.36 and bubblewrap installed:

```sh
node scripts/lean-outside.mjs
```

What it does not say: that a theorem says what you hoped it says. Read the statement for that. `lean/proven` uses an older Lean, which
these checkers don't come with, and is not in the count.

## The signature check

`tock verify` checks an ML-DSA-65 signature, the post-quantum one from NIST's FIPS 204, with the
[fips204](https://github.com/integritychain/fips204) crate. We ran that crate, called the way `tock verify` calls it, on the 210 cases of
[Project Wycheproof](https://github.com/C2SP/wycheproof/blob/main/doc/mldsa.md), which other people wrote to catch checks that say yes too
easily. It gave the published answer to all 210, and 131 of those are signatures it has to refuse. `tests/outside_signatures.rs` is the
test, and the same workflow runs it.

What it does not say: anything about making a signature, or about how the key is kept.
