# Changelog

Every release of tock. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/). Until 1.0, a minor version can change the language.

## [Unreleased]

### Part of Tickerz

- The bar on [tock.tickerz.com](https://tock.tickerz.com) opens with Tickerz's mark, and a menu beside the name leads to its five parts. The Research pages, where [labs.tickerz.com](https://labs.tickerz.com) leads, now carry the name Labs. The footer lists the same five.

### Use tock in your own code

- [tock.tickerz.com/use](https://tock.tickerz.com/use): run a program of the experimental language inside your own app, with a JavaScript package of one file and no dependencies. It runs in a thread of its own and stops after a second ([every function and limit](docs/use.md)).
- An MCP server at `https://tock.tickerz.com/mcp`, no key: an agent learns the language, runs a program and checks any `.tock` file.
- The same over HTTP: `POST /api/run` and `POST /api/check`.
- A GitHub Action, `uses: tickerzhq/tock@main`: contracts and rules go through the compiler, programs run the examples written in them, and each error lands on its line.

### Checks that finish sooner

- A pull request waited 13 minutes for one study that was run again a step at a time, one process that checked 2,068 programs in a row, and one machine that ran every browser test. The study gives the same files from a faster loop, the programs are checked on every core, and three machines share the browser tests. Nothing is left out.
- `node scripts/lean-outside.mjs --changed` asks the six kernels only for the proofs that changed. GitHub still asks for all of them.
- SHI013 no longer refuses `core::array::from_fn` with a callback that is over before the check, or `core::ptr::read` on an account. SHI012 follows `use std::primitive as P`.

### One site that writes itself

- [tock.tickerz.com](https://tock.tickerz.com) has five places: Docs, Playground, Benchmarks, Research and Proofs, with search on every page. Labs is its Research section now. Every old address still opens, and Labs' data and API stay where they were.
- Every write-up in the repository is a page, made at each build with its share card, its Markdown and its place in the search, the site map, `llms.txt` and [library.json](https://tock.tickerz.com/library.json). A test fails when a run has results and no page. A new one changes no other file: the index is made at each build and test, and the site's Lean proof covers the pages and the links in the menu.
- Get started is one page: [install, first program, first count](docs/start.md).

### Spot the hack

- A game on [the exploits page](https://tock.tickerz.com/exploits#spot): eleven real hacks, one line in each that lost the money, three tries. Then the compiler reads the same program in your browser and shows its time beside yours.

### One model to another in twelve bits

- One frozen model reads a request, a tock program turns its state into 12 bits, and a model from another maker names the topic from those bits and a dictionary it made from 15,000 other requests: 529 of 1,500, where guessing gets 10. Evolving the program did not beat a textbook method, and the page says so ([the study](bench/mind/README.md)).

### A program is a `.tock` file

- Programs end in `.tock`. A `.shi` file still opens in every command and in the editor, and builds to the same Rust. A folder that holds the same program under both names is an error, because both would write one `.rs`.
- A file of the experimental language, which has the same ending, is passed over in a folder and named when it is asked for.
- What stands in a raw string (`r##".."##`) or in a comment inside a comment does not decide which of the two languages a file is in. A program with a line that begins with `let` in one was passed over. So was one with nothing but a comment where a function's arguments go.
- No rule's hash changed. The two published rules answer at their old addresses too.

### Speed

- The compiler checks the kinds of a program's input while it reads it, and keeps numbers the size they need to be. In the race of 23 languages tock is level with C on time and first on start and memory. On ten programs its compiler was never worked on with, C is still about twice as fast ([the numbers](bench/compiler/hand/wide/README.md)).

### Removed

- `tock rule --emit blood` and `--emit blood-package`. A rule is checked by `tock count`, by the TypeScript counter and in Lean.

### An answer with a proof

- A program in the experimental language can give its answer with a proof that the program gave it, made with RISC Zero 3.2.0. Anyone can check it, in a browser too, without the input ([proof](proof/README.md)). [/proofs](https://tock.tickerz.com/proofs#sealed) has one to check: an auction with sealed bids.
- An input can come in parts, each with its own fingerprint, so one part can stay sealed and still be shown to be the same in every proof.

### Checked by people who didn't write it

- Every Lean proof here is accepted by six kernels, two of them written outside the Lean project, and each of the six refuses a false proof first. GitHub's machine makes the record again and signs it ([docs/outside.md](docs/outside.md)).
- The signature check behind `tock verify` gives the right answer to all 210 of Project Wycheproof's cases for ML-DSA-65.

### Three more hacks that don't compile

- The exploit benchmark has eleven real incidents, up from eight, and their losses add up to about $1.49 billion. New: Poly Network (about $610M, most of it returned), Cetus (about $223M) and Euler Finance (about $197M, most of it returned). Each has a fixed version that compiles.
- Two near misses of these still compile and are kept as known gaps, seven in all.
- `SHI012` refuses a left shift (`<<`, `<<=`, `checked_shl` and the others, or `Shl::shl` by its name) that can drop the top bits of a number. It follows types, casts, masks and the bounds the code checks first, so a widened, masked or packed value still shifts. It knows what `array::from_fn`, `iter::repeat`, `iter::zip` and others like them in Rust's own library make, and trusts none of another crate's by the same name. A type of that library is known under the name a `use` gives it too.
- `SHI013` refuses an instruction that lets the caller lower a field, or raise a debt, without the check another instruction makes on the same two fields. The error names the instruction that does check. A `false` or a number passed to a helper is followed into it, so a check that is switched off there does not count. A check in a loop that never runs, in a macro the program wrote itself, or in a fn written inside another is read for what it does. A name written `r#name` is the same name as without the `r#`, for every check. An error nobody passes on (`let _ = covered(loan);`) checks nothing, and neither does a `?` on something that fails for another reason. A closure kept in a `static` or a `const` is read like any fn. Another crate's function that is handed the account counts only after the move, and one from Rust's own library never does. Setting a field to the caller's number, or handing `&mut` of it to another crate, counts as moving it.
- `SHI012` and `SHI013` read every program Rust can build from a file, so a check under a `#[cfg]` that is off is no check. A `#[cfg]` tock can't follow is an error, and so is an account written twice for a `#[cfg]` to pick from.
- An attribute from another crate is an error, on anything a check reads: Rust hands it the code after tock has checked it, and it can write something else. Rust's own attributes, Anchor's, `#[derive(..)]` and its notes (`#[serde(..)]`) are fine, and so is any attribute on a test. A tool's (`#[rustfmt::skip]`) is refused, because a crate can take a tool's name.
- In a program with a debt check, `SHI013` refuses code tock can't read: `mod helper;`, a macro or a derive from a crate it doesn't know, `use other::*` and `#[macro_use]` on another crate. An `impl Drop` in any of them could lower collateral after the last check, and no call shows where. This refuses safe programs too.
- `SHI013` follows an account wherever a reference to it goes, reads a whole account put in its place (`*loan = Loan { .. }`), and counts a check only on the account that moved. `SHI012` reads blocks with names of their own, iterators and ranges that are named before they are used, what `map` makes of each item, how large a negative number can be, and the type written on a call (`collect::<Vec<u8>>()`).
- A program can't give one of Rust's own names (`Some`, `Ok`, `u8`, `Option`, `cmp`) to something else: the checks know those by name, so a function called `Some` was read as Rust's. A type or number the caller picks can't have the name of one the program declares, for the same reason.
- An alias that is given a type is followed (`type Same<T> = T;` and `Same<Account<Vault>>`), so every check of an account sees it. An account's type that a macro or a trait makes is an error, because no check can read it.
- Every check on accounts reads a type however it is written: `Account<'info, Loan>`, `InterfaceAccount<Loan>`, a path, an alias, `use .. as ..`, and accounts written as plain Rust (`#[account] struct`, `#[derive(Accounts)] struct`). Only the bare `Account<Loan>` was read before, so `SHI001` and `SHI013` missed the rest. A list of accounts inside another and a `#[program] mod` in plain Rust are refused, because no check could see into them.
- `SHI013` follows an account the code opens itself, from `ctx.remaining_accounts` or from its bytes. `loan.reload()?` counts as putting another account in its place, since anything may have written the bytes it reads.
- `SHI013` lets a repayment make up for collateral that leaves only when both go down by the same amount, once each, every time. `collateral -= amount; debt -= 1` passed before. A constraint on an account counts for what it says: `constraint = loan.debt == 0` is a loan with no debt, and `constraint = loan.debt == loan.debt` is nothing.
- `SHI013` takes an instruction for someone else's (a lender who seizes, an admin who settles) only when a constraint shows that a key kept in the account, or in one it points to, signs. Naming the key was enough before. A limit that several instructions check belongs to all of their signers.
- The compiler runs with room of its own, so a program with calls or blocks many deep can't make the program that asked run out of stack.
- `SHI012` knows the type of what `reduce` and `fold` give, of a field in a struct that is given a type (`Byte<u8>`), of what is in a variant of an `enum`, of what stands beside a `..` or on either side of a `|` in a pattern, of what a function handed by its name gives (`.map(byte)`), and of what one with a type of its own gives (`first::<u8>(x)`).
- `SHI012` knows what an iterator gives when only its type says so (`impl Iterator<Item = u8>`, `Box<dyn Iterator<..>>`, `I: Iterator<Item = u8>`), and what is in a `Cell`, a `RefCell`, a `Mutex` and the others like them. It reads `scan`, `flatten` and `rfold`, and closures with a `return` in them, and leaves out a branch that never gives a value. `let b;` is of the type of what is put in it later (`b = x`). A list or a map made empty (`Vec::new()`, `vec![]`) holds what is put in it (`bs.push(x)`). A function is found under every name a `use` or an `extern crate` gives it or its module.
- `SHI013` takes `identity`, `black_box`, `min` and `from` for Rust's own only when the path or a `use` says they are. `other::identity((&mut loan.collateral, amount))` compiled before.
- `SHI013` takes a method on a number for Rust's own only when it has to be. A trait from code tock hasn't read can give a number a `borrow_mut` or an `add` that lowers it, and on a `&mut` even a `checked_sub`: `loan.collateral.borrow_mut(amount)` compiled before. On a `&mut`, `(*x).checked_add(n)` is Rust's own.
- `SHI013` follows the caller's number into a field and out again: `loan.locked = amount; loan.collateral -= loan.locked` is a withdrawal, in one instruction or in two. It follows it through other accounts too: `market.fees = amount` in one instruction and `loan.collateral -= market.fees` in the next compiled, and so did a request of the caller's own.
- A `static` that can be written is an error. Solana has nowhere to keep one, and `SHI013` lost the caller's number when it went through one: Euler's loss compiled that way.
- `SHI013` follows a function handed to a method by its name (`Some(loan).map(take)`) and an account handed beside a closure (`.fold(loan, |loan, n| ..)`). A check in a closure that may never be called doesn't count.
- `SHI013` reads a method the program gives to numbers, whatever else has its name (`loan.collateral.borrow_mut(amount)`).
- `SHI013` holds the instruction that makes the check to it as well. `if !skip { require!(debt <= collateral) }` passed there before.
- `SHI012` and `SHI013` know every method Rust's integers have (`x.reverse_bits()`, `x.to_be()`, `x.isqrt()`), called on a number or by its path. `u8::cast_signed(x)` was read as a `u8`, and it can be below zero.
- `SHI012` knows the type of one element however a program gets to it (`get_mut`, `split_first_mut`, `chunks_mut`, `drain`, `first_chunk` and the rest), and of what a closure or a pointer to a function gives (`let f: fn(u8) -> u8`). A check made through a `&mut` no longer counts, because the value can be written after it: `if *v < 4 { *v = x; .. *v << 60 }` compiled.
- `SHI012` keeps what `Err` holds apart from what `Ok` holds. In a `Result<u8, u64>` the error was taken for a byte, so a shift that drops 56 bits of it compiled. It also knows the type of what a `break` takes out of a `loop` or a named block, and of a `const { .. }`.
- `SHI012` knows what a literal is given (`Byte { v: x }` of a `struct Byte<T>`, `Value::A(x)` of an `enum Value<T>`), that `bytes[r]` is a list when `r` is a range, and that a `Box`, an `Rc` or an `Arc` is what is in it.
- `SHI012` knows what a map holds (`HashMap<u64, u8>`, `BTreeMap<u64, u8>`): the value under a key, and the key and the value when a loop goes over it. It knows what is in a set, a heap and a linked list too.
- `SHI012` knows what a type is when it is left out (`Byte` of a `struct Byte<T = u8>`), where the program writes the type, and what `NonZeroU8`, `Wrapping`, `Saturating` and `Reverse` hold.
- A variant called `None`, `Some`, `Ok` or `Err` is refused only where a `use` brings in that `enum`'s variants, not by any `use helper::*`.
- `SHI013` remembers which accounts were put in a name, and follows them out: a struct of one field (`Wrap(loan).0.collateral -= amount`), a list the loan was pushed to, an `Option`, a map, a cell, or a name that stood for another account first. All of these compiled without the check. A check made only through what the account is in doesn't count, so check the account itself.
- `SHI013` no longer takes a name in capitals for a constant. The caller picks what `#[instruction(WHO: Pubkey)]` is, so `seeds = [b"config", WHO.as_ref()]` or `seeds::program = WHO` doesn't make that account the program's own, and its admin's signature doesn't excuse a missing check. A constant in small letters is one too: `match on { off => .. }` compares with `const off`. A check behind a constant that is `false`, or that tock can't read, is no check.
- `SHI012` knows what is in the two lists `unzip` gives. It refused a byte from one. It knows how many an iterator gives (`xs.iter().count()` is a `usize`), what the type of a method holds in `impl Byte<u8>`, what `into_bytes` gives, and what is left in an `Option` or a `Result` after `transpose`. A helper with a type of its own takes it from what it is handed: `take(x)` with `fn take<T>(x: Byte<T>) -> T` gives a `u8` for a `Byte<u8>`. An error stays what it was through `map` and `and_then`, and `core::primitive::u8` is `u8`.
- A helper with an attribute on what it is handed, `fn f(#[allow(unused)] x: u8)`, is no longer taken for the experimental language.
- `SHI013` follows a pointer made with `addr_of_mut!`, and takes a macro from another crate to change the account it is given. Both passed unread.
- `SHI013` reads what Rust runs where no call is written: `drop`, operators, `next`, `from`. A fn or an `impl` that a macro writes no longer passes unread.
- `SHI012` knows what `type Item = u8;` says in an `impl`, and what an `Option` made as `None` holds once something is put in it. It never takes `Self::Item` for another type of the program's called `Item`.
- `SHI013` follows one field into something that writes it later: an `impl Drop` that holds a `&mut` to it, and a closure in `iter.map(..)` or a `Box`, which counts where it is run. A pointer made from a number, or moved along to the next field, can be to any account. All of these compiled without the check.
- `SHI012` knows what is left of a signed number after `>>`, `/` and `%`, and what is in an `Option` behind `as_ref`, `take`, `ok` and the like.
- `SHI003` and `SHI004` see an unchecked account inside `Option<..>` and `Box<..>` too.
- `SHI004` no longer takes `address = to` as a pin when `to` is an argument of the instruction: the caller sends both.

### One set of words

- A person now reads and writes every `.shi` program in one set of plain words: `program`, `account`, `instruction fn`, `transfer!`, `pub const`, `rule` ([docs/words.md](docs/words.md)). They are how a person reads tock, not the point of it ([docs/DIRECTION.md](docs/DIRECTION.md)). The slang it started with no longer compiles. An old word is `error[SHI011]`, which names the word to write.
- `tock plain <path> --write` rewrites an old file or folder. The Rust does the same thing. Accounts that had no type (`ser`, `cabal`) get new names, the error enum is `ErrorCode` and its messages are plain, and four macros no longer write a joke to the log.
- A record keeps its words. `--old-words` on a command, or `plain()` in the WebAssembly build, reads one in memory, and [docs/old-words.md](docs/old-words.md) lists who does. A counting rule's hash is over its meaning, so all 11 rules keep theirs.
- The compiler's messages say what is wrong and how to fix it, and nothing else. It answers `ok` or `failed`. The moves that existed only to be refused are gone.
- The playground, the tour and every page show one language, with no switch. Old links, drafts and lesson addresses still open. `/opinions` shows every check and the program each one refuses.


### A month counts every row or none

- A rule with `period month` or `period week ending ...`, whether it counts rows or sums over members, now refuses a file with a row dated any other day than the one that names the period, with `source_row_on_another_day`. Before, it skipped those rows in silence: over a file of daily dates it printed the 1st as the whole month. The Rust, TypeScript and Blood counters all refuse, and RULE.md says so. Files keyed by month or week give the same numbers, and every committed rule keeps its rule hash and code hash. $LAYOFFS counts the same: all 113,074 rows of the Labor Department's file, 1984 to 2026-12-19, are dated on a Saturday.
- The teaching loop's answers were written for the rule as it was, so `bench/teach/compiler.sh` pins the compiler that grades them. Its ledger is unchanged.

### Learning from its own programs

- `bench/result`: Qwen2.5-Coder-1.5B copied right programs, then went on by more copying or by learning from which of its own programs were right, for the same GPU time. In tock results lost, 11.0% of new tasks against 19.8%, and fell below the start at 14.3%. In TypeScript the two were level. The pass mark was pushed before any training.

### One object a page

- Every page of [tock.tickerz.com](https://tock.tickerz.com) and [labs.tickerz.com](https://labs.tickerz.com) is rebuilt for a phone first, round one carved object cut with the language's own marks. `brand/objects` draws them with Blender from code. One line, one way in, the part that works, and everything else closed until asked for.
- [tock.tickerz.com/origin](https://tock.tickerz.com/origin): type anything, and two networks that invented a script when the page opened press it into tablets. One reads it back, a stranger hears nonsense, and the visitor then reads two marks of a language an AI invented, its symbols swapped for random marks (`bench/wordless`).
- Labs opens on a wall of agents with no shared language, talking to their neighbours in the visitor's browser. Touch the wall to teach them another.

### A model trained on tock

- `bench/train`: Qwen2.5-Coder-14B practised the redesigned language and TypeScript on the same 957 tasks, then sat 199 new ones. tock went from 33.4% to 47.6% and TypeScript from 46.3% to 54.6%. Practice helped tock more, and TypeScript is still ahead by 7.0 points (p = 0.0004).
- A second round with twice the practice moved neither score beyond noise on the same exam. On 208 new tasks tock got 45.3% and TypeScript 52.3%, again 7.0 points apart (p = 0.0005), and tock's larger gain did not repeat.

### Native speed for the redesigned language

- `bench/compiler/tock.mjs quick` keeps the runtime between builds. On six tasks a program built in 230 to 374 milliseconds in place of about 2,200, and ran 5 to 34% slower. `run` uses it.
- `bench/compiler` compiles the language a model redesigned to native code through Rust. On programs gpt-oss-20b wrote for 14 tasks it took 0.76 microseconds an input, against 246 in the interpreter, 0.93 for Rust and 1.43 for TypeScript. 217,427 results of 3,370 programs are the same as the interpreter's. It covers the experimental language in `bench/`, not `.shi`.
- `bench/loop`: on 24 new tasks gpt-oss-20b solved 134 of 384 programs in the redesigned language against 60 in the starting one, and 253 against 192 with more thinking. TypeScript got 200 and 294. Python 185, Ruby 171, Rust 162 and Go 131, all at low effort. A loop that redesigns the language with no person in it ran for nine rounds and did not improve it.

### Open models

- `bench/gpu/BEDROCK.md`: 50 learners of each of three open models wrote 18,000 programs. The redesigned language beat the starting one on gpt-oss-20b (37.0% against 17.0%) and changed nothing on the other two, so it is not shown to help. TypeScript scored highest on all three.

### The name

- typeshi is now **tock**: the command, the crate, the site at [tock.tickerz.com](https://tock.tickerz.com), the repository, the editor grammar and the environment variables (`TOCK_LEAN`, `TOCK_BLOOD`, `TOCK_PROVEN`, `TOCK_BIN`). Reinstall to get the `tock` command. Programs keep the `.shi` ending and need no change.
- The language did not change. With the old name put back, the compiler's output matches the hashes pinned before the change (`tests/vintage.rs`, `site/scripts/economy.mjs`), and settlement programs keep their on-chain addresses.
- Protocol names inside signed or hashed records (`typeshi-bindings/1`, `typeshi-lean-replay-v1`, `typeshi seal v1`), Lean namespaces, past experiments and dated notes keep the old name, so everything already checked still checks.

### The teaching loop

- `bench/teach`: a model redesigns the language of counting rules, another writes a primer, and a cold model with no tools learns it from the primer alone. Three generations ran on 2026-12-24 against a protocol fixed beforehand: 48 of 48 programs passed first try, at 123.0 tokens each in the last version against 268.7 for tock as it is and 561.9 for TypeScript. The tasks were easy enough that every version solved all of them, so only size could improve. Every raw answer is committed and `node bench/teach/loop.mjs regrade` grades them again. The compiler does not read the evolved versions.

### Agent skill

- [`skills/tock/SKILL.md`](skills/tock/SKILL.md) is one page for a coding agent: set up, the check loop, a program that passes, one the compiler refuses with SHI001, and how to count a number. `tests/skill.rs` runs every example and every `tock` command in it.

### Programs without words

- `bench/wordless`: one model invents a notation with no letters or digits, and a cold one learns it only from programs and what they do. With every symbol swapped for a random braille cell, four learners wrote 46 of 48 unseen programs that work; with the results mismatched, 0 of 48. The pass mark was committed before the first run. Limits are in its README.

### Intent, receipts, and a language that grows by proof

- `tock intent rules/hours70.intent`: an intent written apart from its rule, each claim stated as a Lean theorem about what the compiler read the rule to mean, proved or refuted by a proof agent whose every answer Lean's kernel checks, and a receipt (`typeshi-intent/1`) binding the program, intent and Lean file hashes to each verdict. All five $HOURS70 claims are proved; a wrong intent is refuted with three Lean-checked counterexamples.
- `tock evolve proposals`: each proposed addition passes a proof gate (standard axioms only), a differential against a plain baseline and a benchmark, or is rejected and kept with its reason in `proposals/ledger.json`. The filter and window of #124 is proposal 0001: first rejected at 6.50x a hand-written Rust baseline, now accepted at about 2.05x (3.00x allowed). A closed window is rejected by Lean.
- Counting reads rows without copying them: about three times faster against the same baseline on a million JSON rows, same output.
- `docs/frontier.md`: a dated, sourced comparison with Zerolang, Rattle, Lean 4, Blood and the leaders per use case, a ranked plan, and the decision to keep the name.

### Filters and windows

- `count rows where "label" >= 70;` counts only the rows whose figure passes a comparison (`>=`, `>`, `<=`, `<`, `==`) with one constant, compared exactly. `over 7 days` (or `weeks`, `months`) gives each period the count over the periods ending with it. Both are in the rule hash and the code hash; a rule without them keeps its bytes.
- SHI009 refuses a sentence that never says the bar or the window. A filter must name the read's own `value` label.
- `rules/hours70.shi`, the first rule written with both: hourly unusual trading scores at 70 or more over 7 days, from tickerz.com. Both counters, a by-hand count and Lean agree on the real BTC file read 2026-12-24.
- `lean/WindowCount.lean` proves the window holds exactly `n` periods, the filter is monotone in its bar, and a count is bounded by its window, and recomputes the counters' own output on 11 files with `decide` (`tests/window.rs`).

### Vintages

- `vintage first_published;`, `vintage as_of "2026-12-31";` or `vintage latest;` in a `no_cap` rule says which version of a revised number it uses. It is in the rule's JSON and hash. Rules without the line compile to the same bytes and keep their hash.
- The sentence after `counts` has to name the same version as the `vintage` line, or `SHI009` refuses the rule. A rule that applies from 2026-12-23 and names no version says that no market may settle on it.
- [`SHI010`](docs/checks/SHI010.md) refuses a market on a number that can still change: `vintage latest`, or no `vintage` in a rule that applies from 2026-12-23. Earlier rules get a note from `tock rule`.
- `tock count` and the generated TypeScript counter read dated copies of the source for these rules and name the copy each number came from. For `as_of` they open only the copy recorded on that day, and refuse to count without one. The settlement program settles on the print that closes the period and passes over later corrections.
- `lean/Vintage.lean` proves that later copies cannot change either answer a market may settle on. `--emit lean` covers a BLS rule with a vintage.
- `examples/vintage`: on the Bureau of Labor Statistics' own answers, September 2026 is 29,000 jobs as first published and 3,000 as it stood on 2026-12-13.

### Plain dialect

- Every keyword has a plain form: `program`, `account`, `accounts`, `unit`, `price`, `instruction fn`, `transfer!`, `require!`, `get!`, `set!`, `add!`, `#[mints]`, `#[owed]`, and Rust's own `if`, `else`, `>`, `Result<()>`, `Ok(())`. Slang and plain words compile to the same Rust and can share a file.
- `tock plain <file>` rewrites a program in the plain dialect. `tests/dialect.rs` requires byte-identical Rust and identical refusals for every program and exploit in the repository.
- `// moves money` works where `// not financial advice` does.
- `docs/plain.md` is the reference: every word, where it counts, how to migrate. `cargo test` fails if its word table and `dialect::WORDS` disagree.
- Every check page (`docs/checks/SHI001.md` to `SHI009.md`, and so `tock explain`) shows its refused example and its fix in the plain dialect, exactly as `tock plain` writes them, and `tests/checks.rs` requires the same verdict in both dialects for every example on every page.
- `tock slang <file>` undoes `tock plain`, and every program and rule in the repository comes back from the round trip to the same Rust and the same rule.
- A bare `const` or `type`, a variable compared with `!=` (`mint != expected`) and a path like `anchor_lang::prelude::require!` stay Rust in either dialect; the plain forms of `deadass` and `type_shi` are `pub const` and `pub type`. `tock plain` leaves strings and `///` doc comments alone, and a plain keyword is underlined for its own length.
### Compression

- `compression/sequences.mjs`: several readings in one message. Naming the index once per window brings a lossless code from 8.86 bits per reading to 3.04 over each index's whole test stretch; the previous reading as context adds little. Evolved agents gain from memory only at 3 bits per reading. `Sequences.lean` proves the context code decodes the 63 test stretches back from exactly 1,502 bits.
- `compression/noisylearn.mjs`: Lamarckian learning on a channel that flips 5% of bits. At 16 bits it grows error correction by itself (71.7% of test readings at 5% flips against 52.6% for evolution alone; 33.4% of single flips corrected), short of Hamming's 87.3% at 21 bits. `NoisyLearn.lean` proves the best protocol's clean and single flip counts.
- `compression/converge.mjs`: learning during an agent's life closes the gap at 12 bits. With Lamarckian learning every seed gets every train reading through and test success rises from 94.8% to 99.3%; Darwinian learning does not help. `Converge.lean` proves seed 3's evolved code lossless on all 945 readings built from values seen in training, and `converge.shi` is that code in tock, compiled and checked against the Lean tables.
- `compression/noise.mjs`: the codes on a channel that flips bits. Exact success on test readings for the 12 bit field code, the same code in three Hamming(7,4) blocks, and 8 bit codes evolved on clean and noisy channels. Evolution did not find redundancy; Hamming did. `Noise.lean` proves the Hamming decoder corrects exactly the patterns of weight at most one, and counts the single flips that silently change a reading.
- `compression/`: two populations evolve a shared code for real Tickerz readings under budgets of 1 to 9 bits, scored against English, JSON, gzip and brotli JSON, a designed field code and the entropy floor. The 8 bit protocol is written out as `protocol.shi` and checked in `Protocol.lean`; `tests/compression.rs` compiles the tock decoder against the Lean dictionary and reruns the experiment.
- `compression/compose.mjs`: the price of a code that names the parts of a reading. 0.628 bits of entropy, 0.216 bits per test reading between the best designed codes, and at 8 bits an evolved code by parts beats the holistic one on test (83.1% against 81.0%) and passes 44.1% of readings never seen. `Compose.lean` proves the per part Huffman code decodes every test reading back and is lossless on all 1,050 possible readings.

### Neuralese

- A dialect is data: `dialect::Table` (words, the slang keyword each stands for and where it counts, and the Rust forms it writes as Rust), with `canonical_with`, `to_dialect`, `Table::check` and `Table::check_program`. `canonical` and `to_plain` are the plain table and are unchanged.
- `bench/native/neuralese.mjs` searches for a table, seeded, scoring o200k tokens over the 13 fixtures and the shipped examples and accepting a table only if the compiler emits byte-identical Rust and the same SHI codes. The winner, `src/neuralese.json`, uses 0.69% fewer tokens than plain and 6.37% fewer than slang; invented words did not pay for their opt-in line.
- `#![dialect(neuralese)]` as a file's first line reads it through the table. No other file is affected.
- `lean/Dialect.lean` proves that writing a program in an injective dialect and reading it back gives the program, under the side conditions the search checks.
- The browser compiler exports `transpile_with`, `rewrite_with`, `table_check` and `neuralese`.

### Exploit benchmark

- Every exploit in `docs/exploits` has a fixed version in `docs/exploits/fixed` that must compile with no error, so a refusal cannot come from a check that refuses everything.
- `docs/exploits/gaps` keeps five near misses the checks do not catch yet (Cashio, Crema, Morpho, Moonwell, Qubit), each with what a check would need. A test fails when a check starts catching one.
- The Crema entry now says what happened: the program had an owner check on the tick account, and the attacker got around it.

### Paper record

- `examples/trenches/programs/paper_rules/src/lib.shi` states the Tickerz paper record's rules in tock: side, entry, price, outcome, P&L, the drawdown stop and break even, with the H1, H2 and X1 rules and the exclusions. It has no program id, account or instruction: simulated only.
- `scripts/paper-golden.mts` writes golden tables from tickerz's own `src/lib/paper/rules.ts` and `engine/paper-rules.json`, naming the commit. The program's `tests/golden.rs` runs every function on them in CI, `lean/PaperTables.lean` checks the price, outcome and side tables and the named stop paths with `decide`, and `tests/paper.rs` holds the constants, the rules and the Lean tables to the record.

### Counting rules

- Added `read bls` for four monthly series. The compiler checks the release and transform against the chosen series. Native and TypeScript recounts share fixtures for missing months, revisions and rounding.
- `count rows;` in a `no_cap` rule: the number is how many rows a period has, for event logs with no member list and no figure (`open until the day is over;` closes it). Works on CSV and JSON, in both counters.
- `read json "url" { rows at "a.b"; one_row_per ...; period ...; value ...; }`: a `no_cap` rule can read a JSON document (a Socrata-style array of row objects) as well as a CSV file. The Rust recount and the generated TypeScript counter read it the same way, and a test runs both on the same documents. Existing CSV rules, hashes and generated files are byte for byte the same.

## [0.1.0] - 2026-11-24

The first release. Binaries for Linux x86_64, macOS (Apple silicon and Intel) and Windows x86_64, with SHA256 checksums, are on the release page.

### The language

- Slang over Rust that compiles to plain Anchor 1.2 Rust for Solana programs. The keyword and macro tables are in the README.
- Banned moves are compile errors: `rug!`, `honeypot!`, `insider_trading!`, `dev_sold!`, `exit_scam!`, `ponzi!` and `deploy_on_friday!`.
- `public` in `#[account(...)]` marks an account anyone may write, on purpose.
- `ticker USDC = 6;` names a money unit and `ticker SOL_USDC = 8 USDC / SOL;` a price. Both are plain `u64`s in the Rust, with a `_DECIMALS` constant.
- `send_it!(from => to, amount, authority)` is an SPL token transfer whose signer seeds typeshi writes for an account with `seeds`. `#[iou]` on a frame field marks money owed to the program, and `#[printer_go_brrr]` on a fn marks one that mints on purpose.

### Checks that guard money

Eight checks refuse the bug classes that have drained real programs. Each error names the fix and the exploit it prevents, and `typeshi explain SHI00N` prints the check's page: what it catches, the fix, what it has cost and what it does not catch. Every example on those pages is a test.

- `SHI001`: an instruction that can write an account with an owner when nothing ties it to a signer (Cashio, $52.8M, 2022). `public` lets an account through on purpose.
- `SHI002`: money has units. `ticker USDC = 6;` declares one, and adding, comparing or writing two different units is a compile error (Moonwell, $1.78M, 2026).
- `SHI003`: a raw `UncheckedAccount` or `AccountInfo` that no owner, address, seeds or constraint pins down (Wormhole, about $320M, 2022).
- `SHI004`: calling a program the caller picked (Loopscale, about $5.8M, 2025).
- `SHI005`: `init_if_needed`, which lets a second call reset an account (Candy Machine v1, 1,027 SOL, 2022).
- `SHI006`: money is conserved through every branch. A balance that rises by more than comes in, or a payout that lowers no balance, does not compile, and a debt marked `#[iou]` counts the other way, so a loan adds up (Qubit, about $80M, 2022).
- `SHI007`: a conversion that comes out in the wrong unit or off by a power of ten. typeshi follows every `*`, `/` and `10u128.pow(...)` to the unit and decimals a conversion comes out in, and the error names the power of ten that fixes it (Morpho PAXG/USDC, about $230K, 2024, off by 10^12).
- `SHI008`: an AI agent's allowance that is a blank check. `pocket_money` declares what an agent may spend (a cap per transfer in whole units, and who it may pay), and a token with no cap or no recipients, a cap finer than the token, or an address that isn't a Solana address does not compile.
- Eight real exploits are kept as examples that must fail to compile, and every example (a vault and a lending market among them) compiles against real Anchor 1.2 in CI.

### Commands

- `typeshi new <name>`: a project with a program, a LiteSVM test and `Anchor.toml`.
- `typeshi check [dir]`: typeshi's own checks, no Anchor needed, writes nothing. `--json --locked` for CI.
- `typeshi allowance <file>`: every `pocket_money` in a file as policy JSON for Coinbase CDP, Turnkey and Privy (`--to` for one), with what each wallet leaves open.
- `typeshi build [dir]`: every `.shi` to Anchor Rust, then `anchor build`. rustc errors point at the `.shi` line, not the generated Rust.

### Editors

- A VS Code grammar for every keyword, with banned moves marked as errors, and a `$typeshi` problem matcher for the Problems panel.

### The site

- [typeshi.tickerz.com](https://typeshi.tickerz.com) runs the real compiler as WebAssembly: a playground, a 25-lesson tour in five chapters, and shared programs that unfurl with their own card.
- The compiler's wasm URL carries its hash, so a new deploy never runs the old compiler from cache.
- Runs on design tokens with light and dark themes; nothing scrolls sideways on a phone, and no field zooms the page on a touch screen.

### Project

- CI on every pull request: `cargo fmt`, `clippy -D warnings`, tests, MSRV 1.85, and the site's wasm, build and Playwright run.
- A release workflow that builds the four binaries on a `v*` tag matching `Cargo.toml`.
- Dependabot with a 7-day cooldown on version updates; security updates are not delayed.

[Unreleased]: https://github.com/tickerzhq/typeshi/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/tickerzhq/typeshi/releases/tag/v0.1.0

<!-- site: group=Project slug=changelog order=60 -->
