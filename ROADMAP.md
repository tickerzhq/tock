# roadmap

Could AIs invent a language together? We want tock to power every coding agent, then go beyond code. The goal is a language any AI can learn, change and teach to another AI, even if it looks nothing like words.

What is true today is listed first and is checked by the test suite. Everything marked target is a goal with a way to measure it. Everything marked projection is a guess about the world, not a promise.

## today

AIs make up signals, and a stranger learns them from a few examples. A compiler refuses eleven real hacks.

- A browser experiment where networks learn to communicate patterns of lights with eight bits. A translator learns from pairs of signals. Lean can check a successful run across all 256 inputs.
- A compiler from `.tock` to plain Anchor 1.2 Rust for Solana, in one Rust crate that also runs in the browser as WebAssembly.
- Twelve compile-time checks for the bugs that drain money (`SHI001` to `SHI010`, `SHI012` and `SHI013`): owners, units, unchecked accounts, programs the caller picks, conservation, off-by-power-of-ten prices, blank-check agent allowances, a rule whose words disagree with its code, a market on a number that can still change, a shift that drops the top of a number, and a way around a limit.
- Eleven real exploits, about $1.49 billion, rewritten in tock. The build fails if the compiler ever accepts one or refuses its fixed version. Seven near misses that still compile are kept as known gaps.
- `rule` counting rules: one file emits the plain-english rule and its hash, a TypeScript counter, a second counter in the compiler for the public recount, and the Anchor program a market settles through. It reads CSV files and JSON documents, and it counts rows. The live `$LAYOFFS` rule on tickerz is one of these.
- Native `tock count --emit lean` exports a replay of daily CSV row counts that Lean can check, from normalized dates to the entire list of reported readings.
- `tock prove`, the first step: one day of a CSV counting rule becomes a Linux program with a theorem that Lean's kernel checks. For every file under 2^61 bytes the program prints the rule's count, or nothing if a read fails. It is a research demo on a model of the processor by others ([what is proven](docs/proven.md)).
- Plain words, so a person can read a tock program. The words from before December 2026 are refused with the word to write, and `tock plain` rewrites an old file.
- `allowance`: one agent allowance compiled to Coinbase CDP, Turnkey and Privy policies.
- An experimental tock that AIs made up and rewrote, compiled through Rust. It draws the logo, the films and the voice. The scoreboard has its place in the race of languages, and what two benchmarks by other people say of it.

## next (target)

Beat C on programs tock has never seen. Carry an idea from one AI's mind to another's, and prove how much can get through.

- Speed: on the 14 programs of the race tock ties C and passes Zig. On ten programs written after the tuning, C is twice as fast. Close that, and climb the two outside benchmarks where tock loses today.
- A proof where the data can't be shown. A public file of a few KB is easier to count again than to prove. A score made from private data by a private formula is not: the proof says the same program made it every day, and shows neither.
- Mind to mind: turn what one AI has inside into a few bits that a different AI can act on. Try every message there is, and prove the limit in Lean.
- Test whether independently trained agents can share a concept across different tasks, sensors and message formats. Score how well a new partner uses it on problems both sides have never seen.
- Rules as the center: the plain-english view grows from a rule's words into a full readable view of any tock program, and every view converts back without loss.
- `tock prove` beyond counts: contracts and invariants compile to Lean proof obligations, checked by Lean's kernel. The money, units, ownership and counts library becomes a proven standard library, `tock std`.
- `tock check`: proof review for code people already have, starting with one real open-source repo, with the counterexample shown when the code does not meet the rule.
- The [MCP server](docs/use.md) checks and runs. Next it explains and repairs, and there is a grammar for constrained decoding so it cannot write invalid code.

## by december 2027 (target, measured on a public scoreboard)

Each target is a number on a page, rerun by a script in the repo, shown even where tock loses. Nothing is claimed until a run produced it.

- intent: measure independently verified VerifyThisBench solutions against the same models used raw. The Tock pass rate is unmeasured.
- speed: native output within a stated margin of hand-written Rust, with fast check times.
- math: Lean interop both ways, so a mathlib theorem can be cited in a rule.
- web: one rule file generates the API endpoint, the MCP tool, a TypeScript front end and the on-chain program, proven together (the tock framework).
- design: contrast, target size and overflow checked at build time at 1280 and 390, the way money is checked. Taste is never claimed as proven; a person's or a model's judgment is recorded as a judgment.
- agents: `tock guard`, proven policies for what an agent may spend, call or touch, checked before the action runs.
- usage: repos running `tock check` and certificates issued, published as they are.

## five years (projection)

- Most code is written by agents and people review intent only. Source code becomes an artifact, the way assembly is now.
- A registry of proven components, each with a signed receipt of what was proven, by which compiler, against which source hash, is the part that is hard to copy.

## ten years (projection)

- Compilers synthesize the implementation from the proven spec. tock is the spec and receipt layer, and the machine view has drifted past human syntax while the english view stays.

## twenty years (projection)

- Actions between agents in the economy carry receipts. Contracts and rules, including index rules like tickerz's, are written once and proven.

## thirty to forty years (projection)

- Proofs run from silicon to software to physical systems. Beyond that nothing here is predictable. The plan is to build for the constant: what a person meant, what a machine did, and the receipt between them.

## how it evolves

A new syntax ships only if it beats the last one on the public scoreboard. Programs are stored by the hash of their meaning, so an older program can always be rewritten in the words of today and keeps its meaning.
