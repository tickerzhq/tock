# Checked by people who didn't write it, Dec 29 2026

Sami asked for proof from third parties, for tock and for everything else.

- `scripts/lean-outside.mjs` runs all 29 Lean files through the six kernels that come with Lean 4.36. 27 hold theorems, 405 in all, and every kernel accepts them. A proof of `False` goes in first and all six refuse it.
- Each file is checked alone, with only its theorems and what they need. Whole, one file took eight minutes; this way most take under a minute. Together they don't load at all, because two files give a helper the same name.
- `.github/workflows/outside.yml` makes the record again on GitHub's machine, compares it byte for byte, and has GitHub sign it.
- `tests/outside_signatures.rs` runs the signature library on Project Wycheproof's 210 cases. No wrong answer.

Still open: tock on benchmark suites other people wrote, and an outside measure for the invented signals.
