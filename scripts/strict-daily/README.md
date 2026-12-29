# Strict daily CSV recount and replay

Opt-in sidecar for Tock at cd965b4020505c177a96e2eabddbeb17085e927e. It leaves the CLI, website, compiler, ABI, default skip behavior and previously released replays unchanged. Call this entry point explicitly for strict decisions.

## Use from the repository root

Build the native executable with Cargo. Supply the two expected digests from a separately trusted record. The first covers the exact input CSV bytes. The second is Tock's code hash, the SHA-256 of canonical bindings including the rule hash. It is unrelated to the executable's bytes. Bind the requested since and today dates in your calling policy too. Values below are pinned for the committed PERM fixture.

```sh
cargo build --locked
export TOCK_BIN="$PWD/target/debug/tock"
node scripts/strict-daily/native.mjs site/fixtures/lean/perm.tock site/fixtures/lean/perm.csv \
  2026-12-05 2026-12-08 \
  c7a122e6011dea6c5c7f21e8c7b7e9dd0b1dbfe3be142f07ede3f12b3c3e7d90 \
  15af2257a9361880c1a0a4bec9f423f17e87b14f0453a1370b0ff77ce89c33b6 \
  replays/perm.lean
```

The final path is optional. If present, its entire unsigned sealed file must match the reconstructed output. Exit 0 with ok=true means the binding and recount checks passed. JSON includes readings, a row manifest and, for unfiltered rules, sealed Lean source. Verify that source with Lean 4.36.0 separately. On refusal the command exits nonzero without readings or proof. Diagnostics may include per-row reasons and dates. Treat the manifest as data with the same handling requirements as the CSV. Do not infer a result from diagnostics.

For an independent rerun keep the original rule, original CSV, trusted hashes, date range and emitted file. Repeat the command with that file as the final argument and compare the manifest. Computing an expected digest from a newly received untrusted file alone cannot establish authenticity. The ruleSourceHash identifies the supplied rule bytes for audit. Different .tock comments can yield identical canonical bindings.

## Scope and policy

The reference semantics are in docs/rules.md under Counting rows, Filters and windows, and Lean replay for daily row counts. The current reader skips invalid day prefixes and uses the first ten characters. Strict mode adds evidence and refusal conditions.

* Accept daily CSV count rows with decimals and still_filling zero. No windows, JSON, sums or vintage selection. Limit CSV to 1 MiB, rule to 64 KiB, and unfiltered replays to 512 validly dated rows including dates outside the range. Enforce a declared source row limit before exclusion, counting nonempty records. Use UTF-8, optional initial CSV BOM, LF or CRLF, one line per record and matching field counts. Support quoted commas and doubled quotes. Refuse ambiguous or absent required columns, broken quotes and malformed records. Header occupies line 1. A terminal newline does not create a row.
* Account for each physical data line by line number. Blank lines are blank. A real written Gregorian day before since is before_since. Today or later is not_closed. Excluded days need no clock or numeric validation. Duplicates count separately. A potentially counted row must have a real YYYY-MM-DD day, optionally followed by T or space and HH:MM:SS with optional fractional seconds and optional Z or signed HH:MM offset. Never convert the publisher's day to UTC. Unknown or impossible dates cannot establish exclusion by date. An invalid eligible timestamp blocks the entire result.
* For a native where clause without a window, compare exact decimals at 10^-18, with half-away-from-zero rounding, exponent magnitude at most 40 and a strict 128-character lexical limit. Invalid eligible figures block the result. A valid below-threshold row marks its real day with zero. A definitely excluded figure with no real day is filtered_no_day and creates no bucket. The native counter must agree. No filtered Lean replay exists in the current exporter. Requesting one fails. The WASM adapter supports unfiltered input only.
* For accepted rule shapes and bounded inputs the manifest accounts for every data line even on digest mismatch or malformed rows. Invalid UTF-8 marks all records unreadable. File-level failures such as an oversized input, malformed rule, unsupported bindings or invalid range can prevent a row audit.
* strict.mjs recomputes the source digest, canonical binding digest, sorted epoch days, counts and complete expected Lean text using a pinned DailyRows model. It checks the full output before accepting an optional claim. It never runs a submitted claim. Native execution uses a private snapshot for all Tock commands and removes the signing seed from the child environment. The script emits unsigned replays only.

## Browser and tests

The browser entry point is strictDaily(options, wasmEngine(lean_replay)) in strict.mjs. Load the shipped WASM bridge as in browser.py. Pass rule and csv as Uint8Array, the exact canonical bindings string from tock rule --emit bindings without its CLI newline, the model text from lean/DailyRows.lean, expectedSource, expectedCode, since, today and optionally the full sealed claim string. Use a secure context for Web Crypto. The loaded WASM must report the pinned bindings and agree on both readings and proof. No site routes or generated assets are modified.

```sh
node scripts/strict-daily/test.mjs
bash scripts/strict-daily/run.sh
```

The first command needs Node 22+ and the built Tock CLI. The second also needs Python Playwright, Chromium and pinned Lean. It runs the shared vectors in a browser with all requests fulfilled locally, compares the original bytes, checks two valid artifacts in Lean and requires the stale tally to fail for a false proposition. Set OUT to an empty writable directory to keep manifests and examples there.

The trusted base includes the expected hashes and dates, JS checker, Tock rule compiler and bindings semantics, runtime and Lean kernel. Lean checks the normalized dated rows against the reported list. Neither the theorem nor hash equality establishes raw publisher completeness or truth. This checker is a second implementation with runtime agreement tests. It does not prove the parser, compiler or binary correct.
