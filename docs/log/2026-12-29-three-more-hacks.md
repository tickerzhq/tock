# Dec 29 2026: three more hacks that don't compile

- **Eleven hacks, about $1.49 billion.** `docs/exploits` adds Poly Network (2021, about $610M), Cetus (2025, about $223M) and
  Euler Finance (2023, about $197M). Most of Poly's and Euler's money was returned, and the files say so.
- **Poly Network is `SHI004`.** It called whatever contract a message named. An `address = to` with `to` an instruction argument
  used to count as a pin. It doesn't any more: the caller sends both sides.
- **Cetus is `SHI012`, new.** A left shift is refused unless the value is a constant or no bit can be lost. `src/shift.rs` works out
  how large a value can be from types, casts, masks, division and the bounds the code checks. The wrong bound Cetus had is still
  refused, and the right one compiles. A type from another crate (`U256`) is refused, because its size is unknown.
- **Euler is `SHI013`, new.** An instruction that checks one field against another of the same account sets a limit. `src/limits.rs`
  finds instructions that let the caller move either field the wrong way with no such check. What it can't follow is not refused.
- **Two more known gaps.** `docs/exploits/gaps` has a Poly message whose program is in no `accounts` block, and Euler's collateral
  and debt in two accounts. Both still compile, and each file says what a check would need.
- **No false alarm found in the repo.** Every example, lesson and test program compiles as before. `tests/shift.rs` and
  `tests/limits.rs` hold the programs that must not be refused.
