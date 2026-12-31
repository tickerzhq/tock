use tock::{transpile, Diag, Level, Options};

const ID: &str = "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");";

fn ok(src: &str) -> tock::Output {
    match transpile(src, &Options::default()) {
        Ok(o) => o,
        Err(d) => panic!("expected a pass, got errors:\n{}", render(&d, src)),
    }
}

fn refused(src: &str) -> Vec<Diag> {
    match transpile(src, &Options::default()) {
        Ok(o) => panic!("expected errors, got a pass:\n{}", o.rust),
        Err(d) => d,
    }
}

fn render(d: &[Diag], src: &str) -> String {
    d.iter().map(|x| x.render("test.tock", src, false)).collect()
}

fn errors(d: &[Diag]) -> Vec<String> {
    d.iter()
        .filter(|x| x.level == Level::Error)
        .map(|x| x.msg.clone())
        .collect()
}

fn fixture(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(p).expect("fixture")
}

/// A one-instruction program around `body`, with an Account<Thing> called `thing`.
fn program(body: &str) -> String {
    format!(
        "{ID}
        program p {{
            account Thing {{ n: u64, flag: bool, key: Pubkey }}
            accounts Go {{
                #[account(mut)]
                thing: Account<Thing>,
                caller,
                recipient,
                system_program,
            }}
            instruction fn go(ctx, x: u64) -> Result<()> {{
                {body}
                Ok(())
            }}
        }}"
    )
}

/// Whitespace-insensitive contains: macro bodies keep token spacing, prettyplease reformats the rest.
fn has(haystack: &str, needle: &str) -> bool {
    let tight = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    tight(haystack).contains(&tight(needle))
}

fn syn_ok(rust: &str) -> bool {
    syn::parse_file(rust).is_ok()
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn instruction_fn_is_an_instruction() {
    let o = ok(&program("set!(thing.n = x);"));
    let r = squash(&o.rust);
    assert!(has(&r, "#[program] pub mod p {"), "{r}");
    assert!(has(&r, "pub fn go(ctx: Context<Go>, x: u64) -> Result<()>"), "{r}");
    assert!(has(&r, "ctx.accounts.thing.n = x;"), "{r}");
    assert!(has(&r, "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\")"));
    assert!(has(&r, "pub struct Go<'info>"));
    assert!(has(&r, "pub thing: Account<'info, Thing>"));
    assert!(has(&r, "#[account(mut)] pub caller: Signer<'info>"));
    assert!(has(&r, "pub system_program: Program<'info, System>"));
    assert_eq!(o.program.as_deref(), Some("p"));
}

#[test]
fn errors_come_from_their_messages() {
    let o = ok(&format!(
        "{ID} fn a() -> Result<()> {{ err!(\"a print is written once\") }}
         fn b() -> Result<u64> {{ Ok(1) }}
         fn c() -> Result<()> {{ err!(ErrorCode::Failed) }}"
    ));
    let r = squash(&o.rust);
    assert!(
        has(&r, "fn a() -> Result<()> { err!(ErrorCode::APrintIsWrittenOnce) }"),
        "{r}"
    );
    assert!(has(&r, "fn b() -> Result<u64> { Ok(1) }"), "{r}");
    assert!(has(&r, "fn c() -> Result<()> { err!(ErrorCode::Failed) }"), "{r}");
}

#[test]
fn the_first_six_error_codes_are_fixed() {
    let o = ok(&format!("{ID} fn a() -> Result<()> {{ err!(\"custom\") }}"));
    let r = squash(&o.rust);
    assert!(has(&r, "#[error_code(offset = 1)] pub enum ErrorCode {"), "{r}");
    let order = [
        "failed",
        "forbidden",
        "out of range",
        "too early",
        "unauthorized",
        "not enough lamports",
        "custom",
    ];
    let mut at = 0;
    for m in order {
        let i = r[at..]
            .find(&format!("#[msg(\"{m}\")]"))
            .unwrap_or_else(|| panic!("{m} missing or out of order"));
        at += i + 1;
    }
}

#[test]
fn asserts_and_defaults() {
    let o = ok(&program(
        "require!(x > 0);
         require!(x < 10, ErrorCode::OutOfRange);
         forbid!(x == 7);
         not_before!(x);
         not_after!(x);
         require_in!(caller.key() in [Pubkey::default()]);",
    ));
    let r = squash(&o.rust);
    assert!(has(&r, "require!(x > 0, ErrorCode::ARequirementDoesNotHold)"), "{r}");
    assert!(has(&r, "require!(x < 10, ErrorCode::OutOfRange)"), "{r}");
    assert!(has(&r, "require!(!(x == 7), ErrorCode::Forbidden)"), "{r}");
    assert!(
        has(&r, "Clock::get()?.unix_timestamp >= (x) as i64, ErrorCode::TooEarly"),
        "{r}"
    );
    assert!(
        has(&r, "Clock::get()?.unix_timestamp <= (x) as i64, ErrorCode::TooLate"),
        "{r}"
    );
    assert!(has(&r, "ErrorCode::NotInTheList"), "{r}");
    assert!(has(&r, "#[msg(\"a requirement does not hold\")]"), "{r}");
    assert!(has(&r, "#[msg(\"too late\")]"), "{r}");
}

#[test]
fn a_second_error_code_enum_is_refused() {
    let own = |name: &str| format!("{ID} #[error_code] pub enum {name} {{ #[msg(\"zero\")] Zero }} program p {{}}");
    let d = refused(&own("ErrorCode"));
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("tock writes `enum ErrorCode` itself"), "{d:?}");
    ok(&own("VaultError"));
}

#[test]
fn a_message_or_a_code() {
    let o = ok(&program(
        "require!(x > 0, \"a size of zero\"); require!(x < 9, ErrorCode::Failed);",
    ));
    let r = squash(&o.rust);
    assert!(has(&r, "ErrorCode::ASizeOfZero"), "{r}");
    assert!(has(&r, "require!(x < 9, ErrorCode::Failed)"), "{r}");
}

#[test]
fn account_options_are_anchors() {
    let src = format!(
        "{ID} program p {{
            account Thing {{ n: u64 }}
            accounts Open {{
                #[account(init, payer = payer, space = 8 + Thing::INIT_SPACE)]
                thing: Account<Thing>,
                payer,
                system_program,
            }}
            accounts Close {{
                #[account(mut, close = admin)]
                thing: Account<Thing>,
                #[account(mut)]
                admin,
            }}
            accounts Grow {{
                #[account(mut, resize = 64)]
                thing: Account<Thing>,
                payer,
                system_program,
            }}
            instruction fn open(ctx) -> Result<()> {{ Ok(()) }}
            instruction fn close(ctx) -> Result<()> {{ Ok(()) }}
            instruction fn grow(ctx) -> Result<()> {{ Ok(()) }}
        }}"
    );
    let r = squash(&ok(&src).rust);
    assert!(
        has(&r, "#[account(init, payer = payer, space = 8 + Thing::INIT_SPACE)]"),
        "{r}"
    );
    assert!(has(&r, "#[account(mut, close = admin)]"), "{r}");
    assert!(
        has(&r, "realloc = 64, realloc::payer = payer, realloc::zero = false"),
        "{r}"
    );
    assert!(has(&r, "#[account(mut)] pub admin: Signer<'info>"), "{r}");
}

#[test]
fn state_macros() {
    let o = ok(&program(
        "let a = get!(thing.n);
         add!(thing.n);
         add!(thing.n, 5);
         let b = lamports!(caller);
         set!(thing.key = Pubkey::default());",
    ));
    let r = squash(&o.rust);
    assert!(has(&r, "let a = ctx.accounts.thing.n;"), "{r}");
    assert!(has(&r, "checked_add(1)"), "{r}");
    assert!(has(&r, "checked_add(5)"), "{r}");
    assert!(has(&r, "ctx.accounts.caller.to_account_info().lamports()"), "{r}");
    assert!(has(&r, "ctx.accounts.thing.key = Pubkey::default();"), "{r}");
    assert!(
        !r.contains("msg!"),
        "tock logs nothing the program did not ask for: {r}"
    );
}

#[test]
fn a_fn_that_moves_money_says_so() {
    let src = fixture("moves_money.tock");
    let d = refused(&src);
    assert_eq!(
        errors(&d),
        vec!["`promote` moves money and doesn't say so.".to_string()]
    );
    let fixed = src.replace("instruction fn promote", "// moves money\n    instruction fn promote");
    let r = squash(&ok(&fixed).rust);
    assert!(has(&r, "anchor_lang::system_program::transfer"), "{r}");
    assert!(has(&r, "ErrorCode::InsufficientLamports"), "{r}");
}

#[test]
fn an_immutable_account_has_no_mut() {
    let d = refused(&fixture("edit_a_print.tock"));
    let e = errors(&d);
    assert!(!e.is_empty());
    assert!(
        e.iter()
            .all(|m| m == "`print` can't be written here: `PrintRecord` is #[immutable]."),
        "{e:?}"
    );
}

#[test]
fn an_instruction_fn_writes() {
    let src = format!(
        "{ID} program p {{
            account Thing {{ n: u64 }}
            accounts Look {{ thing: Account<Thing> }}
            instruction fn look(ctx) -> Result<()> {{ Ok(()) }}
        }}"
    );
    assert_eq!(errors(&refused(&src)), vec!["`look` writes no account."]);
    ok(&src.replace("instruction fn look", "entry fn look"));
}

#[test]
fn no_logs_strips_logs_and_keeps_events() {
    let src = format!(
        "{ID} program p {{
            account Thing {{ n: u64 }}
            event Leak {{ n: u64 }}
            accounts Go {{ #[account(mut)] thing: Account<Thing> }}
            #[no_logs]
            instruction fn go(ctx) -> Result<()> {{
                log!(\"expensive\");
                msg!(\"also expensive\");
                log!(Leak {{ n: 1 }});
                Ok(())
            }}
        }}"
    );
    let r = squash(&ok(&src).rust);
    assert!(!has(&r, "expensive"), "{r}");
    assert!(has(&r, "emit!(Leak { n: 1 })"), "{r}");
    let all = transpile(
        &src.replace("#[no_logs]", ""),
        &Options {
            strip_logs: true,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(!all.rust.contains("expensive"));
}

#[test]
fn frames_and_aliases() {
    let src = format!(
        "{ID} pub type Ticker = [u8; 8];
         #[immutable] const MAX: Bps = 10;
         pub const MIN: u64 = 1;
         account Feed {{ ticker: Ticker, n: Bps }}"
    );
    let r = squash(&ok(&src).rust);
    assert!(has(&r, "pub type Ticker = [u8; 8];"), "{r}");
    assert!(has(&r, "pub const MAX: Bps = 10;"), "{r}");
    assert!(has(&r, "pub const MIN: u64 = 1;"), "{r}");
    assert!(has(&r, "pub ticker: [u8; 8]"), "{r}");
    assert!(has(&r, "pub type Bps = u64;"), "{r}");
    assert!(has(&r, "#[account] #[derive(InitSpace)] pub struct Feed"), "{r}");
}

#[test]
fn helpers_are_emitted_on_use() {
    let o = ok(&format!(
        "{ID} fn a() -> Result<u64> {{ let f = bps!(100, 250); let p = bonding_curve!(1, 2, 3); let s = compact!(f + p); Ok(f) }}"
    ));
    let r = squash(&o.rust);
    for h in ["fn __tock_bps", "fn __tock_bonding_curve", "fn __tock_compact"] {
        assert!(has(&r, h), "{h}: {r}");
    }
}

#[test]
fn panic_handler_is_the_panic_handler() {
    let r = ok(&format!("{ID} panic_handler!();")).rust;
    assert!(has(&r, "fn custom_panic(info: &core::panic::PanicInfo<'_>)"), "{r}");
    assert!(has(&r, "feature = \"custom-panic\""), "{r}");
}

#[test]
fn diagnostics_look_like_rustc() {
    let src = fixture("open_vault.tock");
    let d = refused(&src);
    let r = render(&d, &src);
    assert!(has(&r, "error[SHI001]: anyone can write `vault`"), "{r}");
    assert!(has(&r, " --> test.tock:14:9"), "{r}");
    assert!(has(&r, "14 |         vault: Account<Vault>,"), "{r}");
}

#[test]
fn examples_are_in_sync() {
    // the generated .rs files in examples/ must match what the compiler produces today
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/trenches/programs");
    let Ok(rd) = std::fs::read_dir(&root) else { return };
    for e in rd.flatten() {
        let shi = e.path().join("src/lib.tock");
        let Ok(src) = std::fs::read_to_string(&shi) else {
            continue;
        };
        let o = ok(&src);
        let committed = std::fs::read_to_string(e.path().join("src/lib.rs")).unwrap_or_default();
        assert_eq!(
            o.rust,
            committed,
            "{} is stale. run `tock build examples/trenches --emit-only`",
            shi.display()
        );
    }
}

#[test]
fn examples_without_logs_still_parse() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/trenches/programs");
    let Ok(rd) = std::fs::read_dir(&root) else { return };
    for e in rd.flatten() {
        let Ok(src) = std::fs::read_to_string(e.path().join("src/lib.tock")) else {
            continue;
        };
        let o = transpile(
            &src,
            &Options {
                strip_logs: true,
                ..Options::default()
            },
        );
        assert!(
            o.is_ok(),
            "{}: {:?}",
            e.path().display(),
            o.err().map(|d| render(&d, &src))
        );
    }
}

/// A USDC vault: positions, a fee treasury, token accounts in and out, and a vault signer with seeds.
fn vault(deposit: &str, withdraw: &str) -> String {
    format!(
        "{ID}
        program vault {{
            unit USDC = 6;
            account Position {{ owner: Pubkey, usdc: USDC }}
            account Treasury {{ admin: Pubkey, fees: USDC }}
            accounts Deposit {{
                #[account(mut, seeds = [b\"position\", caller.key().as_ref()], bump)]
                position: Account<Position>,
                #[account(mut, public, seeds = [b\"treasury\"], bump)]
                treasury: Account<Treasury>,
                #[account(mut)]
                from: Account<anchor_spl::token::TokenAccount>,
                #[account(mut)]
                vault_tokens: Account<anchor_spl::token::TokenAccount>,
                caller,
                token_program,
            }}
            accounts Withdraw {{
                #[account(mut, seeds = [b\"position\", caller.key().as_ref()], bump)]
                position: Account<Position>,
                #[account(mut)]
                to: Account<anchor_spl::token::TokenAccount>,
                #[account(mut)]
                vault_tokens: Account<anchor_spl::token::TokenAccount>,
                /// CHECK: the vault's signer
                #[account(seeds = [b\"vault\"], bump)]
                vault: UncheckedAccount,
                caller,
                token_program,
            }}
            // moves money
            instruction fn deposit(ctx, amount: USDC, fee: USDC) -> Result<()> {{
                {deposit}
                Ok(())
            }}
            // moves money
            instruction fn withdraw(ctx, amount: USDC) -> Result<()> {{
                {withdraw}
                Ok(())
            }}
        }}"
    )
}

const PAY_OUT: &str = "set!(position.usdc = get!(position.usdc) - amount);
    transfer!(vault_tokens => to, amount, vault);";

fn shi006(d: &[Diag]) -> Vec<&Diag> {
    d.iter().filter(|x| x.code == Some("SHI006")).collect()
}

#[test]
fn a_transfer_signed_by_the_user_is_a_plain_token_transfer() {
    let o = ok(&vault(
        "transfer!(from => vault_tokens, amount, caller); add!(position.usdc, amount);",
        PAY_OUT,
    ));
    for part in [
        "anchor_spl::token::transfer(CpiContext::new(anchor_spl::token::ID, anchor_spl::token::Transfer {",
        "from: ctx.accounts.from.to_account_info(),",
        "to: ctx.accounts.vault_tokens.to_account_info(),",
        "authority: ctx.accounts.caller.to_account_info(),",
    ] {
        assert!(has(&o.rust, part), "no `{part}` in:\n{}", o.rust);
    }
}

#[test]
fn a_transfer_signed_by_the_program_writes_its_signer_seeds() {
    let o = ok(&vault(
        "transfer!(from => vault_tokens, amount, caller); add!(position.usdc, amount);",
        PAY_OUT,
    ));
    assert!(
        has(&o.rust, "CpiContext::new_with_signer(anchor_spl::token::ID,"),
        "{}",
        o.rust
    );
    assert!(has(&o.rust, "&[&[b\"vault\", &[ctx.bumps.vault]]]"), "{}", o.rust);
}

#[test]
fn a_transfer_needs_a_signer_or_an_account_with_seeds() {
    let d = refused(&vault(
        "transfer!(from => vault_tokens, amount, vault_tokens); add!(position.usdc, amount);",
        PAY_OUT,
    ));
    assert!(!errors(&d).is_empty(), "{d:?}");
}

#[test]
fn a_deposit_that_takes_nothing_in_is_money_from_nowhere() {
    let d = refused(&vault("add!(position.usdc, amount);", PAY_OUT));
    let e = shi006(&d);
    assert_eq!(e.len(), 1, "{d:?}");
    assert!(
        e[0].msg.contains("creates `amount` USDC out of nothing"),
        "{}",
        e[0].msg
    );
}

#[test]
fn a_payout_that_lowers_no_balance_is_refused() {
    let d = refused(&vault(
        "transfer!(from => vault_tokens, amount, caller); add!(position.usdc, amount);",
        "transfer!(vault_tokens => to, amount, vault);",
    ));
    let e = shi006(&d);
    assert!(
        e[0].msg.contains("pays out `amount` USDC and no balance goes down"),
        "{}",
        e[0].msg
    );
}

#[test]
fn a_fee_split_across_two_balances_adds_up() {
    ok(&vault(
        "transfer!(from => vault_tokens, amount, caller);
         add!(position.usdc, amount - fee);
         add!(treasury.fees, fee);",
        PAY_OUT,
    ));
}

#[test]
fn each_way_through_a_branch_is_checked_on_its_own() {
    // both arms add up, though neither alone matches the code around it
    ok(&vault(
        "transfer!(from => vault_tokens, amount, caller);
         if fee > 0 {
             add!(position.usdc, amount - fee);
             add!(treasury.fees, fee);
         } else {
             add!(position.usdc, amount);
         }",
        PAY_OUT,
    ));
    // one arm forgets the fee: the error names that arm
    let d = refused(&vault(
        "transfer!(from => vault_tokens, amount, caller);
         if fee > 0 {
             add!(position.usdc, amount - fee);
         } else {
             add!(position.usdc, amount);
         }",
        PAY_OUT,
    ));
    let e = shi006(&d);
    assert_eq!(e.len(), 1, "{d:?}");
    assert!(e[0].msg.contains("loses track of `fee` USDC"), "{}", e[0].msg);
    assert!(e[0].label.starts_with("when `fee > 0`:"), "{}", e[0].label);
}

#[test]
fn a_branch_with_no_else_still_has_two_ways_through() {
    let d = refused(&vault(
        "if fee > 0 { transfer!(from => vault_tokens, amount, caller); }
         add!(position.usdc, amount);",
        PAY_OUT,
    ));
    let e = shi006(&d);
    assert!(e[0].label.starts_with("when not `fee > 0`:"), "{}", e[0].label);
}

#[test]
fn money_moved_in_a_loop_is_not_summed() {
    ok(&vault(
        "transfer!(from => vault_tokens, amount, caller);
         for _ in 0..2 { add!(position.usdc, amount); }",
        PAY_OUT,
    ));
}

#[test]
fn mints_on_a_fn_is_on_purpose() {
    let src = vault("add!(position.usdc, amount);", PAY_OUT).replace(
        "// moves money\n            instruction fn deposit",
        "// moves money\n            #[mints]\n            instruction fn deposit",
    );
    assert!(src.contains("#[mints]"));
    let o = ok(&src);
    assert!(!o.rust.contains("mints]"), "the attribute is tock's, not Rust's");
}

#[test]
fn a_constraint_keeps_its_double_equals() {
    // prettyplease prints attribute tokens with a space after every `=`; tock joins them back
    let o = ok(&program("").replace(
        "#[account(mut)]\n                thing: Account<Thing>,",
        "#[account(mut, constraint = thing.key == caller.key() && thing.n != 0, \
         constraint = match thing.n { 0 => false, _ => true })]\n                thing: Account<Thing>,",
    ));
    assert!(o.rust.contains("thing.key == caller.key()"), "{}", o.rust);
    assert!(has(&o.rust, "0 => false"), "{}", o.rust);
    assert!(!o.rust.contains("= =") && !o.rust.contains("= >"), "{}", o.rust);
    // and it still parses as Rust
    assert!(syn_ok(&o.rust), "{}", o.rust);
}

#[test]
fn rejoining_equals_leaves_strings_alone() {
    let o = ok(&program("require!(x == 1, \"x = = 1 is not rust\");"));
    assert!(
        o.rust.contains("x = = 1 is not rust"),
        "a message is the user's words: {}",
        o.rust
    );
    assert!(o.rust.contains("x == 1"), "{}", o.rust);
}

/// A SOL/USDC market with a price and a borrower who owes USDC.
fn market(body: &str) -> String {
    format!(
        "{ID}
        program m {{
            unit USDC = 6;
            unit SOL = 9;
            price SOL_USDC = 8 USDC / SOL;
            account Market {{ admin: Pubkey, price: SOL_USDC, cap: USDC }}
            accounts Quote {{
                #[account(has_one = admin)]
                market: Account<Market>,
                admin,
            }}
            entry fn quote(ctx, amount: SOL) -> Result<()> {{
                {body}
                Ok(())
            }}
        }}"
    )
}

fn shi007(d: &[Diag]) -> Vec<&Diag> {
    d.iter().filter(|x| x.code == Some("SHI007")).collect()
}

#[test]
fn a_price_is_a_u64_that_says_what_it_prices() {
    let o = ok(&market(""));
    assert!(
        has(&o.rust, "/// price SOL_USDC: a price, USDC per SOL (8 decimals)."),
        "{}",
        o.rust
    );
    assert!(
        has(&o.rust, "#[allow(non_camel_case_types)] pub type SOL_USDC = u64;"),
        "{}",
        o.rust
    );
    assert!(has(&o.rust, "pub const SOL_USDC_DECIMALS: u8 = 8;"), "{}", o.rust);
}

#[test]
fn a_price_needs_quote_per_base() {
    let d = refused(&market("").replace("price SOL_USDC = 8 USDC / SOL;", "price SOL_USDC = 8 USDC SOL;"));
    assert!(errors(&d).iter().any(|e| e.contains("quote per base")), "{d:?}");
}

#[test]
fn a_conversion_with_the_right_power_of_ten_passes() {
    ok(&market("let v: USDC = amount * get!(market.price) / 100_000_000_000;"));
    ok(&market(
        "let v: USDC = ((amount as u128) * (get!(market.price) as u128) \
         / 10u128.pow(SOL_DECIMALS as u32 + SOL_USDC_DECIMALS as u32 - USDC_DECIMALS as u32)) as u64;",
    ));
    ok(&market(
        "let v: USDC = amount.checked_mul(get!(market.price)).unwrap() / 100_000_000_000;",
    ));
}

#[test]
fn a_conversion_off_by_a_power_of_ten_is_refused_with_the_fix() {
    let d = refused(&market("let v: USDC = amount * get!(market.price) / 1_000_000_000;"));
    let e = shi007(&d);
    assert_eq!(e.len(), 1, "{d:?}");
    assert!(e[0].msg.contains("`v` comes out 100x too big"), "{}", e[0].msg);
    assert_eq!(e[0].label, "divide by 100 more");
    let d = refused(&market(
        "let v: USDC = amount * get!(market.price) / 100_000_000_000_000;",
    ));
    assert!(shi007(&d)[0].msg.contains("1,000x too small"), "{d:?}");
}

#[test]
fn dividing_by_a_price_instead_of_multiplying_is_the_wrong_asset() {
    let d = refused(&market("let v: USDC = amount / get!(market.price);"));
    assert!(
        shi007(&d)[0].msg.contains("is USDC, but it gets SOL² per USDC"),
        "{d:?}"
    );
}

#[test]
fn a_comparison_with_a_conversion_is_checked_too() {
    let d = refused(&market(
        "require!(amount * get!(market.price) <= get!(market.cap), \"cap\");",
    ));
    assert!(shi007(&d)[0].msg.contains("this compares `market.cap`"), "{d:?}");
}

#[test]
fn an_untyped_number_makes_a_conversion_unknown_not_wrong() {
    ok(&market("let r: u64 = 3; let v: USDC = amount * r / 1_000_000_000;"));
    ok(&market("let v: USDC = amount * 2 / 1_000;"));
}

#[test]
fn owed_marks_money_owed_so_a_loan_adds_up() {
    let lend = |borrow: &str| {
        format!(
            "{ID}
            program l {{
                unit USDC = 6;
                account Loan {{ owner: Pubkey, #[owed] debt: USDC }}
                accounts Borrow {{
                    #[account(mut, has_one = owner, seeds = [b\"loan\", owner.key().as_ref()], bump)]
                    loan: Account<Loan>,
                    #[account(mut)]
                    to: Account<anchor_spl::token::TokenAccount>,
                    #[account(mut)]
                    pool_tokens: Account<anchor_spl::token::TokenAccount>,
                    /// CHECK: the pool's signer
                    #[account(seeds = [b\"pool\"], bump)]
                    pool: UncheckedAccount,
                    owner: Signer,
                    token_program,
                }}
                // moves money
                instruction fn borrow(ctx, amount: USDC) -> Result<()> {{
                    {borrow}
                    transfer!(pool_tokens => to, amount, pool);
                    Ok(())
                }}
            }}"
        )
    };
    let o = ok(&lend("add!(loan.debt, amount);"));
    assert!(
        !o.rust.contains("owed"),
        "#[owed] is tock's word, not Rust's: {}",
        o.rust
    );
    let d = refused(&lend(""));
    assert!(shi006(&d)[0].msg.contains("pays out `amount` USDC"), "{d:?}");
}

// --- SHI004: a program the caller picks -------------------------------------------------

#[test]
fn an_address_the_caller_sends_is_no_pin() {
    let call = |args: &str, pin: &str, params: &str| {
        let src = format!(
            "{ID}
            program p {{
                pub const HOME: Pubkey = pubkey!(\"Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS\");
                account Config {{ home: Pubkey }}
                {args}
                accounts Call {{
                    #[account(seeds = [b\"config\"], bump)]
                    config: Account<Config>,
                    #[account(address = {pin})]
                    to_program: UncheckedAccount,
                    caller,
                }}
                entry fn call({params}) -> Result<()> {{ Ok(()) }}
            }}"
        );
        match transpile(&src, &Options::default()) {
            Ok(o) => o.diags,
            Err(d) => d,
        }
        .into_iter()
        .filter(|d| d.code == Some("SHI004"))
        .collect::<Vec<_>>()
    };
    let d = call("#[instruction(to: Pubkey)]", "to", "ctx, to: Pubkey");
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].label.contains("the caller picks `to`"), "{}", d[0].label);
    let d = call(
        "#[instruction(n: u64, to: Pubkey)]",
        "to.key()",
        "ctx, n: u64, to: Pubkey",
    );
    assert_eq!(d.len(), 1, "{d:?}");
    // a constant, a stored key, and an argument that is not the address
    for (args, pin, params) in [
        ("", "HOME", "ctx"),
        ("", "config.home", "ctx"),
        ("#[instruction(to: Pubkey)]", "HOME", "ctx, to: Pubkey"),
        // a stored key that an argument shares its name with
        ("#[instruction(home: u64)]", "config.home", "ctx, home: u64"),
    ] {
        let d = call(args, pin, params);
        assert!(d.is_empty(), "{pin}: {d:?}");
    }
}

// --- SHI003: an account nothing checks --------------------------------------------------

#[test]
fn an_unchecked_account_is_one_however_it_is_wrapped() {
    let codes = |ty: &str, pin: &str| -> Vec<&str> {
        let src = format!(
            "{ID}
            program p {{
                accounts Read {{
                    /// CHECK: nothing does
                    {pin}
                    from: {ty},
                    caller,
                }}
                entry fn read(ctx) -> Result<()> {{ Ok(()) }}
            }}"
        );
        let all = match transpile(&src, &Options::default()) {
            Ok(o) => o.diags,
            Err(d) => d,
        };
        all.into_iter()
            .filter(|d| d.is_error())
            .filter_map(|d| d.code)
            .collect()
    };
    for raw in ["UncheckedAccount", "AccountInfo"] {
        for ty in [
            raw.to_string(),
            format!("Option<{raw}>"),
            format!("Option<{raw}<'info>>"),
            format!("Box<{raw}>"),
            format!("Option<Box<{raw}>>"),
            format!("anchor_lang::prelude::{raw}"),
            format!("Option<anchor_lang::prelude::{raw}>"),
            format!("core::option::Option<{raw}>"),
        ] {
            assert_eq!(codes(&ty, ""), ["SHI003"], "{ty}");
            let pin = "#[account(owner = anchor_lang::system_program::ID)]";
            assert!(codes(&ty, pin).is_empty(), "{ty}\n{:?}", codes(&ty, pin));
        }
    }
    assert_eq!(codes("Option<Program<'info>>", ""), ["SHI004"]);
    for ty in ["Option<Program<'info, System>>", "Option<Signer>", "Box<Sysvar<Clock>>"] {
        assert!(codes(ty, "").is_empty(), "{ty}\n{:?}", codes(ty, ""));
    }
}
