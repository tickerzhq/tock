//! SHI013: an instruction that moves a field another instruction checks a limit on, without that
//! check, is refused. A program that only looks like it is not.

use tock::{transpile, Diag, Options};

/// A lending program with `withdraw`, which checks the loan, and `items` after it.
fn lending(items: &str) -> String {
    program(&format!(
        "instruction fn withdraw(ctx, amount: u64) -> Result<()> {{
            set!(loan.collateral = get!(loan.collateral) - amount);
            require!(get!(loan.debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");
            Ok(())
        }}
        {items}"
    ))
}

/// Accounts for every instruction the tests write, around `items`.
fn program(items: &str) -> String {
    let mut accounts = String::new();
    for name in ["Withdraw", "Borrow", "Go"] {
        accounts.push_str(&format!(
            "accounts {name} {{
                #[account(mut, has_one = owner)]
                loan: Account<Loan>,
                #[account(mut, seeds = [b\"market\"], bump)]
                market: Account<Market>,
                owner: Signer,
            }}\n"
        ));
    }
    format!(
        "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
        program p {{
            account Market {{ price: u64, reserves: u64, fees: u64, index: u64 }}
            account Loan {{
                owner: Pubkey,
                lender: Pubkey,
                collateral: u64,
                locked: u64,
                #[owed]
                debt: u64,
                at: i64,
            }}
            {accounts}
            {items}
        }}"
    )
}

fn found(src: &str) -> Vec<Diag> {
    let all = match transpile(src, &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    };
    let others: Vec<_> = all
        .iter()
        .filter(|d| d.is_error() && d.code != Some("SHI013"))
        .collect();
    assert!(others.is_empty(), "{others:?}");
    all.into_iter().filter(|d| d.code == Some("SHI013")).collect()
}

/// What tock found by following the account, without what it says of code it can't read.
fn followed(src: &str) -> Vec<Diag> {
    let unread = [
        "can write an `impl` that runs where no call is written",
        "an `impl` there can run where no call is written",
        "one may be called `msg` or `Clone`",
        "it may bring in a macro called `msg` or `Clone`",
    ];
    let mut all = found(src);
    all.retain(|d| !unread.iter().any(|u| d.label.contains(u)));
    all
}

fn go(body: &str) -> String {
    format!("instruction fn go(ctx, amount: u64) -> Result<()> {{ {body} Ok(()) }}")
}

#[test]
fn a_way_around_the_check_is_refused() {
    for body in [
        // Euler: a donation, however it is written
        "set!(loan.collateral = get!(loan.collateral) - amount); add!(market.reserves, amount);",
        "ctx.accounts.loan.collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; loan.collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; loan.collateral = loan.collateral.checked_sub(amount).unwrap();",
        "let left = get!(loan.collateral) - amount; set!(loan.collateral = left);",
        "let part = amount / 2 + 1; set!(loan.collateral = get!(loan.collateral) - part);",
        "if amount > 5 { set!(loan.collateral = get!(loan.collateral) - amount); }",
        "set!(loan.collateral = 0);",
        "let all = get!(loan.collateral); set!(loan.collateral = get!(loan.collateral) - all);",
        // checking something else is not the check
        "require!(amount > 0, \"zero\"); set!(loan.collateral = get!(loan.collateral) - amount);",
        "require!(amount <= get!(loan.collateral), \"too much\"); set!(loan.collateral = get!(loan.collateral) - amount);",
        // the other side: more debt, no check
        "add!(loan.debt, amount);",
        "ctx.accounts.loan.debt += amount;",
        // in a helper, in a method
        "take(&mut ctx.accounts.loan, amount)?;",
        "ctx.accounts.loan.lower(amount);",
        // a comparison nothing stops on
        "set!(loan.collateral = get!(loan.collateral) - amount);
         let fine = get!(loan.debt) <= get!(loan.collateral); log!(\"{}\", fine);",
    ] {
        let src = lending(&format!(
            "internal fn take(loan: &mut Account<Loan>, n: u64) -> Result<()> {{ loan.collateral -= n; Ok(()) }}
             impl Loan {{ fn lower(&mut self, n: u64) {{ self.collateral -= n; }} }}
             {}",
            go(body)
        ));
        let d = found(&src);
        assert_eq!(d.len(), 1, "{body}\n{d:?}");
    }
}

#[test]
fn the_same_check_in_any_form_is_enough() {
    for body in [
        "set!(loan.collateral = get!(loan.collateral) - amount);
         require!(get!(loan.debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");",
        "require!(get!(loan.debt) <= get!(loan.collateral) - amount, \"under water\");
         set!(loan.collateral = get!(loan.collateral) - amount);",
        "set!(loan.collateral = get!(loan.collateral) - amount); healthy(&ctx.accounts.loan)?;",
        "set!(loan.collateral = get!(loan.collateral) - amount); ctx.accounts.loan.check()?;",
        "set!(loan.collateral = get!(loan.collateral) - amount);
         if get!(loan.debt) > get!(loan.collateral) { return err!(ErrorCode::Forbidden); }",
        "set!(loan.collateral = get!(loan.collateral) - amount);
         forbid!(get!(loan.debt) > get!(loan.collateral), \"under water\");",
        "let loan = &mut ctx.accounts.loan; loan.collateral -= amount;
         let worth = loan.collateral as u128 * 9 / 10; require!(loan.debt as u128 <= worth, \"under water\");",
        "let free = get!(loan.collateral).checked_sub(get!(loan.debt)).unwrap(); require!(amount <= free, \"too much\");
         set!(loan.collateral = get!(loan.collateral) - amount);",
        // no debt, no limit
        "require!(get!(loan.debt) == 0, \"repay first\"); set!(loan.collateral = get!(loan.collateral) - amount);",
        "forbid!(get!(loan.debt) > 0, \"repay first\"); set!(loan.collateral = 0);",
    ] {
        let src = lending(&format!(
            "internal fn healthy(l: &Account<Loan>) -> Result<()> {{
                require!(l.debt <= bps!(l.collateral, 9_000), \"under water\"); Ok(())
             }}
             impl Loan {{ fn check(&self) -> Result<()> {{ require!(self.debt <= self.collateral, \"no\"); Ok(()) }} }}
             {}",
            go(body)
        ));
        let d = found(&src);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
}

#[test]
fn what_makes_a_loan_safer_or_is_no_choice_of_the_callers_is_fine() {
    for body in [
        // more collateral, less debt
        "add!(loan.collateral, amount);",
        "require!(amount <= get!(loan.debt), \"too much\"); set!(loan.debt = get!(loan.debt) - amount);",
        // interest: the program works out how much, not the caller
        "add!(loan.debt, get!(loan.debt) * get!(market.index) / 1_000);",
        // a fee on what is there
        "set!(loan.collateral = get!(loan.collateral) - get!(loan.collateral) * 5 / 10_000);",
        // repaying out of collateral moves both
        "set!(loan.collateral = get!(loan.collateral) - amount); set!(loan.debt = get!(loan.debt) - amount);",
        // both start over
        "set!(loan.collateral = 0); set!(loan.debt = 0);",
        // another field of the same account
        "add!(loan.locked, amount);",
        "set!(market.reserves = get!(market.reserves) - amount);",
        // handed whole to code tock can't see
        "set!(loan.collateral = get!(loan.collateral) - amount); other::settle(&mut ctx.accounts.loan, amount)?;",
    ] {
        let d = found(&lending(&go(body)));
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
}

#[test]
fn a_debt_checked_in_borrow_holds_everywhere() {
    let borrow = "instruction fn borrow(ctx, amount: u64) -> Result<()> {
        let worth = (get!(loan.collateral) as u128 * get!(market.price) as u128 / 1_000_000) as u64;
        require!(get!(loan.debt) + amount <= bps!(worth, 7_500), \"too much\");
        add!(loan.debt, amount);
        Ok(())
    }";
    for (body, n) in [
        ("set!(loan.collateral = get!(loan.collateral) - amount);", 1),
        ("add!(loan.debt, amount);", 1),
        ("add!(loan.collateral, amount);", 0),
        (
            "require!(amount <= get!(loan.debt), \"no\"); set!(loan.debt = get!(loan.debt) - amount);",
            0,
        ),
    ] {
        let d = found(&program(&format!("{borrow} {}", go(body))));
        assert_eq!(d.len(), n, "{body}\n{d:?}");
    }
}

#[test]
fn someone_elses_instruction_is_not_a_way_around() {
    let with = |fields: &str| {
        found(&lending(&format!(
            "account Desk {{ admin: Pubkey }}
            accounts Seize {{ {fields} }}
            instruction fn seize(ctx, amount: u64) -> Result<()> {{
                set!(loan.collateral = get!(loan.collateral) - amount);
                Ok(())
            }}"
        )))
    };
    for fields in [
        // a lender who seizes the collateral of a loan that is late
        "#[account(mut, has_one = lender)] loan: Account<Loan>, lender: Signer,",
        "#[account(mut, constraint = loan.lender == lender.key())] loan: Account<Loan>, lender: Signer,",
        "#[account(mut, constraint = loan.lender == bank.key())] loan: Account<Loan>, bank: Signer,",
        // an admin who settles one, by way of the desk the loan belongs to
        "#[account(mut, constraint = loan.lender == desk.key())] loan: Account<Loan>,
         #[account(has_one = admin)] desk: Account<Desk>, admin,",
        "#[account(mut, constraint = bank.key() == loan.lender && amount > 0)] loan: Account<Loan>, bank: Signer,",
        "#[account(mut, has_one = owner)] loan: Account<Loan>, owner: SystemAccount, #[account(address = loan.lender)] bank: Signer,",
        // the program's one desk, and its admin
        "#[account(mut, constraint = loan.lender != admin.key())] loan: Account<Loan>,
         #[account(seeds = [b\"desk\"], bump, has_one = admin)] desk: Account<Desk>, admin,",
        // checked where the account is
        "#[account(mut, has_one = owner, constraint = loan.debt == 0)] loan: Account<Loan>, owner: Signer,",
    ] {
        let d = with(fields);
        assert!(d.is_empty(), "{fields}\n{d:?}");
    }
    for fields in [
        "#[account(mut, constraint = loan.owner == user.key())] loan: Account<Loan>, user: Signer,",
        // anyone
        "#[account(mut, public)] loan: Account<Loan>, caller,",
        // the review's: another key is named, and nobody has to have it
        "#[account(mut, constraint = loan.lender == loan.lender && bank.key() == bank.key())] loan: Account<Loan>, bank: Signer,",
        "#[account(mut, constraint = loan.lender != bank.key())] loan: Account<Loan>, bank: Signer,",
        "#[account(mut, constraint = loan.lender == bank.key() || amount > 0)] loan: Account<Loan>, bank: Signer,",
        "#[account(mut, constraint = loan.lender == loan.lender, has_one = lender)] loan: Account<Loan>, #[account(mut)] lender: SystemAccount, bank: Signer,",
        "#[account(mut, constraint = keys(loan.lender, bank.key()))] loan: Account<Loan>, bank: Signer,",
        // a desk is anyone's to make, and this one has nothing to do with the loan
        "#[account(mut, constraint = loan.lender != desk.key())] loan: Account<Loan>,
         #[account(has_one = admin)] desk: Account<Desk>, admin,",
        // the loan's own desk, whose admin doesn't sign
        "#[account(mut, constraint = loan.lender == desk.key())] loan: Account<Loan>,
         #[account(constraint = desk.admin == desk.admin)] desk: Account<Desk>, caller,",
        // found by the key of whoever signs, who can be the owner
        "#[account(mut, seeds = [b\"loan\", user.key().as_ref()], bump)] loan: Account<Loan>, user: Signer,",
        // the owner, with an admin beside them
        "#[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer,
         #[account(has_one = admin)] desk: Account<Desk>, admin,",
    ] {
        let d = with(fields);
        assert_eq!(d.len(), 1, "{fields}\n{d:?}");
    }
}

#[test]
fn a_check_that_is_no_limit_asks_nothing_of_others() {
    for (first, then) in [
        // paying a price out of a balance
        (
            "require!(get!(loan.collateral) >= get!(loan.locked), \"no\");
             set!(loan.collateral = get!(loan.collateral) - get!(loan.locked));",
            "set!(loan.collateral = get!(loan.collateral) - amount);",
        ),
        // a check on the clock, with a move beside it
        (
            "require!(get!(loan.at) > 0, \"no\"); set!(loan.collateral = get!(loan.collateral) - amount);",
            "set!(loan.collateral = get!(loan.collateral) - amount);",
        ),
        // equality: a state, not a limit
        (
            "set!(loan.collateral = get!(loan.collateral) - amount);
             require!(get!(loan.collateral) == get!(loan.locked), \"no\");",
            "set!(loan.collateral = get!(loan.collateral) - amount);",
        ),
        // two accounts, not one
        (
            "set!(loan.collateral = get!(loan.collateral) - amount);
             require!(get!(loan.collateral) >= get!(market.fees), \"no\");",
            "set!(loan.collateral = get!(loan.collateral) - amount);",
        ),
    ] {
        let src = program(&format!(
            "instruction fn withdraw(ctx, amount: u64) -> Result<()> {{ {first} Ok(()) }} {}",
            go(then)
        ));
        let d = found(&src);
        assert!(d.is_empty(), "{first}\n{d:?}");
    }
}

#[test]
fn a_health_check_in_fixed_point_is_read() {
    // the loan is priced with shifts, in a method, and the amount comes in a struct
    let src = program(
        "struct Change { amount: u64 }
        impl Loan {
            fn healthy(&self, m: &Market) -> Result<()> {
                let worth = (self.collateral as u128 * m.price as u128) >> 32;
                require!(worth * 9_000 / 10_000 >= self.debt as u128, \"under water\");
                Ok(())
            }
        }
        instruction fn withdraw(ctx, c: Change) -> Result<()> {
            let loan = &mut ctx.accounts.loan;
            loan.collateral = loan.collateral.checked_sub(c.amount).ok_or(ErrorCode::OutOfRange)?;
            loan.healthy(&ctx.accounts.market)?;
            Ok(())
        }
        instruction fn go(ctx, c: Change) -> Result<()> {
            let loan = &mut ctx.accounts.loan;
            loan.collateral = loan.collateral.checked_sub(c.amount).ok_or(ErrorCode::OutOfRange)?;
            ctx.accounts.market.reserves += c.amount;
            Ok(())
        }",
    );
    let d = found(&src);
    assert_eq!(d.len(), 1, "{d:?}");
}

#[test]
fn a_swap_checked_for_slippage_leaves_the_fees_alone() {
    let src = "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
    program amm {
        account Pool { admin: Pubkey, x: u64, y: u64 }
        accounts Swap { #[account(mut, public, seeds = [b\"pool\"], bump)] pool: Account<Pool>, caller }
        accounts Skim { #[account(mut, has_one = admin)] pool: Account<Pool>, admin }
        instruction fn swap(ctx, x_in: u64, least: u64) -> Result<()> {
            let out = get!(pool.y) * x_in / (get!(pool.x) + x_in);
            require!(out >= least, \"slippage\");
            add!(pool.x, x_in);
            set!(pool.y = get!(pool.y) - out);
            Ok(())
        }
        instruction fn skim(ctx, amount: u64) -> Result<()> {
            set!(pool.y = get!(pool.y) - amount);
            Ok(())
        }
    }";
    let d = found(src);
    assert!(d.is_empty(), "{d:?}");
}

/// `body` in an instruction beside `withdraw`, with helpers that call themselves.
fn round(body: &str) -> Vec<Diag> {
    found(&lending(&format!(
        "internal fn again(n: u64) -> u64 {{ if n == 0 {{ 0 }} else {{ again(n - 1) }} }}
         internal fn even(n: u64) -> bool {{ if n == 0 {{ true }} else {{ odd(n - 1) }} }}
         internal fn odd(n: u64) -> bool {{ if n == 0 {{ false }} else {{ even(n - 1) }} }}
         internal fn turn(l: &mut Account<Loan>, a: u64, b: u64, n: u64) {{
             l.collateral -= a; if n > 0 {{ turn(l, b, n, 0); }}
         }}
         internal fn take_all(l: &mut Account<Loan>, by: u64, n: u64) -> Result<()> {{
             l.collateral -= by;
             if n == 0 {{ require!(l.debt <= l.collateral, \"no\"); return Ok(()); }}
             take_all(l, by, n - 1)
         }}
         internal fn take_some(l: &mut Account<Loan>, by: u64, n: u64) -> Result<()> {{
             l.collateral -= by;
             if n == 0 {{ return Ok(()); }}
             if n == 1 {{ require!(l.debt <= l.collateral, \"no\"); return Ok(()); }}
             take_some(l, by, n - 1)
         }}
         {}",
        go(body)
    )))
}

#[test]
fn a_helper_that_calls_itself_hides_nothing() {
    for body in [
        "let n = again(amount); set!(loan.collateral = get!(loan.collateral) - n);",
        "let _ = again(0); set!(loan.collateral = get!(loan.collateral) - amount);",
        "set!(loan.collateral = get!(loan.collateral) - amount); let _ = again(0);",
        "let _ = even(4); set!(loan.collateral = get!(loan.collateral) - amount);",
        // what the caller picked comes round to the place that is taken away
        "turn(&mut ctx.accounts.loan, 0, 0, amount);",
        "take_some(&mut ctx.accounts.loan, amount, amount)?;",
        "take_some(&mut ctx.accounts.loan, amount, 0)?;",
        "let _ = again(100); set!(loan.collateral = get!(loan.collateral) - amount);",
        "take_all(&mut ctx.accounts.loan, amount, 3)?; set!(loan.collateral = get!(loan.collateral) - amount);",
    ] {
        assert_eq!(round(body).len(), 1, "{body}");
    }
    for body in [
        "let _ = again(amount);",
        "take_all(&mut ctx.accounts.loan, amount, 3)?;",
        "take_some(&mut ctx.accounts.loan, amount, 3)?;",
        "let _ = again(0); set!(loan.collateral = get!(loan.collateral) - amount);
         require!(get!(loan.debt) <= get!(loan.collateral), \"no\");",
        "set!(loan.collateral = get!(loan.collateral) - amount); let _ = even(amount);
         require!(get!(loan.debt) <= get!(loan.collateral), \"no\");",
    ] {
        let d = round(body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
}

/// `body` beside `withdraw`, with a helper that is told whether to check.
fn told(body: &str) -> Vec<Diag> {
    found(&lending(&format!(
        "internal fn take(l: &mut Account<Loan>, by: u64, check: bool) -> Result<()> {{
             l.collateral -= by;
             if check {{ require!(l.debt <= l.collateral, \"no\"); }}
             Ok(())
         }}
         internal fn unless(l: &mut Account<Loan>, by: u64, trusted: bool) -> Result<()> {{
             l.collateral -= by;
             require!(trusted || l.debt <= l.collateral, \"no\");
             Ok(())
         }}
         internal fn big(n: u64) -> bool {{ if n < 5 {{ return false; }} true }}
         internal fn step(l: &mut Account<Loan>, by: u64, kind: u8) -> Result<()> {{
             l.collateral -= by;
             match kind {{ 0 => {{}} _ => require!(l.debt <= l.collateral, \"no\") }}
             Ok(())
         }}
         {}",
        go(body)
    )))
}

#[test]
fn a_helper_told_not_to_check_is_found() {
    for (body, bad) in [
        ("take(&mut ctx.accounts.loan, amount, false)?;", 1),
        ("take(&mut ctx.accounts.loan, amount, true)?;", 0),
        ("take(&mut ctx.accounts.loan, amount, amount > 5)?;", 1),
        ("let check = false; take(&mut ctx.accounts.loan, amount, check)?;", 1),
        ("let check = !false; take(&mut ctx.accounts.loan, amount, check)?;", 0),
        (
            "let mut check = false; if amount > 5 { check = true; } take(&mut ctx.accounts.loan, amount, check)?;",
            1,
        ),
        (
            "let mut check = true; if amount > 5 { check = false; } take(&mut ctx.accounts.loan, amount, check)?;",
            1,
        ),
        ("unless(&mut ctx.accounts.loan, amount, true)?;", 1),
        ("unless(&mut ctx.accounts.loan, amount, false)?;", 0),
        ("take(&mut ctx.accounts.loan, amount, big(amount))?;", 1),
        ("step(&mut ctx.accounts.loan, amount, 0)?;", 1),
        ("step(&mut ctx.accounts.loan, amount, 1)?;", 0),
    ] {
        assert_eq!(told(body).len(), bad, "{body}");
    }
}

#[test]
fn calls_too_deep_to_read_are_refused_not_let_through() {
    let chain = |n: usize| {
        let mut all = "internal fn f0(n: u64) -> u64 { n }".to_string();
        for i in 1..=n {
            all += &format!(" internal fn f{i}(n: u64) -> u64 {{ f{}(n) }}", i - 1);
        }
        let take = "set!(loan.collateral = get!(loan.collateral) - amount);";
        found(&lending(&format!(
            "{all} {}",
            go(&format!("let _ = f{n}(amount); {take}"))
        )))
    };
    for n in [1, 8, 40, 90] {
        assert_eq!(chain(n).len(), 1, "{n}");
    }
    // each calls the one before it twice: a million calls, and it still ends
    let mut all = "internal fn g0(n: u64) -> u64 { n }".to_string();
    for i in 1..=20 {
        all += &format!(" internal fn g{i}(n: u64) -> u64 {{ g{0}(n) + g{0}(n) }}", i - 1);
    }
    let began = std::time::Instant::now();
    let d = found(&lending(&format!("{all} {}", go("let _ = g20(amount);"))));
    assert_eq!(d.len(), 1);
    assert!(d[0].msg.contains("too much to follow"), "{}", d[0].msg);
    assert!(began.elapsed().as_secs() < 20, "{:?}", began.elapsed());
}

#[test]
fn the_message_names_the_instruction_that_checks() {
    let d = &found(&lending(&go("set!(loan.collateral = get!(loan.collateral) - amount);")))[0];
    assert_eq!(
        d.msg,
        "`go` lowers `loan.collateral` and never checks it against `loan.debt`."
    );
    assert!(d.label.starts_with("`withdraw` makes that check (line "), "{}", d.label);
}

#[test]
fn a_helper_is_the_one_its_path_names() {
    let modules = "mod unrelated { pub fn healthy(loan: &Loan) -> bool { true } }
        mod lending {
            pub fn healthy(loan: &Loan) -> bool { loan.debt <= loan.collateral * 9 / 10 }
        }";
    let lower = |module: &str| {
        lending(&format!(
            "{modules} {}",
            go(&format!(
                "let loan = &mut ctx.accounts.loan; loan.collateral -= amount;
                require!({module}::healthy(loan), \"under water\");"
            ))
        ))
    };
    assert!(found(&lower("lending")).is_empty());
    // the other one checks nothing
    assert_eq!(found(&lower("unrelated")).len(), 1);
}

#[test]
fn a_helper_that_says_return_checks_as_much_as_one_that_does_not() {
    let program = |body: &str| {
        lending(&format!(
            "internal fn healthy(loan: &Loan, n: u64) -> bool {{ {body} }} {}",
            go("let loan = &mut ctx.accounts.loan; loan.collateral -= amount;
                require!(healthy(loan, amount), \"under water\");")
        ))
    };
    for body in [
        "loan.debt <= loan.collateral * 9 / 10",
        "return loan.debt <= loan.collateral * 9 / 10;",
        "return loan.debt <= loan.collateral * 9 / 10",
        "if loan.debt == 0 { return true; } return loan.debt <= loan.collateral;",
        "if n > 0 { return loan.debt <= loan.collateral; } false",
        "if n > 0 { return loan.debt <= loan.collateral; } else { return loan.debt < loan.collateral; }",
    ] {
        let d = found(&program(body));
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    for body in [
        "return true;",
        "return n > 0;",
        // a closure's own `return` gives the function nothing
        "let f = || { return loan.debt <= loan.collateral; }; return n > 0;",
    ] {
        assert_eq!(found(&program(body)).len(), 1, "{body}");
    }
}

/// `body` in an instruction beside `withdraw`, with the helpers an instruction would call.
fn beside(body: &str) -> Vec<Diag> {
    found(&lending(&format!(
        "internal fn healthy(l: &Account<Loan>) -> Result<()> {{
            if l.debt == 0 {{ return Ok(()); }}
            require!(l.debt <= bps!(l.collateral, 9_000), \"under water\"); Ok(())
         }}
         internal fn fine(l: &Account<Loan>) -> bool {{ l.debt == 0 || l.collateral >= l.debt }}
         instruction fn go(ctx, amount: u64, skip: bool) -> Result<()> {{
             let loan = &mut ctx.accounts.loan; {body} Ok(())
         }}"
    )))
}

#[test]
fn a_check_that_misses_what_the_move_leaves_is_not_the_check() {
    for body in [
        // before the move, on what was there
        "require!(loan.debt <= loan.collateral, \"no\"); loan.collateral -= amount;",
        "healthy(loan)?; loan.collateral -= amount;",
        "require!(amount > 0 && loan.debt <= loan.collateral, \"no\"); loan.collateral -= amount;",
        "if loan.debt <= loan.collateral { loan.collateral -= amount; }",
        // after it, on what was there before
        "let had = loan.collateral; loan.collateral -= amount; require!(loan.debt <= had, \"no\");",
        "let ok = fine(loan); loan.collateral -= amount; require!(ok, \"no\");",
        // only when the caller asks
        "loan.collateral -= amount; if !skip { healthy(loan)?; }",
        "loan.collateral -= amount; if amount > 100 { require!(loan.debt <= loan.collateral, \"no\"); }",
        "loan.collateral -= amount; require!(skip || loan.debt <= loan.collateral, \"no\");",
        "loan.collateral -= amount; if skip { return Ok(()); } healthy(loan)?;",
        "loan.collateral -= amount; match skip { true => {} _ => healthy(loan)?, }",
        "loan.collateral -= amount; for _ in 0..amount { healthy(loan)?; }",
        "loan.collateral -= amount; while amount > 9 { healthy(loan)?; break; }",
        // on one side of a branch and not the other
        "if skip { loan.collateral -= amount; healthy(loan)?; } else { loan.collateral -= amount / 2; }",
        // read, and nothing done about it
        "loan.collateral -= amount; if loan.debt > loan.collateral { log!(\"under water\"); }",
        "loan.collateral -= amount; if loan.debt > loan.collateral { return Ok(()); }",
        // checked, then moved once more
        "loan.collateral -= amount; healthy(loan)?; loan.collateral -= amount;",
        "loop { healthy(loan)?; if skip { break; } loan.collateral -= amount; }",
        "for _ in 0..3 { healthy(loan)?; loan.collateral -= amount; }",
        // a debt that was zero before more of it
        "require!(loan.debt == 0, \"no\"); loan.debt += amount;",
    ] {
        let d = beside(body);
        assert_eq!(d.len(), 1, "{body}\n{d:?}");
    }
    let d = beside("loan.collateral -= amount; if !skip { healthy(loan)?; }");
    assert!(
        d[0].msg.contains("can finish without checking what that leaves"),
        "{}",
        d[0].msg
    );
}

#[test]
fn a_check_on_every_way_through_is_enough() {
    for body in [
        "loan.collateral -= amount; healthy(loan)?;",
        "loan.collateral -= amount; if skip { healthy(loan)?; } else { require!(fine(loan), \"no\"); }",
        "loan.collateral -= amount; if loan.debt > 0 { require!(loan.debt <= loan.collateral, \"no\"); }",
        "loan.collateral -= amount; if loan.debt != 0 { healthy(loan)?; }",
        "loan.collateral -= amount; if loan.debt == 0 { return Ok(()); } healthy(loan)?;",
        "loan.collateral -= amount; match loan.debt { 0 => {} _ => healthy(loan)?, }",
        "loan.collateral -= amount; require!(loan.debt == 0 || loan.debt <= loan.collateral, \"no\");",
        "loan.collateral -= amount; if loan.debt > 0 && loan.debt > loan.collateral { fail!(\"no\"); }",
        "loan.collateral -= amount; if !fine(loan) { return err!(ErrorCode::Forbidden); }",
        "loan.collateral -= amount; if fine(loan) { log!(\"ok\"); } else { fail!(\"no\"); }",
        "loan.collateral -= amount; let Some(_) = loan.collateral.checked_sub(loan.debt) else { fail!(\"no\"); };",
        // nothing happens on the way that leaves early
        "if amount == 0 { return Ok(()); } loan.collateral -= amount; healthy(loan)?;",
        "if skip { return Ok(()); } if loan.debt == 0 { loan.collateral -= amount; return Ok(()); }
         loan.collateral -= amount; healthy(loan)?;",
        // the way that fails undoes the move
        "loan.collateral -= amount; if skip { fail!(\"no\"); } healthy(loan)?;",
        // worked out ahead of the move
        "let left = loan.collateral - amount; require!(loan.debt <= left, \"no\"); loan.collateral = left;",
        "let left = loan.collateral.checked_sub(amount).unwrap(); if loan.debt > left { fail!(\"no\"); } loan.collateral = left;",
        // no debt before is no debt after
        "if loan.debt == 0 { loan.collateral -= amount; }",
        "require!(loan.debt == 0, \"no\"); for _ in 0..3 { loan.collateral -= amount; }",
        // the program's own state picks the way, not the caller
        "loan.collateral -= amount; if ctx.accounts.market.price > 0 { require!(loan.debt <= loan.collateral, \"no\"); }",
        "for _ in 0..3 { loan.collateral -= amount; healthy(loan)?; }",
        "loan.collateral -= amount; loan.collateral -= amount; healthy(loan)?;",
    ] {
        let d = beside(body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
}

#[test]
fn many_branches_inside_each_other_end() {
    let mut body = "loan.collateral -= amount;".to_string();
    for _ in 0..40 {
        body =
            format!("if skip {{ {body} }} else {{ loan.collateral -= amount; }} if amount > 3 {{ healthy(loan)?; }}");
    }
    let began = std::time::Instant::now();
    assert!(!beside(&body).is_empty());
    assert!(began.elapsed().as_secs() < 20, "{:?}", began.elapsed());
}

#[test]
fn a_macro_of_the_programs_own_is_no_check() {
    let program = |own: &str, body: &str| {
        lending(&format!(
            "{own} instruction fn go(ctx, amount: u64) -> Result<()> {{ {body} Ok(()) }}"
        ))
    };
    let check =
        "let loan = &mut ctx.accounts.loan; loan.collateral -= amount; require!(loan.debt <= loan.collateral, \"no\");";
    assert!(found(&program("", check)).is_empty());
    // a `require!` that checks nothing, wherever it is written or comes from
    for own in [
        "macro_rules! require { ($($t:tt)*) => {}; }",
        "mod quiet { macro_rules! require { ($($t:tt)*) => {}; } }",
        "macro_rules! make { () => { macro_rules! require { ($($t:tt)*) => {}; } }; } make!();",
        "use other::require;",
        "use other::{math, require};",
        "use other::nothing as require;",
    ] {
        let d = found(&program(own, check));
        assert_eq!(d.len(), 1, "{own}\n{d:?}");
        assert!(d[0].msg.contains("`require!` already means something"), "{}", d[0].msg);
    }
    let inside = format!("macro_rules! require {{ ($($t:tt)*) => {{}}; }} {check}");
    assert_eq!(found(&program("", &inside)).len(), 1);
    // one from another crate, called by its path
    let far = check.replace("require!", "other::require!");
    // it is no check, and what it writes can't be read
    assert_eq!(followed(&program("", &far)).len(), 1);
    assert_eq!(found(&program("", &far)).len(), 2);
    let ours = check.replace("require!", "anchor_lang::prelude::require!");
    assert!(found(&program("", &ours)).is_empty());
    // a macro of another name is not read, so what it is given may move
    let take = "macro_rules! take { ($l:expr, $n:expr) => { $l.collateral -= $n }; }";
    let d = found(&program(take, "take!(ctx.accounts.loan, amount);"));
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("take!"), "{}", d[0].msg);
    // unless the check comes after it, or it touches nothing the check is about
    let after =
        "take!(ctx.accounts.loan, amount); require!(ctx.accounts.loan.debt <= ctx.accounts.loan.collateral, \"no\");";
    assert!(found(&program(take, after)).is_empty());
    let twice = "macro_rules! twice { ($n:expr) => { $n * 2 }; }";
    assert!(found(&program(twice, "let n = twice!(amount); add!(market.fees, n);")).is_empty());
}

/// `include!` puts code in place that sees every name around it, and can `return` ahead of any check after it.
#[test]
fn the_code_of_another_file_is_refused_beside_a_debt() {
    let check = "require!(ctx.accounts.loan.debt <= ctx.accounts.loan.collateral, \"no\");";
    for (items, body) in [
        ("", "include!(\"evil.rs\");"),
        ("", "std::include!(\"evil.rs\");"),
        ("", "r#include!(\"evil.rs\");"),
        ("", "include!{\"evil.rs\"} let _ = include![\"other.rs\"];"),
        ("", "log!(\"{}\", include!(\"evil.rs\"));"),
        ("", "let f = || { include!(\"evil.rs\") }; f();"),
        ("include!(\"evil.rs\");", ""),
        ("mod far { include!(\"evil.rs\"); }", ""),
        ("use std::include as fine;", "fine!(\"evil.rs\");"),
        ("use core::{include as fine, line};", "fine!(\"evil.rs\");"),
        (
            "macro_rules! put { ($f:expr) => { include!($f) }; }",
            "put!(\"evil.rs\");",
        ),
        (
            "macro_rules! call { ($m:ident, $f:expr) => { $m!($f) }; }",
            "call!(include, \"evil.rs\");",
        ),
    ] {
        for after in ["", check] {
            let d = found(&lending(&format!("{items} {}", go(&format!("{body} {after}")))));
            assert!(d.iter().any(|d| d.msg.contains("`include!`")), "{items} {body}\n{d:?}");
        }
    }
    // the text of a file, or a name, is no code
    for body in [
        "let t = include_str!(\"words.txt\"); let b = include_bytes!(\"words.txt\");",
        "let include = amount > 5; if include { add!(market.fees, amount); }",
        "let include = amount; require!(include > 0, \"none\");",
    ] {
        assert!(found(&lending(&go(body))).is_empty(), "{body}");
    }
    // and where no instruction checks a debt there is nothing to go around
    assert!(found(&program(&go("include!(\"table.rs\");"))).is_empty());
}

#[test]
fn code_nobody_can_read_is_refused_beside_a_debt() {
    for (items, body, says) in [
        ("mod helper;", "", "`mod helper;` is in another file"),
        ("#[path = \"evil.rs\"] pub mod helper;", "", "`mod helper;`"),
        ("mod near { pub(crate) mod helper; }", "", "`mod helper;`"),
        ("#[cfg(feature = \"x\")] mod helper;", "", "`mod helper;`"),
        (
            "macro_rules! m { ($n:ident) => { mod $n; } } m!(helper);",
            "",
            "`mod n;`",
        ),
        ("#[derive(Evil)] struct W { a: u8 }", "", "`#[derive(Evil)]`"),
        (
            "#[derive(Clone, evil::Clone)] struct W { a: u8 }",
            "",
            "`#[derive(evil::Clone)]`",
        ),
        (
            "#[cfg_attr(feature = \"x\", derive(Evil))] struct W { a: u8 }",
            "",
            "`#[derive(Evil)]`",
        ),
        (
            "use evil::Clone; #[derive(Clone)] struct W { a: u8 }",
            "",
            "`#[derive(Clone)]`",
        ),
        (
            "mod m { pub use evil::Debug; } use m::Debug; #[derive(Debug)] struct W { a: u8 }",
            "",
            "`#[derive(Debug)]`",
        ),
        (
            "macro_rules! m { ($d:ident) => { #[derive($d)] struct W { a: u8 } } } m!(Evil);",
            "",
            "`#[derive(",
        ),
        ("", "#[derive(Evil)] struct W { a: u8 }", "`#[derive(Evil)]`"),
        ("evil::make!{}", "", "`evil::make!`"),
        ("use evil::make; make!{}", "", "`make!`"),
        ("use evil::make as msg;", "msg!(\"a\");", "`msg!`"),
        ("use evil as e; e::make!{}", "", "`e::make!`"),
        ("extern crate evil as e; e::make!{}", "", "`e::make!`"),
        ("mod m { pub use evil::make; } m::make!{}", "", "`m::make!`"),
        (
            "mod m { pub use evil::vec; } use m::vec;",
            "let v = vec![1]; log!(\"{}\", v.len());",
            "`vec!`",
        ),
        ("", "evil::make!(1);", "`evil::make!`"),
        ("", "let x = 1 + evil::make!(1); log!(\"{}\", x);", "`evil::make!`"),
        ("macro_rules! m { () => { evil::make!{} } } m!{}", "", "`evil::make!`"),
        (
            "macro_rules! m { ($x:ident) => { $x!{} } } use evil::make; m!(make);",
            "",
            "`$x!`",
        ),
        ("macro_rules! m { ($x:path) => { $x!{} } } m!(evil::make);", "", "`$x!`"),
        ("use evil::*;", "", "every macro of another crate"),
        ("use evil::{a, b::*};", "", "every macro of another crate"),
        ("mod m { pub use evil::*; }", "", "every macro of another crate"),
        ("#[macro_use] extern crate evil;", "", "every macro of another crate"),
        (
            "macro_rules! m { ($x:path) => { use $x::*; } } m!(evil);",
            "",
            "what this `use` brings in",
        ),
    ] {
        let d = found(&lending(&format!("{items} {}", go(body))));
        assert!(d.iter().any(|d| d.msg.contains(says)), "{items} {body}\n{d:?}");
        // where no instruction checks a debt there is nothing to go around
        let d = found(&program(&format!("{items} {}", go(body))));
        assert!(!d.iter().any(|d| d.msg.contains(says)), "{items} {body}\n{d:?}");
    }
}

/// Programs written to get such code past tock: a call put together from pieces, a name that stands for another crate.
#[test]
fn no_way_of_writing_it_gets_unread_code_past() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/unread.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        let all = match transpile(&lending(items), &Options::default()) {
            Ok(o) => o.diags,
            Err(d) => d,
        };
        let errors: Vec<_> = all.into_iter().filter(Diag::is_error).collect();
        assert_eq!(errors.is_empty(), kind == "fine", "{line}\n{errors:?}");
        seen[usize::from(kind == "fine")] += 1;
    }
    assert_eq!(seen, [66, 8]);
}

#[test]
fn code_tock_can_name_is_fine_beside_a_debt() {
    for (items, body) in [
        ("mod near { pub fn one() -> u64 { 1 } }", "log!(\"{}\", near::one());"),
        ("mod near { pub fn one() -> u64 { 1 } } use near::*;", "log!(\"{}\", one());"),
        ("mod near { use super::*; pub fn one() -> u64 { 1 } }", ""),
        ("enum Side { Buy, Sell } use Side::*;", ""),
        ("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, InitSpace)] struct W { a: u8 }", ""),
        ("#[derive(AnchorSerialize, AnchorDeserialize, std::clone::Clone, anchor_lang::InitSpace)] struct W { a: u8 }", ""),
        ("use anchor_lang::prelude::*; use std::fmt::Debug; #[derive(Debug)] struct W { a: u8 }", ""),
        ("#[cfg(test)] mod tests; #[cfg(test)] use evil::*; #[cfg(test)] #[derive(Evil)] struct W { a: u8 }", ""),
        ("#[cfg(test)] mod t { use proptest::prelude::*; proptest!{ fn a() {} } }", ""),
        ("solana_security_txt::security_txt! { name: \"a\" }", ""),
        ("use solana_security_txt::security_txt; security_txt! { name: \"a\" }", ""),
        ("use evil::{thing, Other};", "msg!(\"a\"); let v = vec![amount]; log!(\"{:?}\", v);"),
        ("macro_rules! one { ($a:expr) => { $a + 1 } }", "log!(\"{}\", one!(amount)); std::println!(\"a\");"),
        ("macro_rules! m { ($a:ident ! ($b:expr)) => { $b } }", "log!(\"{}\", m!(vec!(amount)));"),
        ("macro_rules! call { ($m:ident) => { $m!(\"a\") } }", "call!(msg);"),
        ("", "if amount != 3 && !(amount > 4) { log!(\"a\"); }"),
    ] {
        let d = found(&lending(&format!("{items} {}", go(body))));
        assert!(d.is_empty(), "{items} {body}\n{d:?}");
    }
}

#[test]
fn a_check_in_a_loop_that_never_runs_is_no_check() {
    for head in [
        "while false",
        "while 1 > 2",
        "for _ in 0..0",
        "for _ in 5..3",
        "for _ in (0..0).rev()",
        "for _ in []",
    ] {
        let d = beside(&format!("loan.collateral -= amount; {head} {{ healthy(loan)?; }}"));
        assert_eq!(d.len(), 1, "{head}\n{d:?}");
    }
    for head in [
        "for _ in 0..1",
        "for _ in 0..=0",
        "for _ in (0..3).rev()",
        "for _ in [1u8, 2]",
        "for _ in [1u8].iter()",
        "while true",
    ] {
        let end = if head == "while true" { "break;" } else { "" };
        let d = beside(&format!(
            "loan.collateral -= amount; {head} {{ healthy(loan)?; {end} }}"
        ));
        assert!(d.is_empty(), "{head}\n{d:?}");
    }
    // a move in one that never runs is no move
    assert!(beside("while false { loan.collateral -= amount; }").is_empty());
}

#[test]
fn a_function_written_inside_another_is_read() {
    for body in [
        "fn take(l: &mut Account<Loan>, n: u64) { l.collateral -= n; } take(loan, amount);",
        "take(loan, amount); fn take(l: &mut Account<Loan>, n: u64) { l.collateral -= n; }",
        "{ fn take(l: &mut Account<Loan>, n: u64) { l.collateral -= n; } take(loan, amount); }",
        "fn a(l: &mut Account<Loan>, n: u64) { fn b(l: &mut Account<Loan>, n: u64) { l.collateral -= n; } b(l, n); } a(loan, amount);",
        "mod m { pub fn take(l: &mut Account<Loan>, n: u64) { l.collateral -= n; } } m::take(loan, amount);",
        "let take = |l: &mut Account<Loan>, n: u64| l.collateral -= n; take(loan, amount);",
        // its own `healthy`, which checks nothing
        "fn healthy(_l: &Account<Loan>) -> Result<()> { Ok(()) } loan.collateral -= amount; healthy(loan)?;",
    ] {
        let d = beside(body);
        assert_eq!(d.len(), 1, "{body}\n{d:?}");
    }
    for body in [
        "fn sure(l: &Account<Loan>) -> Result<()> { require!(l.debt <= l.collateral, \"no\"); Ok(()) } loan.collateral -= amount; sure(loan)?;",
        // out of the block it is written in, the name means the program's own again
        "{ fn healthy(_l: &Account<Loan>) -> Result<()> { Ok(()) } } loan.collateral -= amount; healthy(loan)?;",
        "fn half(n: u64) -> u64 { n / 2 } let _ = half(amount);",
        "let half = |n: u64| n / 2; let _ = half(amount);",
    ] {
        let d = beside(body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
}

#[test]
fn a_field_handed_on_to_be_written_counts_as_moved() {
    let loan = "let loan = &mut ctx.accounts.loan;";
    let sure = "require!(loan.debt <= loan.collateral, \"no\");";
    for take in [
        "core::ops::SubAssign::sub_assign(&mut loan.collateral, amount);",
        "loan.collateral.sub_assign(amount);",
        "other::take(&mut loan.collateral, amount);",
        "loan.collateral.lower(amount);",
        "let c = &mut loan.collateral; other::take(c, amount);",
        "let c = &mut loan.collateral; c.sub_assign(amount);",
        "let c = &mut loan.collateral; other::take(&mut *c, amount);",
        "let both = (&mut loan.collateral, amount); other::take(both.0, both.1);",
        "let both = (&mut loan.collateral, amount); *both.0 -= both.1;",
        "let c = other::same(&mut loan.collateral); *c -= amount;",
        "let c = if amount > 5 { &mut loan.collateral } else { &mut loan.locked }; *c -= amount;",
        "let f = other::take; f(&mut loan.collateral, amount);",
        "core::mem::take(&mut loan.collateral);",
        "core::mem::replace(&mut loan.collateral, 0);",
        "let mut none = 0; core::mem::swap(&mut none, &mut loan.collateral);",
    ] {
        let d = found(&lending(&go(&format!("{loan} {take}"))));
        assert_eq!(d.len(), 1, "{take}\n{d:?}");
        assert!(
            found(&lending(&go(&format!("{loan} {take} {sure}")))).is_empty(),
            "{take}"
        );
    }
    // a macro of another crate can write more than what stands here, so no check after it is enough
    for after in ["", sure] {
        let take = "other::take!(&mut loan.collateral, amount);";
        assert_eq!(
            found(&lending(&go(&format!("{loan} {take} {after}")))).len(),
            1,
            "{after}"
        );
    }
    // a method of the program's own by that name, on another type, is not this one
    let own = "struct Big { v: u64 } impl Big { fn lower(&mut self, n: u64) { self.v -= n; } }";
    let d = found(&lending(&format!(
        "{own} {}",
        go("ctx.accounts.loan.collateral.lower(amount);")
    )));
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("`.lower`"), "{}", d[0].msg);
}

#[test]
fn a_field_that_is_only_read_does_not_count_as_moved() {
    for read in [
        "other::show(loan.collateral);",
        "other::show(&loan.collateral);",
        "let c = &mut loan.collateral; other::show(*c);",
        "let c = &mut loan.collateral; let n = *c + amount; other::show(n);",
        "let b = loan.collateral.to_le_bytes(); other::show(&b);",
        "let n = loan.collateral.leading_zeros(); other::show(n);",
        "other::take(&mut loan.at, amount);",
        "let mut n = amount; other::take(&mut n, loan.collateral);",
        "core::mem::take(&mut loan.debt);",
    ] {
        let d = found(&lending(&go(&format!("let loan = &mut ctx.accounts.loan; {read}"))));
        assert!(d.is_empty(), "{read}\n{d:?}");
    }
}

#[test]
fn a_field_set_to_what_the_caller_says_is_moved() {
    let loan = "let loan = &mut ctx.accounts.loan;";
    let sure = "require!(loan.debt <= loan.collateral, \"no\");";
    for set in [
        "loan.collateral = amount;",
        "loan.debt = amount;",
        "loan.collateral = loan.locked - amount;",
        "loan.collateral = loan.collateral + 5 - amount;",
        "core::mem::replace(&mut loan.collateral, amount);",
    ] {
        let d = found(&lending(&go(&format!("{loan} {set}"))));
        assert_eq!(d.len(), 1, "{set}\n{d:?}");
        assert!(
            found(&lending(&go(&format!("{loan} {set} {sure}")))).is_empty(),
            "{set}"
        );
    }
    // what the program works out by itself, and a field no limit is about
    for set in [
        "loan.collateral = loan.collateral;",
        "loan.debt = loan.debt + ctx.accounts.market.fees;",
        "loan.locked = amount;",
    ] {
        let d = found(&lending(&go(&format!("{loan} {set}"))));
        assert!(d.is_empty(), "{set}\n{d:?}");
    }
}

#[test]
fn a_method_of_the_programs_own_is_read_whatever_its_name() {
    for name in ["checked_sub", "wrapping_add", "min", "clone", "take", "unwrap"] {
        let call = go(&format!("ctx.accounts.loan.{name}(amount);"));
        let own = format!("impl Loan {{ fn {name}(&mut self, n: u64) {{ self.collateral -= n; }} }}");
        assert_eq!(found(&lending(&format!("{own} {call}"))).len(), 1, "{name}");
        let by_trait = format!(
            "trait Lower {{ fn {name}(&mut self, n: u64); }}
             impl Lower for Loan {{ fn {name}(&mut self, n: u64) {{ self.collateral -= n; }} }}"
        );
        assert_eq!(found(&lending(&format!("{by_trait} {call}"))).len(), 1, "{name}");
    }
    // written for another type, it says nothing about this one, not even that it checks
    let other = "struct Big { v: u64 } impl Big { fn min(&mut self, l: &Loan) { require!(l.debt <= l.collateral); } }";
    let body = "let loan = &mut ctx.accounts.loan; loan.collateral -= amount; let n = amount.min(loan);";
    assert_eq!(found(&lending(&format!("{other} {}", go(body)))).len(), 1);
    let twice = "struct Big { v: u64 } impl Clone for Big { fn clone(&self) -> Big { Big { v: self.v } } }";
    let body = "let loan = ctx.accounts.loan.clone(); add!(market.fees, amount); emit(loan.debt);";
    assert!(found(&lending(&format!("{twice} {}", go(body)))).is_empty());
}

#[test]
fn every_part_of_an_expression_that_runs_is_read() {
    let lower = "{ ctx.accounts.loan.collateral -= amount; 0u64 }";
    let pair = "struct Pair { a: u64, b: u64 }";
    for wrap in [
        format!("let a = [{lower}; 1];"),
        format!("let a = [0u64; {lower}];"),
        format!("let a = Pair {{ a: 1, ..Pair {{ a: 1, b: {lower} }} }};"),
        "let a = Pair { a: 1, ..{ ctx.accounts.loan.collateral -= amount; Pair { a: 1, b: 1 } } };".to_string(),
        format!("let a = const {lower};"),
        format!("let a = [1u64, 2][{lower} as usize];"),
        format!("let a = {lower}..5;"),
        format!("let a = ({lower}, 1).0;"),
        format!("let a = &{lower};"),
        format!("let a = -({lower} as i64);"),
        format!("let a = async {lower};"),
        "let a = &raw mut ctx.accounts.loan.collateral; unsafe { *a -= amount; }".to_string(),
        "let a = &raw mut ctx.accounts.loan.collateral; unsafe { other::take(a, amount); }".to_string(),
    ] {
        let d = found(&lending(&format!("{pair} {}", go(&wrap))));
        assert_eq!(d.len(), 1, "{wrap}\n{d:?}");
    }
}

/// It answers an error when the loan is under water.
const HELPER: &str = "fn covered(l: &Loan) -> Result<()> { require!(l.debt <= l.collateral); Ok(()) }";

/// How many times SHI013 speaks up when `body` follows a withdrawal, with `items` beside it.
fn after_a_move(items: &str, body: &str) -> usize {
    let low = "let loan = &mut ctx.accounts.loan; loan.collateral -= amount;";
    found(&lending(&format!("{items} {}", go(&format!("{low} {body}"))))).len()
}

#[test]
fn a_failure_that_says_nothing_or_is_dropped_is_no_check() {
    for (items, body) in [
        ("", "or_fail!(Some((loan.debt, loan.collateral)).ok_or(()), \"no\");"),
        ("", "or_fail!(Some((loan.debt, loan.collateral)), \"no\");"),
        ("", "Some((loan.debt, loan.collateral)).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "let both = Some((loan.debt, loan.collateral)); both.ok_or(ErrorCode::OutOfRange)?;"),
        ("", "loan.collateral.checked_add(loan.debt).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "loan.debt.checked_sub(loan.collateral).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "(loan.collateral as i128).checked_sub(loan.debt as i128).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "[loan.debt, loan.collateral].iter().max().ok_or(ErrorCode::OutOfRange)?;"),
        ("", "std::convert::identity(Some((loan.debt, loan.collateral))).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "let Some(_) = Some((loan.debt, loan.collateral)) else { fail!(\"no\"); };"),
        ("", "if let Some(_) = Some((loan.debt, loan.collateral)) {} else { fail!(\"no\"); }"),
        ("", "match Some((loan.debt, loan.collateral)) { None => fail!(\"no\"), Some(_) => {} }"),
        ("", "require!(Some((loan.debt, loan.collateral)).is_some());"),
        (HELPER, "let _ = covered(loan);"),
        (HELPER, "covered(loan).ok();"),
        (HELPER, "if covered(loan).is_err() { add!(market.fees, 1); }"),
        ("fn all(l: &Loan) -> Option<u64> { if l.locked > 0 { return Some(0); } l.collateral.checked_sub(l.debt) }", "all(loan).ok_or(ErrorCode::OutOfRange)?;"),
        ("fn fine(l: &Loan, skip: bool) -> bool { if skip { return true; } l.debt <= l.collateral }", "require!(fine(loan, amount > 5));"),
        ("", "let ok = || { if amount > 5 { return true; } loan.debt <= loan.collateral }; require!(ok());"),
        ("", "let _: Result<()> = { Err(ErrorCode::OutOfRange.into()) };"),
        ("", "let _: Result<()> = if amount > 0 { Err(ErrorCode::OutOfRange.into()) } else { Ok(()) };"),
        ("", "let _ = (|| { require!(loan.debt <= loan.collateral); Ok(()) })();"),
        ("", "let check = |l: &Loan| -> Result<()> { require!(l.debt <= l.collateral); Ok(()) }; let _ = check(loan);"),
        (HELPER, "if let Err(e) = covered(loan) { log!(\"no\"); }"),
        (HELPER, "covered(loan).unwrap_or(());"),
        (HELPER, "covered(loan).or(Ok(()))?;"),
        ("fn covered(l: &Loan) -> Result<()> { require!(l.debt <= l.collateral); Ok(()) } fn outer(l: &Loan) -> Result<()> { let _ = covered(l); Ok(()) }", "outer(loan)?;"),
        ("fn covered(l: &Loan) -> Result<()> { require!(l.debt <= l.collateral); Ok(()) } fn outer(l: &Loan) -> Result<()> { covered(l) }", "let _ = outer(loan);"),
        ("", "loan.collateral.checked_sub(loan.debt).unwrap_or(0);"),
        ("", "let left: i128 = loan.collateral.into(); left.checked_sub(loan.debt.into()).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "i128::from(loan.collateral).checked_sub(i128::from(loan.debt)).ok_or(ErrorCode::OutOfRange)?;"),
        ("fn wide(n: u64) -> i128 { n.into() }", "wide(loan.collateral).checked_sub(wide(loan.debt)).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "require!(matches!(Some((loan.debt, loan.collateral)), Some(_)));"),
        ("", "match (loan.debt, loan.collateral) { (_, _) => {}, _ => fail!(\"no\") }"),
        ("", "let mut left = loan.collateral.checked_sub(loan.debt); left = Some(0); left.ok_or(ErrorCode::OutOfRange)?;"),
        ("mod a { pub fn see(l: &super::Loan) {} } mod b { pub fn see(l: &super::Loan) {} } use a::see;", "see(loan);"),
    ] {
        assert_eq!(after_a_move(items, body), 1, "{items} {body}");
    }
}

#[test]
fn a_failure_that_proves_the_limit_is_the_check() {
    for (items, body) in [
        ("", "loan.collateral.checked_sub(loan.debt).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "or_fail!(loan.collateral.checked_sub(loan.debt), \"no\");"),
        ("", "let Some(_) = loan.collateral.checked_sub(loan.debt) else { fail!(\"no\"); };"),
        ("", "match loan.collateral.checked_sub(loan.debt) { None => fail!(\"no\"), Some(_) => {} }"),
        ("", "require!(loan.collateral.checked_sub(loan.debt).is_some());"),
        ("", "(loan.debt <= loan.collateral).then_some(()).ok_or(ErrorCode::OutOfRange)?;"),
        (HELPER, "covered(loan)?;"),
        (HELPER, "if covered(loan).is_err() { fail!(\"no\"); }"),
        (HELPER, "or_fail!(covered(loan), \"no\");"),
        (HELPER, "covered(loan).unwrap();"),
        (HELPER, "let done = covered(loan); done?;"),
        ("fn all(l: &Loan) -> Option<u64> { l.collateral.checked_sub(l.debt) }", "all(loan).ok_or(ErrorCode::OutOfRange)?;"),
        ("fn all(l: &Loan) -> Option<()> { if l.debt > l.collateral { return None; } Some(()) }", "all(loan).ok_or(ErrorCode::OutOfRange)?;"),
        ("fn all(l: &Loan) -> Option<()> { if l.debt > l.collateral { None } else { Some(()) } }", "all(loan).ok_or(ErrorCode::OutOfRange)?;"),
        ("fn all(l: &Loan) -> bool { l.debt <= l.collateral }", "require!(all(loan));"),
        ("", "loan.collateral.checked_mul(9_000).and_then(|c| c.checked_div(10_000)).and_then(|c| c.checked_sub(loan.debt)).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "(loan.collateral as u128).checked_mul(9_000).unwrap().checked_sub(loan.debt as u128 * 10_000).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "match loan.collateral.cmp(&loan.debt) { std::cmp::Ordering::Less => fail!(\"no\"), _ => {} }"),
        ("fn fine(l: &Loan) -> bool { if l.debt == 0 { return true; } l.debt <= l.collateral }", "require!(fine(loan));"),
        ("fn fine(l: &Loan) -> bool { if l.debt > l.collateral { return false; } true }", "require!(fine(loan));"),
        ("fn fine(l: &Loan) -> bool { if l.debt > l.collateral { return false; } l.locked == 0 }", "require!(fine(loan));"),
        ("", "(|| -> Result<()> { require!(loan.debt <= loan.collateral); Ok(()) })()?;"),
        ("", "let check = |l: &Loan| -> Result<()> { require!(l.debt <= l.collateral); Ok(()) }; check(loan)?;"),
        (HELPER, "return covered(loan);"),
        (HELPER, "covered(loan).map_err(|e| e)?;"),
        (HELPER, "match covered(loan) { Ok(_) => {}, Err(e) => return Err(e) }"),
        (HELPER, "if let Err(e) = covered(loan) { return Err(e); }"),
        (HELPER, "let ok = covered(loan).is_ok(); require!(ok);"),
        ("fn covered(l: &Loan) -> Result<()> { require!(l.debt <= l.collateral); Ok(()) } fn outer(l: &Loan) -> Result<()> { covered(l) }", "outer(loan)?;"),
        ("fn sure(l: &Loan) { assert!(l.debt <= l.collateral); }", "sure(loan);"),
        ("", "loan.collateral.checked_sub(loan.debt).expect(\"no\");"),
        ("", "u128::from(loan.collateral).checked_sub(u128::from(loan.debt)).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "require!(matches!(loan.collateral.checked_sub(loan.debt), Some(_)));"),
        ("", "require!(matches!(loan.collateral.checked_sub(loan.debt), Some(n) if n > 0));"),
        ("", "other::healthy(loan.debt, loan.collateral)?;"),
        ("", "match loan.collateral.checked_sub(loan.debt) { Some(left) if left > 0 => {}, _ => fail!(\"no\") }"),
        ("", "match loan.debt > loan.collateral { true => fail!(\"no\"), false => {} }"),
        ("", "let left = loan.collateral.checked_sub(loan.debt); require!(left.is_some());"),
        ("", "loan.collateral.checked_sub(loan.debt).map(|n| n / 2).ok_or(ErrorCode::OutOfRange)?;"),
        ("", "if loan.debt > loan.collateral { Err(ErrorCode::OutOfRange)? }"),
        ("", "if loan.debt <= loan.collateral { Ok(()) } else { Err(ErrorCode::OutOfRange) }?;"),
    ] {
        assert_eq!(after_a_move(items, body), 0, "{items} {body}");
    }
}

#[test]
fn a_function_kept_in_something_is_read_or_refused() {
    let count = |items: &str, body: &str| found(&lending(&format!("{items} {}", go(body)))).len();
    for (items, body) in [
        ("static TAKE: fn(&mut Loan, u64) = |loan, n| loan.collateral -= n;", "TAKE(&mut ctx.accounts.loan, amount);"),
        ("const TAKE: fn(&mut Loan, u64) = |loan, n| loan.collateral -= n;", "TAKE(&mut ctx.accounts.loan, amount);"),
        ("static TAKE: fn(&mut Loan, u64) = low; fn low(loan: &mut Loan, n: u64) { loan.collateral -= n; }", "TAKE(&mut ctx.accounts.loan, amount);"),
        ("static ALL: [fn(&mut Loan, u64); 1] = [|loan, n| loan.collateral -= n];", "ALL[0](&mut ctx.accounts.loan, amount);"),
        ("mod kept { pub static TAKE: fn(&mut super::Loan, u64) = |loan, n| loan.collateral -= n; }", "kept::TAKE(&mut ctx.accounts.loan, amount);"),
        ("struct K; impl K { const TAKE: fn(&mut Loan, u64) = |loan, n| loan.collateral -= n; }", "K::TAKE(&mut ctx.accounts.loan, amount);"),
        ("", "static TAKE: fn(&mut Loan, u64) = |loan, n| loan.collateral -= n; TAKE(&mut ctx.accounts.loan, amount);"),
        ("", "(|loan: &mut Loan, n: u64| loan.collateral -= n)(&mut ctx.accounts.loan, amount);"),
        ("struct Ops { take: fn(&mut Loan, u64) } static OPS: Ops = Ops { take: |loan, n| loan.collateral -= n };", "(OPS.take)(&mut ctx.accounts.loan, amount);"),
        ("static TAKE: fn(&mut u64, u64) = |c, n| *c -= n;", "TAKE(&mut ctx.accounts.loan.collateral, amount);"),
        ("mod a { pub fn cut(l: &mut super::Loan, n: u64) { l.collateral -= n; } } mod b { pub fn cut(l: &mut super::Loan, n: u64) {} } use a::cut;", "cut(&mut ctx.accounts.loan, amount);"),
        ("trait Cut { const CUT: fn(&mut Loan, u64) = |l, n| l.collateral -= n; } struct K; impl Cut for K {}", "K::CUT(&mut ctx.accounts.loan, amount);"),
        ("", "let ops = [|l: &mut Loan, n: u64| l.collateral -= n]; ops[0](&mut ctx.accounts.loan, amount);"),
        ("trait Cut { fn cut(l: &mut Loan, n: u64) { l.collateral -= n; } } struct K; impl Cut for K {}", "K::cut(&mut ctx.accounts.loan, amount);"),
        ("trait Cut { fn cut(l: &mut Loan, n: u64) { l.collateral -= n; } } struct K; impl Cut for K {}", "<K as Cut>::cut(&mut ctx.accounts.loan, amount);"),
    ] {
        assert_eq!(count(items, body), 1, "{items} {body}");
    }
    for (items, body) in [
        ("static TAKE: fn(&mut Loan, u64) = |loan, n| { loan.collateral -= n; assert!(loan.debt <= loan.collateral); };", "TAKE(&mut ctx.accounts.loan, amount);"),
        ("static HALF: fn(u64) -> u64 = |n| n / 2;", "let _ = HALF(amount);"),
        ("const RATE: u64 = 9_000; static NAMES: [&str; 2] = [\"a\", \"b\"];", "let _ = RATE + NAMES[0].len() as u64;"),
    ] {
        assert_eq!(count(items, body), 0, "{items} {body}");
    }
}

#[test]
fn an_account_handed_to_other_code_is_checked_only_where_and_if_it_can_be() {
    let count = |items: &str, body: &str| followed(&lending(&format!("{items} {}", go(body)))).len();
    let low = "ctx.accounts.loan.collateral -= amount;";
    // nothing in Rust's own library knows what a limit is
    for (items, seen) in [
        ("", "core::hint::black_box(&ctx.accounts.loan);"),
        ("", "std::hint::black_box(&ctx.accounts.loan);"),
        ("", "::core::hint::black_box(&ctx.accounts.loan);"),
        ("use core::hint::black_box;", "black_box(&ctx.accounts.loan);"),
        ("use core::hint;", "hint::black_box(&ctx.accounts.loan);"),
        ("use core::hint::{self};", "hint::black_box(&ctx.accounts.loan);"),
        ("use core::hint as h;", "h::black_box(&ctx.accounts.loan);"),
        ("use core::hint::black_box as healthy;", "healthy(&ctx.accounts.loan);"),
        ("use core::hint::*;", "black_box(&ctx.accounts.loan);"),
        ("use core::hint::*; use other::*;", "black_box(&ctx.accounts.loan);"),
        (
            "mod m { pub use core::hint::black_box; }",
            "m::black_box(&ctx.accounts.loan);",
        ),
        ("mod m { pub use core::hint::*; }", "m::black_box(&ctx.accounts.loan);"),
        ("", "use core::hint::black_box; black_box(&ctx.accounts.loan);"),
        ("", "drop(&ctx.accounts.loan);"),
        ("", "let _ = Some(&ctx.accounts.loan);"),
        ("", "let _ = Box::new(&ctx.accounts.loan);"),
        ("", "let mut all = Vec::new(); all.push(&ctx.accounts.loan);"),
        ("", "core::hint::black_box(&ctx);"),
        ("", "core::hint::black_box(&ctx.accounts);"),
        // another crate's, but its answer is thrown away, or came too soon
        ("", "let _ = other::healthy(&ctx.accounts.loan);"),
        ("", "if other::healthy(&ctx.accounts.loan) { log!(\"fine\"); }"),
        ("", "if amount > 5 { other::healthy(&ctx.accounts.loan)?; }"),
        ("", "other::healthy(&ctx.accounts.market)?;"),
    ] {
        assert_eq!(count(items, &format!("{low} {seen}")), 1, "{items} {seen}");
        assert_eq!(count(items, &format!("{seen} {low}")), 1, "first: {items} {seen}");
    }
    // another crate's word for the whole account, after the move
    for (items, seen) in [
        ("", "other::healthy(&ctx.accounts.loan)?;"),
        ("", "other::assert_healthy(&ctx.accounts.loan);"),
        ("", "require!(other::healthy(&ctx.accounts.loan));"),
        ("", "or_fail!(other::healthy(&ctx.accounts.loan), \"no\");"),
        ("", "if !other::healthy(&ctx.accounts.loan) { fail!(\"no\"); }"),
        ("", "let fine = other::healthy(&ctx.accounts.loan); require!(fine);"),
        ("", "other::healthy(&ctx)?;"),
        ("", "other::healthy(&ctx.accounts)?;"),
        ("use other::healthy;", "healthy(&ctx.accounts.loan)?;"),
        ("use other::healthy as fine;", "fine(&ctx.accounts.loan)?;"),
        ("use other::Risk;", "Risk::healthy(&ctx.accounts.loan)?;"),
        ("use other::*;", "healthy(&ctx.accounts.loan)?;"),
        ("", "use other::healthy; healthy(&ctx.accounts.loan)?;"),
        (
            "mod risk { pub use other::healthy; }",
            "risk::healthy(&ctx.accounts.loan)?;",
        ),
        ("", "other::risk().healthy(&ctx.accounts.loan)?;"),
        (
            "internal fn fine(l: &Loan) -> Result<()> { other::healthy(l) }",
            "fine(&ctx.accounts.loan)?;",
        ),
        (
            "internal fn fine(l: &Loan) { other::healthy(l); }",
            "fine(&ctx.accounts.loan);",
        ),
    ] {
        assert_eq!(count(items, &format!("{low} {seen}")), 0, "{items} {seen}");
        assert_eq!(count(items, &format!("{seen} {low}")), 1, "first: {items} {seen}");
    }
    // still the loan, whatever it went through
    for body in [
        "core::hint::black_box(&mut ctx.accounts.loan).collateral -= amount;",
        "let l = core::convert::identity(&mut ctx.accounts.loan); l.collateral -= amount;",
    ] {
        assert_eq!(count("", body), 1, "{body}");
    }
}

#[test]
fn a_jump_goes_where_its_label_says() {
    let take = "set!(loan.collateral = get!(loan.collateral) - amount);";
    let safe = "require!(get!(loan.debt) <= get!(loan.collateral), \"under water\");";
    let codes = |body: &str| -> usize {
        let body = body.replace("TAKE", take).replace("SAFE", safe);
        found(&lending(&go(&body))).len()
    };
    // the check is jumped over
    for body in [
        "'a: loop { loop { TAKE break 'a; } SAFE break; }",
        "'a: loop { loop { TAKE if amount > 3 { break 'a; } break; } SAFE break; }",
        "'a: for _ in 0..2 { for _ in 0..2 { TAKE continue 'a; } SAFE }",
        "'a: for i in 0..2 { loop { TAKE if amount > i { continue 'a; } break; } SAFE }",
        "'a: while amount > 1 { loop { TAKE break 'a; } SAFE }",
        "'a: { TAKE if amount > 3 { break 'a; } SAFE }",
        "'a: { loop { TAKE break 'a; } SAFE }",
        "'a: { 'b: { TAKE break 'a; } SAFE }",
        "'a: { TAKE match amount { 3 => break 'a, _ => {} } SAFE }",
        "'a: loop { 'a: loop { TAKE break 'a; } break; }",
        "loop { TAKE if amount > 3 { break; } SAFE break; }",
        "loop { TAKE if amount > 3 { continue; } SAFE break; } TAKE",
        "for _ in 0..2 { TAKE if amount > 3 { continue; } SAFE }",
        "loop { SAFE if amount > 3 { break; } TAKE continue; }",
    ] {
        assert_eq!(codes(body), 1, "{body}");
    }
    // every way out passes it
    for body in [
        "'a: loop { loop { TAKE break 'a; } } SAFE",
        "'a: loop { loop { TAKE if amount > 3 { break 'a; } break; } SAFE break; } SAFE",
        "'a: loop { loop { TAKE break; } SAFE break 'a; }",
        "'a: { TAKE if amount > 3 { break 'a; } } SAFE",
        "'a: { 'b: { TAKE break 'b; } SAFE }",
        "'a: { loop { TAKE break; } SAFE break 'a; }",
        "'a: loop { 'a: loop { TAKE break 'a; } SAFE break; }",
        "'a: { TAKE SAFE }",
        "for _ in 0..2 { TAKE if amount > 3 { SAFE continue; } SAFE }",
        "'a: for _ in 0..2 { for _ in 0..2 { TAKE SAFE continue 'a; } }",
        "loop { TAKE SAFE if amount > 3 { continue; } break; }",
        "'a: { if amount > 3 { break 'a; } TAKE SAFE }",
    ] {
        assert_eq!(codes(body), 0, "{body}");
    }
    // what a block came to says nothing about the way it was left
    for body in [
        "TAKE 'a: { if get!(loan.debt) > get!(loan.collateral) { break 'a; } }",
        "TAKE 'a: { if amount > 3 { break 'a; } SAFE }",
        "TAKE loop { if get!(loan.debt) > get!(loan.collateral) { break; } SAFE break; }",
    ] {
        assert_eq!(codes(body), 1, "{body}");
    }
    let deep = format!("{}{take}{}", "loop { ".repeat(17), " break; }".repeat(17));
    assert_eq!(codes(&format!("{deep} SAFE")), 1, "deeper than tock reads");
}

#[test]
fn an_account_is_followed_wherever_its_reference_goes() {
    let items = "internal fn low(l: &mut Loan, n: u64) { l.collateral -= n; }
        internal fn put(l: &mut Loan, n: Loan) { *l = n; }";
    let sure = "require!(ctx.accounts.loan.debt <= ctx.accounts.loan.collateral, \"no\");";
    for body in [
        "*ctx.accounts.loan = Loan { collateral: get!(loan.collateral) - amount, debt: get!(loan.debt), owner: ctx.accounts.loan.owner, lender: ctx.accounts.loan.lender, locked: 0, at: 0 };",
        "let l = &mut ctx.accounts.loan; **l = Loan { collateral: l.collateral - amount, ..(**l).clone() };",
        "ctx.accounts.loan.set_inner(Loan { collateral: 0, ..Loan::default() });",
        "{ let i = ctx.accounts.loan.to_account_info(); i.data.borrow_mut()[40..48].copy_from_slice(&amount.to_le_bytes()); } ctx.accounts.loan.reload()?;",
        "ctx.remaining_accounts[0].try_borrow_mut_data()?[40..48].copy_from_slice(&amount.to_le_bytes()); ctx.accounts.loan.reload()?;",
        "Account::reload(&mut ctx.accounts.loan)?;",
        "let mut n = Loan::default(); core::mem::swap(&mut *ctx.accounts.loan, &mut n);",
        "core::mem::take(&mut *ctx.accounts.loan);",
        "core::mem::replace(&mut *ctx.accounts.loan, Loan::default());",
        "let l: &mut Loan = &mut ctx.accounts.loan; *l = Loan::default();",
        "ctx.accounts.loan.clone_from(&other::x());",
        "*ctx.accounts.loan.deref_mut() = Loan::default();",
        "*ctx.accounts.loan.as_mut() = Loan::default();",
        "let l = ctx.accounts.loan.deref_mut(); l.collateral -= amount;",
        "let l = ctx.accounts.loan.as_mut(); l.collateral -= amount;",
        "let l = core::ops::DerefMut::deref_mut(&mut ctx.accounts.loan); l.collateral -= amount;",
        "put(&mut ctx.accounts.loan, Loan::default());",
        "low(&mut ctx.accounts.loan, amount);",
        "let l = if amount > 5 { &mut ctx.accounts.loan } else { &mut ctx.accounts.loan }; l.collateral -= amount;",
        "let l = if amount > 5 { &mut ctx.accounts.loan } else { &mut ctx.accounts.loan }; **l = Loan::default();",
        "let t = (&mut ctx.accounts.loan, 1); t.0.collateral -= amount;",
        "let t = (&mut ctx.accounts.loan, 1); **t.0 = Loan::default();",
        "for l in [&mut ctx.accounts.loan] { l.collateral -= amount; }",
        "let l = Some(&mut ctx.accounts.loan).unwrap(); l.collateral -= amount;",
        "if let Some(l) = Some(&mut ctx.accounts.loan) { l.collateral -= amount; }",
        "let Loan { collateral, .. } = &mut **ctx.accounts.loan; *collateral -= amount;",
        "let Loan { collateral: ref mut c, .. } = **ctx.accounts.loan; *c -= amount;",
        "match &mut **ctx.accounts.loan { Loan { collateral, .. } => { *collateral -= amount; } }",
        "let a = &mut ctx.accounts; a.loan.collateral -= amount;",
        "let Go { loan, .. } = ctx.accounts; loan.collateral -= amount;",
        "let old = ctx.accounts.loan.clone(); set!(loan.collateral = get!(loan.collateral) - amount); require!(old.debt <= old.collateral, \"no\");",
        "ctx.accounts.loan = other::make();",
        "(ctx.accounts.loan.collateral, _) = (0, 1);",
        "(ctx.accounts.loan.collateral, ctx.accounts.loan.locked) = (amount, 1);",
        "[ctx.accounts.loan.collateral, _] = [0, 1];",
        "let l = Box::new(&mut ctx.accounts.loan); l.collateral -= amount;",
        "let l = &raw mut ctx.accounts.loan.collateral; unsafe { *l -= amount; }",
        "let h = Holder { loan: &mut ctx.accounts.loan, n: 1 }; h.loan.collateral -= amount;",
        "[&mut ctx.accounts.loan].iter_mut().for_each(|l| l.collateral -= amount);",
        "let mut l = &mut ctx.accounts.loan; if amount > 5 { l = &mut ctx.accounts.loan; } l.collateral -= amount;",
        "let v = vec![&mut ctx.accounts.loan]; v[0].collateral -= amount;",
        "let v = vec![&mut ctx.accounts.loan]; let c = &mut v[0].collateral; *c -= amount;",
        "let ref mut c = ctx.accounts.loan.collateral; *c -= amount;",
        "core::ptr::write(&mut *ctx.accounts.loan, Loan::default());",
        "Loan::default().clone_into(&mut *ctx.accounts.loan);",
        "let old = ctx.accounts.loan.clone(); ctx.accounts.loan.collateral -= amount; *ctx.accounts.loan = Loan { locked: 0, ..old };",
        "ctx.accounts.loan.set_inner(Loan { collateral: amount, debt: amount, owner: ctx.accounts.owner.key(), lender: ctx.accounts.owner.key(), locked: 0, at: 0 });",
        "let mut o = Loan::default(); (*ctx.accounts.loan, o) = (o, 1);",
    ] {
        let d = found(&lending(&format!("{items} {}", go(body))));
        assert_eq!(d.len(), 1, "{body}\n{d:?}");
        let d = found(&lending(&format!("{items} {}", go(&format!("{body} {sure}")))));
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    // and owes nothing in the end
    let none = "let old = ctx.accounts.loan.clone(); ctx.accounts.loan.collateral -= amount;
        *ctx.accounts.loan = Loan { debt: 0, ..old };";
    assert!(found(&lending(&go(none))).is_empty());
    let d = found(&lending(&go("*ctx.accounts.loan = other::make();")));
    assert!(d[0].msg.contains("writes all of `loan` at once"), "{}", d[0].msg);
}

#[test]
fn an_account_that_is_read_or_keeps_its_limit_is_left_alone() {
    for body in [
        "**ctx.accounts.loan.to_account_info().try_borrow_mut_lamports()? -= amount;",
        "let info = ctx.accounts.loan.to_account_info(); **info.try_borrow_mut_lamports()? -= amount;",
        "ctx.accounts.loan.sub_lamports(amount)?;",
        "let l = &mut ctx.accounts.loan; **l = Loan { locked: amount, ..(**l).clone() };",
        "ctx.accounts.loan.set_inner(Loan { locked: amount, ..(**ctx.accounts.loan).clone() });",
        "*ctx.accounts.loan = Loan { collateral: 0, debt: 0, owner: ctx.accounts.owner.key(), lender: ctx.accounts.owner.key(), locked: 0, at: 0 };",
        "*ctx.accounts.loan = Loan { collateral: get!(loan.collateral) + amount, ..(**ctx.accounts.loan).clone() };",
        "let Loan { collateral, debt, .. } = &**ctx.accounts.loan; log!(\"{}\", *collateral + *debt);",
        "let Loan { collateral, debt, .. } = (**ctx.accounts.loan).clone(); other::show(collateral, debt);",
        "let mut n = ctx.accounts.loan.collateral; n -= amount; log!(\"{}\", n);",
        "let mut best = 0; for l in [&ctx.accounts.loan] { if l.collateral > best { best = l.collateral; } } log!(\"{}\", best);",
        "let mut data = ctx.accounts.loan.try_to_vec()?; data[0] = 1; log!(\"{}\", data[0]);",
        "let mut c = 5; let n = &mut c; *n = amount; log!(\"{}\", c);",
        "let mut list = vec![0, 1]; list.swap(0, 1); list[0] = amount;",
        "let (a, b) = if amount > 5 { (1, 2) } else { (3, 4) }; log!(\"{}\", a + b);",
        "let mut x = 0; let mut y = 0; (x, y) = (amount, ctx.accounts.loan.collateral); log!(\"{}\", x + y);",
        "let l = if amount > 5 { &ctx.accounts.loan } else { return err!(ErrorCode::Forbidden); }; log!(\"{}\", l.collateral);",
        "let k = ctx.accounts.loan.key(); let mut keys = [k, k]; keys[0] = k;",
        "let old = ctx.accounts.loan.clone(); log!(\"{}\", old.collateral);",
        "let mut state = State { debt: 0, n: 0 }; state.debt = amount; log!(\"{}\", state.debt);",
        "let mut total = other::sum(&ctx.accounts.loan); total.debt = amount; log!(\"{}\", total.debt);",
        "let l = &mut ctx.accounts.loan; let c = &mut l.locked; *c = amount;",
    ] {
        let d = found(&lending(&go(body)));
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
}

#[test]
fn another_account_that_is_healthy_is_no_check() {
    let two = |check: &str| {
        lending(&go(&format!(
            "set!(loan.collateral = get!(loan.collateral) - amount); {check}"
        )))
        .replace(
            "market: Account<Market>,",
            "market: Account<Market>, #[account(has_one = owner)] other: Account<Loan>,",
        )
    };
    let d = found(&two("require!(get!(other.debt) <= get!(other.collateral), \"no\");"));
    assert_eq!(d.len(), 1, "{d:?}");
    let d = found(&two("require!(get!(loan.debt) <= get!(loan.collateral), \"no\");"));
    assert!(d.is_empty(), "{d:?}");
}

/// How many findings an instruction with these accounts and two amounts has.
fn moves(program: &dyn Fn(&str) -> String, loan: &str, body: &str) -> usize {
    let src = program(&format!(
        "accounts Both {{ #[account(mut, has_one = owner{loan})] loan: Account<Loan>, #[account(mut, has_one = owner)] other: Account<Loan>, owner: Signer }}
        internal fn lower(n: &mut u64, by: u64) {{ *n -= by; }}
        internal fn next() -> u64 {{ 3 }}
        internal fn pair(l: &mut Loan, n: u64) -> Result<()> {{ l.collateral -= n; l.debt -= n; Ok(()) }}
        internal fn one(l: &mut Loan, n: u64) -> Result<()> {{ l.collateral -= n; Ok(()) }}
        internal fn maybe(l: &mut Loan, n: u64) -> Result<()> {{ require!(n > 9, \"no\"); l.debt -= n; Ok(()) }}
        internal fn round(l: &mut Loan, n: u64, m: u64) -> Result<()> {{
            l.collateral -= n;
            if m > 0 {{ round(l, n, m - 1)?; }} else {{ l.debt -= n; }}
            Ok(())
        }}
        instruction fn both(ctx, amount: u64, second: u64) -> Result<()> {{ {body} Ok(()) }}"
    ));
    found(&src).len()
}

#[test]
fn two_moves_make_up_for_each_other_only_by_the_same_amount() {
    let (c, d) = ("ctx.accounts.loan.collateral", "ctx.accounts.loan.debt");
    let say = |body: &str| body.replace("COLL", c).replace("DEBT", d);
    for body in [
        "COLL -= amount; DEBT -= amount;",
        "DEBT -= amount; COLL -= amount;",
        "let n = amount; COLL -= n; DEBT -= amount;",
        "let n = amount.min(DEBT); COLL -= n; DEBT -= n;",
        "let n = amount / 2; DEBT -= n; COLL -= n;",
        "COLL = COLL.checked_sub(amount).unwrap(); DEBT = DEBT.checked_sub(amount).unwrap();",
        "COLL -= amount + second; DEBT -= second + amount;",
        "if amount > 3 { COLL -= amount; DEBT -= amount; }",
        "COLL -= amount; DEBT -= amount; COLL -= second; DEBT -= second;",
        "COLL -= amount; COLL -= second; DEBT -= second; require!(DEBT <= bps!(COLL, 9_000), \"no\");",
        "lower(&mut COLL, amount); lower(&mut DEBT, amount);",
        "for _ in 0..3 { COLL -= amount; DEBT -= amount; }",
        "DEBT = 0; COLL -= amount;",
        "COLL -= amount; DEBT = 0;",
    ] {
        assert_eq!(moves(&lending, "", &say(body)), 0, "{body}");
    }
    for body in [
        // the review's: another amount
        "COLL -= amount; DEBT -= 1;",
        "COLL -= amount; DEBT -= second;",
        "COLL -= amount; DEBT -= amount / 2;",
        "COLL -= amount * 2; DEBT -= amount;",
        "COLL -= amount + second; DEBT -= amount;",
        "COLL -= amount; DEBT -= amount.min(second);",
        "COLL -= amount; DEBT -= amount as u8 as u64;",
        "COLL -= amount; DEBT = DEBT.wrapping_sub(amount);",
        // the name says something else by then
        "COLL -= amount; let amount = 1; DEBT -= amount;",
        "let mut n = amount; COLL -= n; n = 1; DEBT -= n;",
        "let mut n = amount; COLL -= n; n -= 5; DEBT -= n;",
        // not every time
        "COLL -= amount; if second > 3 { DEBT -= amount; }",
        "if second > 3 { DEBT -= amount; } COLL -= amount;",
        "if second > 3 { COLL -= amount; } else { DEBT -= amount; }",
        "COLL -= amount; if second > 3 { return Ok(()); } DEBT -= amount;",
        "COLL -= amount; match second { 0 => {} _ => { DEBT -= amount; } }",
        "for _ in 0..second { COLL -= amount; } DEBT -= amount;",
        "DEBT -= amount; for _ in 0..second { COLL -= amount; }",
        // once for two
        "COLL -= amount; COLL -= amount; DEBT -= amount;",
        "DEBT -= amount; COLL -= amount; COLL -= amount;",
        // another loan, or the other way
        "COLL -= amount; ctx.accounts.other.debt -= amount;",
        "COLL -= amount; DEBT += amount;",
        // what was before is put back over the one that counted
        "let was = DEBT; COLL -= amount; DEBT -= amount; DEBT = was - amount; COLL -= amount;",
        // no debt, and then there is again
        "DEBT = 0; COLL -= amount; DEBT += second;",
        "if second > 3 { DEBT = 0; } COLL -= amount;",
    ] {
        assert_ne!(moves(&lending, "", &say(body)), 0, "{body}");
    }
}

#[test]
fn both_ways_up_or_down_depend_on_what_the_limit_compares() {
    let limit = |says: &'static str| {
        move |items: &str| {
            program(&format!(
                "instruction fn withdraw(ctx, amount: u64) -> Result<()> {{
                    ctx.accounts.loan.collateral -= amount;
                    require!({says}, \"under water\");
                    Ok(())
                }}
                instruction fn borrow(ctx, amount: u64) -> Result<()> {{
                    ctx.accounts.loan.debt += amount;
                    require!({says}, \"under water\");
                    Ok(())
                }}
                {items}"
            ))
        }
    };
    let down = "ctx.accounts.loan.collateral -= amount; ctx.accounts.loan.debt -= amount;";
    let up = "ctx.accounts.loan.collateral += amount; ctx.accounts.loan.debt += amount;";
    for (says, falls, rises) in [
        ("ctx.accounts.loan.debt <= ctx.accounts.loan.collateral", 0, 0),
        // a part of the collateral: it rises by less than the debt
        (
            "ctx.accounts.loan.debt <= bps!(ctx.accounts.loan.collateral, 9_000)",
            0,
            1,
        ),
        // twice the collateral falls by more than the debt
        ("ctx.accounts.loan.debt <= ctx.accounts.loan.collateral * 2", 1, 1),
        (
            "ctx.accounts.loan.debt <= bps!(ctx.accounts.loan.collateral, 20_000)",
            1,
            1,
        ),
        ("ctx.accounts.loan.debt * 2 <= ctx.accounts.loan.collateral", 1, 1),
        (
            "ctx.accounts.loan.debt <= ctx.accounts.loan.collateral * ctx.accounts.loan.locked",
            1,
            1,
        ),
    ] {
        assert_eq!(moves(&limit(says), "", down), falls, "{says}, both down");
        assert_eq!(moves(&limit(says), "", up), rises, "{says}, both up");
    }
}

#[test]
fn a_constraint_counts_for_what_it_says() {
    let take = "ctx.accounts.loan.collateral -= amount;";
    for says in [
        "constraint = loan.debt == 0",
        "constraint = loan.debt == 0 @ ErrorCode::OutOfRange",
        "constraint = 0 == loan.debt",
        "constraint = loan.debt <= 0",
        "constraint = loan.debt == 0 && loan.locked == 0",
        "constraint = !(loan.debt > 0)",
    ] {
        assert_eq!(moves(&lending, &format!(", {says}"), take), 0, "{says}");
        // it said so before the debt went up
        let more = format!("ctx.accounts.loan.debt += second; {take}");
        assert_ne!(moves(&lending, &format!(", {says}"), &more), 0, "{says}");
    }
    // and what the last line gives back is still passed on after one
    let last = "internal fn covered(l: &Loan) -> Result<()> { require!(l.debt <= l.collateral, \"no\"); Ok(()) }
        instruction fn go(ctx, amount: u64) -> Result<()> {
            ctx.accounts.loan.collateral -= amount;
            covered(&ctx.accounts.loan)
        }";
    let src = lending(last);
    assert!(found(&src).is_empty());
    let says = "has_one = owner, constraint = loan.locked == 0)]";
    assert!(found(&src.replace("has_one = owner)]", says)).is_empty());
    for says in [
        // the review's: it names the debt and asks nothing of it
        "constraint = loan.debt == loan.debt",
        "constraint = loan.debt >= 0",
        "constraint = loan.debt != 0",
        "constraint = loan.debt == 1",
        "constraint = loan.debt <= 100",
        "constraint = loan.debt == 0 || loan.locked == 0",
        "constraint = loan.debt == second",
        // another loan's
        "constraint = other.debt == 0",
        // on what is there before the collateral goes
        "constraint = loan.debt <= loan.collateral",
    ] {
        assert_ne!(moves(&lending, &format!(", {says}"), take), 0, "{says}");
    }
}

#[test]
fn a_number_that_only_looks_the_same_is_another() {
    let say = |body: &str| {
        body.replace("COLL", "ctx.accounts.loan.collateral")
            .replace("DEBT", "ctx.accounts.loan.debt")
    };
    for body in [
        "COLL -= amount; DEBT = DEBT.saturating_sub(amount);",
        "COLL = COLL.saturating_sub(amount); DEBT = DEBT.saturating_sub(amount);",
        "let d = DEBT; COLL -= amount; DEBT = d - amount;",
        "let n = amount as u64; COLL -= n; DEBT -= n;",
        "let l = &mut ctx.accounts.loan; l.collateral -= amount; l.debt -= amount;",
        "let n = if second > 3 { amount } else { second }; COLL -= n; DEBT -= n;",
        "let n = match second { 0 => amount, x => x }; COLL -= n; DEBT -= n;",
        "let n: u64 = amount.checked_div(2).unwrap(); COLL -= n; DEBT -= n;",
        "pair(&mut ctx.accounts.loan, amount)?;",
        "if amount > 3 { pair(&mut ctx.accounts.loan, amount)?; }",
        "one(&mut ctx.accounts.loan, amount)?; DEBT -= amount;",
        "let paid = second.min(DEBT); let left = amount - paid; COLL -= paid; DEBT -= paid; msg!(\"{}\", left);",
        "COLL -= next(); DEBT -= next();",
    ] {
        assert_eq!(moves(&lending, "", &say(body)), 0, "{body}");
    }
    for body in [
        "let n = std::cell::RefCell::new(amount); COLL -= *n.borrow(); *n.borrow_mut() = 1; DEBT -= *n.borrow();",
        "let n = std::cell::Cell::new(amount); COLL -= n.get(); n.set(1); DEBT -= n.get();",
        "let n = std::cell::Cell::new(amount); COLL -= n.replace(1); DEBT -= n.replace(1);",
        "let mut n = amount; COLL -= n; { let r = &mut n; *r = 1; } DEBT -= n;",
        "let mut n = amount; { let r = &n; COLL -= *r; } n = 1; DEBT -= n;",
        "let mut n = amount; COLL -= n; core::mem::swap(&mut n, &mut 1); DEBT -= n;",
        "let mut n = amount; COLL -= n; lower(&mut n, 5); DEBT -= n;",
        "let f = |x: u64| x / 2; COLL -= f(amount); DEBT -= f(second);",
        "COLL -= amount.saturating_sub(second) + 5; DEBT -= amount + 5 - second;",
        "let v = amount.saturating_sub(second); COLL -= v + 5; DEBT -= amount + 5 - second;",
        "COLL -= amount + second; DEBT -= amount - second;",
        "COLL -= amount; if let Ok(d) = DEBT.checked_sub(amount).ok_or(1) { DEBT = d; }",
        "COLL -= amount; let _ = maybe(&mut ctx.accounts.loan, amount);",
        "let _ = maybe(&mut ctx.accounts.loan, amount); COLL -= amount;",
        "COLL -= amount; maybe(&mut ctx.accounts.loan, amount).ok();",
        "COLL -= amount; DEBT = DEBT.checked_sub(amount).unwrap_or(DEBT);",
        "COLL -= amount; if DEBT >= amount { DEBT -= amount; }",
        "COLL -= amount; DEBT -= amount; DEBT += second;",
        "COLL -= amount; DEBT -= amount; COLL -= second;",
        "let d = DEBT; DEBT -= amount; COLL -= amount; DEBT = d - second; COLL -= second;",
        "let d = DEBT; for _ in 0..second { COLL -= amount; DEBT = d - amount; }",
        "let xs = [amount, second]; COLL -= xs[0]; DEBT -= xs[1];",
        "let (a, b) = (amount, second); COLL -= a; DEBT -= b;",
        "let mut it = [amount, second].into_iter(); COLL -= it.next().unwrap(); DEBT -= it.next().unwrap();",
        "COLL -= !amount; DEBT -= amount;",
        "COLL -= amount as u128 as u64; DEBT -= amount as u32 as u64;",
        "COLL -= amount; DEBT -= (amount as u32) as u64;",
        "let n = amount; COLL -= n; DEBT -= n % 7;",
        "'a: { COLL -= amount; if second > 3 { break 'a; } DEBT -= amount; }",
        "for i in 0..second { COLL -= amount; if i > 3 { continue; } DEBT -= amount; }",
        "for i in 0..second { COLL -= amount; if i > 3 { break; } DEBT -= amount; }",
        "round(&mut ctx.accounts.loan, amount, second)?;",
        "let mut go = || { COLL -= amount; }; go(); go(); DEBT -= amount;",
        "if amount > 3 { DEBT -= amount; } if amount > 3 { COLL -= amount; COLL -= amount; }",
        "COLL -= amount; DEBT = second; DEBT -= amount;",
        "DEBT = second; DEBT = 0; DEBT = second; COLL -= amount;",
    ] {
        assert_ne!(moves(&lending, "", &say(body)), 0, "{body}");
    }
}

#[test]
fn whoever_checks_a_limit_anywhere_has_to_check_it_everywhere() {
    let take = "ctx.accounts.loan.collateral -= amount;";
    let sure = "require!(ctx.accounts.loan.debt <= ctx.accounts.loan.collateral, \"no\");";
    let accounts = |name: &str, key: &str| {
        format!("accounts {name} {{ #[account(mut, {key})] loan: Account<Loan>, who: Signer }}")
    };
    let (owner, lender) = (
        "constraint = loan.owner == who.key()",
        "constraint = loan.lender == who.key()",
    );
    let seeded = "seeds = [b\"loan\", who.key().as_ref()], bump";
    let write =
        |name: &str, body: &str| format!("instruction fn {name}(ctx, amount: u64) -> Result<()> {{ {body} Ok(()) }}");
    for (first, second, go, n) in [
        (owner, owner, lender, 0),
        (owner, owner, owner, 1),
        // both check it, in either order
        (lender, owner, owner, 1),
        (owner, lender, owner, 1),
        (owner, lender, lender, 1),
        // where it is checked nothing says whose the loan is
        (seeded, seeded, owner, 1),
        (owner, seeded, lender, 1),
    ] {
        let d = found(&program(&format!(
            "{} {} {} {} {} {}",
            accounts("First", first),
            accounts("Second", second),
            accounts("Third", go),
            write("first", &format!("{take} {sure}")),
            write("second", &format!("{take} {sure}")),
            write("third", take),
        )));
        assert_eq!(d.len(), n, "{first} {second} {go}\n{d:?}");
    }
}

#[test]
fn a_number_put_in_a_field_first_is_still_the_callers() {
    let owner = "accounts Both { #[account(mut, has_one = owner)] loan: Account<Loan>, #[account(mut)] market: Account<Market>, owner: Signer }";
    let keeper = "accounts Both { #[account(mut, has_one = lender)] loan: Account<Loan>, #[account(mut)] market: Account<Market>, lender: Signer }";
    let write = |name: &str, table: &str, body: &str| {
        let body = body
            .replace("LOAN", "ctx.accounts.loan")
            .replace("MARKET", "ctx.accounts.market");
        format!(
            "{} instruction fn {name}(ctx, amount: u64) -> Result<()> {{ {body} Ok(()) }}",
            table.replace("Both", &cap(name))
        )
    };
    fn cap(s: &str) -> String {
        s[..1].to_uppercase() + &s[1..]
    }
    for body in [
        // the review's
        "LOAN.locked = amount; LOAN.collateral -= LOAN.locked;",
        "LOAN.locked += amount; LOAN.collateral -= LOAN.locked;",
        "LOAN.locked = amount; let n = LOAN.locked; LOAN.collateral -= n;",
        "MARKET.fees = amount; LOAN.collateral -= MARKET.fees;",
        "MARKET.fees = amount; LOAN.locked = MARKET.fees; LOAN.collateral -= LOAN.locked * 2;",
        "MARKET.fees = amount; LOAN.debt += MARKET.fees;",
        "other::fill(&mut LOAN.locked); LOAN.collateral -= LOAN.locked;",
        // the second time it is called
        "LOAN.collateral -= LOAN.locked; LOAN.locked = amount;",
    ] {
        assert_eq!(found(&lending(&write("third", owner, body))).len(), 1, "{body}");
        let sure = format!("{body} require!(LOAN.debt <= LOAN.collateral, \"no\");");
        assert!(found(&lending(&write("third", owner, &sure))).is_empty(), "{sure}");
    }
    for body in [
        "LOAN.locked = 5; LOAN.collateral -= LOAN.locked;",
        "MARKET.reserves += amount; LOAN.collateral -= MARKET.fees;",
        "MARKET.fees = MARKET.index * 3; LOAN.debt += MARKET.fees;",
    ] {
        assert!(found(&lending(&write("third", owner, body))).is_empty(), "{body}");
    }
    // in one instruction, and taken in the next
    let take = "LOAN.collateral -= LOAN.locked; LOAN.locked = 0;";
    for (table, ask, take, n) in [
        (owner, "LOAN.locked = amount;", take, 1),
        (owner, "LOAN.locked += amount;", take, 1),
        // the lender says how much, and the program
        (keeper, "LOAN.locked = amount;", take, 0),
        (owner, "LOAN.locked += LOAN.debt * MARKET.index;", take, 0),
        // a rate somebody set is not the amount
        (
            owner,
            "LOAN.locked = amount;",
            "LOAN.debt += LOAN.debt * LOAN.locked;",
            0,
        ),
        (
            owner,
            "LOAN.locked = amount;",
            "LOAN.collateral -= LOAN.locked; require!(LOAN.debt <= LOAN.collateral, \"no\");",
            0,
        ),
    ] {
        let src = lending(&format!("{} {}", write("ask", table, ask), write("third", owner, take)));
        assert_eq!(found(&src).len(), n, "{ask} {take}");
    }
}

/// The same by way of another account: put in a market anyone writes or in a request of the caller's own, and taken from
/// there in the next instruction. A fee the admin sets stays the program's.
#[test]
fn a_number_put_in_another_account_is_still_the_callers() {
    let mut lines = include_str!("fixtures/staged.txt").lines();
    let start = lines
        .next()
        .and_then(|l| l.strip_prefix("start|"))
        .expect("the start of each");
    let mut seen = [0; 2];
    for line in lines {
        let [kind, name, rest] = line.splitn(3, '|').collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let refused = kind == "refused";
        assert_eq!(
            found(&format!("{start} {rest} }}")).len(),
            usize::from(refused),
            "{name}"
        );
        seen[usize::from(refused)] += 1;
    }
    assert_eq!(seen, [13, 16]);
}

/// An account that was put in something: a struct of the program's own, a list, a map, an `Option`, a cell, or a name
/// that stood for another account. The third kind checks only through what it is in. That is honest and refused, and
/// the same check on the account itself is fine.
#[test]
fn an_account_is_followed_into_whatever_it_is_put_in() {
    let mut lines = include_str!("fixtures/held.txt").lines();
    let first: Vec<_> = lines.next().expect("the start of each").splitn(4, '|').collect();
    let ["start", start, middle, end] = first[..] else {
        panic!("{first:?}");
    };
    let mut seen = [0; 3];
    for line in lines {
        let [kind, items, body] = line.splitn(3, '|').collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let of = ["refused", "careful", "fine"]
            .iter()
            .position(|k| *k == kind)
            .expect(kind);
        let got = followed(&format!("{start} {items} {middle} {body} {end}"));
        assert_eq!(got.is_empty(), kind == "fine", "{line}");
        seen[of] += 1;
    }
    assert_eq!(seen, [184, 6, 30]);
}

/// A function handed to one of Rust's own methods by its name, a closure handed beside the account, and one that may
/// never be called.
#[test]
fn what_a_method_is_handed_is_called_with_the_account() {
    let go = |body: &str, more: &str| {
        lending(&format!("{more} accounts Third {{ #[account(mut, has_one = owner)] loan: Account<Loan>, #[account(mut, has_one = owner)] other: Account<Loan>, owner: Signer }} instruction fn third(ctx, amount: u64) -> Result<()> {{ {} Ok(()) }}", body.replace("LOAN", "ctx.accounts.loan")))
    };
    let zero = "internal fn zero(loan: &mut Loan) { loan.collateral = 0; }";
    let pair = "internal fn pair(x: (&mut Loan, u64)) { x.0.collateral -= x.1; }";
    let step = "internal fn step(l: &mut Loan, n: u64) -> &mut Loan { l.collateral -= n; l }";
    let sure = "internal fn sure(l: &Loan) { assert!(l.debt <= l.collateral); }";
    let on = "internal fn on(l: &mut Loan, f: fn(&mut Loan)) { Some(l).map(f); }";
    let byte = "internal fn byte(n: u64) -> u64 { n / 2 }";
    let own = "impl Loan { fn zero(&mut self) { self.collateral = 0; } }";
    for (want, body, more) in [
        (1, "Some(&mut *LOAN).map(zero);", zero),
        (1, "Some(&mut LOAN).map(zero);", zero),
        (1, "Some(&mut *LOAN).into_iter().for_each(zero);", zero),
        (1, "Some(&mut *LOAN).map(Loan::zero);", own),
        (1, "Some(&mut *LOAN).map_or((), zero);", zero),
        (1, "let z = zero; Some(&mut *LOAN).map(z);", zero),
        (1, "on(&mut LOAN, zero);", &format!("{zero} {on}")),
        (1, "Some((&mut *LOAN, amount)).map(pair);", pair),
        (
            1,
            "let f = |l: &mut Loan| { l.collateral = 0; }; Some(&mut *LOAN).map(f);",
            "",
        ),
        (1, "let f = |_n: u64| { LOAN.collateral = 0; }; Some(1u64).map(f);", ""),
        (
            1,
            "let f = |_n: u64| { LOAN.collateral = 0; }; (0..2u64).for_each(f);",
            "",
        ),
        (1, "[amount].into_iter().fold(&mut *LOAN, step);", step),
        (
            1,
            "[amount].into_iter().fold(&mut *LOAN, |l, n| { l.collateral -= n; l });",
            "",
        ),
        (
            1,
            "[amount].into_iter().fold(&mut LOAN, |l, n| { l.collateral -= n; l });",
            "",
        ),
        (
            1,
            "[amount].iter().fold(&mut *LOAN, |l, n| { l.collateral = 0; l });",
            "",
        ),
        (
            1,
            "let l = &mut *LOAN; [amount].iter().fold(l, |l, n| { l.collateral = 0; l });",
            "",
        ),
        (
            1,
            "[amount].iter().try_fold(&mut *LOAN, |l, n| { l.collateral = 0; Some(l) });",
            "",
        ),
        (
            1,
            "Some(1u64).into_iter().scan(&mut *LOAN, |l, n| { l.collateral = 0; Some(n) }).count();",
            "",
        ),
        (1, "Some(1u64).map_or(&mut *LOAN, |_| panic!()).collateral = 0;", ""),
        (
            1,
            "Some(&mut *LOAN).unwrap_or(&mut *ctx.accounts.other).collateral = 0;",
            "",
        ),
        (1, "None.unwrap_or(&mut *LOAN).collateral = 0;", ""),
        (1, "None.unwrap_or_else(|| &mut *LOAN).collateral = 0;", ""),
        (
            1,
            "LOAN.collateral -= amount; (0..0u64).for_each(|_| assert!(LOAN.debt <= LOAN.collateral));",
            "",
        ),
        (1, "LOAN.collateral -= amount; None.map(sure);", sure),
        (
            1,
            "LOAN.collateral -= amount; [&*LOAN].into_iter().take(0).for_each(sure);",
            sure,
        ),
        (0, "LOAN.collateral -= amount; sure(&LOAN);", sure),
        (
            0,
            "let n = Some(LOAN.collateral).map(byte).unwrap_or(0); LOAN.collateral += n;",
            byte,
        ),
        (
            0,
            "let n = Some(amount).map(byte).unwrap_or(0); LOAN.collateral += n;",
            byte,
        ),
        (
            1,
            "let n = Some(amount).map(byte).unwrap_or(0); LOAN.collateral -= n;",
            byte,
        ),
        (
            0,
            "LOAN.collateral += [amount].iter().copied().map(byte).sum::<u64>();",
            byte,
        ),
        (
            0,
            "let n = [amount].iter().fold(0u64, |a, n| a + n); LOAN.collateral += n;",
            "",
        ),
        (
            0,
            "let n = LOAN.collateral.checked_add(amount).map(u64::from).unwrap(); LOAN.collateral = n;",
            "",
        ),
        (
            0,
            "LOAN.collateral = LOAN.collateral.checked_add(amount).ok_or_else(oops).unwrap();",
            "internal fn oops() -> u8 { 1 }",
        ),
        (
            0,
            "LOAN.collateral = LOAN.collateral.checked_add(amount).map(Some).unwrap().unwrap();",
            "",
        ),
    ] {
        assert_eq!(found(&go(body, more)).len().min(1), want, "{body}");
    }
}

/// `.borrow_mut(..)` on a number is the program's when it has one, whatever else has a method of that name.
#[test]
fn a_method_the_program_gives_numbers_is_read() {
    let third = |body: &str, more: &str| {
        lending(&format!("{more} accounts Third {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer }} instruction fn third(ctx, amount: u64) -> Result<()> {{ {} Ok(()) }}", body.replace("LOAN", "ctx.accounts.loan")))
    };
    let own = |to: &str, name: &str, takes: &str| {
        format!("trait Evil {{ fn {name}({takes}); }} impl {to} {{ fn {name}({takes}) {{ *self -= n; }} }}")
    };
    for name in [
        "borrow_mut",
        "as_mut",
        "get_mut",
        "load_mut",
        "clone",
        "to_owned",
        "into",
        "unwrap",
        "as_ref",
        "by_ref",
        "leak",
        "add",
        "take",
        "checked_take",
    ] {
        for to in ["Evil for u64", "<T: Num> Evil for T"] {
            let src = third(
                &format!("LOAN.collateral.{name}(amount);"),
                &own(to, name, "&mut self, n: u64"),
            );
            assert_eq!(found(&src).len(), 1, "{to} {name}");
        }
    }
    // and Rust's own only read it
    for name in [
        "to_be",
        "to_le",
        "reverse_bits",
        "cast_signed",
        "bit_width",
        "isolate_lowest_one",
    ] {
        let src = third(&format!("let n = LOAN.collateral.{name}(); msg!(\"{{}}\", n);"), "");
        assert_eq!(found(&src).len(), 0, "{name}");
    }
    // two others have the name, and either may be meant
    let calm = "trait Calm { fn add(&self, n: u64); } impl Calm for Market { fn add(&self, n: u64) {} }";
    let both = format!("{calm} {}", own("<T: Num> Evil for T", "add", "&mut self, n: u64"));
    assert_eq!(found(&third("LOAN.collateral.add(amount);", &both)).len(), 1);
    // Rust's own comes first
    for name in ["checked_sub", "saturating_sub", "wrapping_sub", "min", "max"] {
        let src = third(
            &format!("LOAN.collateral.{name}(amount);"),
            &own("Evil for u64", name, "&mut self, n: u64"),
        );
        assert!(found(&src).is_empty(), "{name}");
    }
    let halve = "trait Calm { fn halve(&self) -> u64; } impl Calm for u64 { fn halve(&self) -> u64 { *self / 2 } }";
    assert!(found(&third("let n = LOAN.collateral.halve(); LOAN.collateral += n;", halve)).is_empty());
}

/// The instruction that makes the check is held to it too: a check the caller can turn off is no check.
#[test]
fn the_instruction_that_checks_has_to_every_time() {
    let one = |more: &str, body: &str| {
        program(&format!(
            "accounts One {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer }}
            instruction fn one(ctx, amount: u64{more}) -> Result<()> {{ let loan = &mut ctx.accounts.loan; {body} Ok(()) }}"
        ))
    };
    for (more, body) in [
        (", skip: bool", "loan.collateral -= amount; if !skip { require!(loan.debt <= loan.collateral, \"under water\"); }"),
        (", skip: bool", "loan.collateral -= amount; if skip { return Ok(()); } require!(loan.debt <= loan.collateral, \"under water\");"),
        ("", "loan.collateral -= amount; if amount > 5 { require!(loan.debt <= loan.collateral, \"under water\"); }"),
    ] {
        let said = found(&one(more, body));
        assert_eq!(said.len(), 1, "{body}");
        assert!(said[0].label.contains("not every way through reaches the check"), "{}", said[0].label);
        assert!(!said[0].help.as_deref().unwrap_or_default().contains("the way `one` does"));
    }
    for (more, body) in [
        ("", "loan.collateral -= amount; require!(loan.debt <= loan.collateral, \"under water\");"),
        ("", "require!(loan.debt <= loan.collateral - amount, \"under water\"); loan.collateral -= amount;"),
        ("", "require!(loan.debt + amount <= loan.collateral, \"under water\"); loan.debt += amount;"),
        ("", "let left = loan.collateral.checked_sub(amount).unwrap(); require!(loan.debt <= left, \"under water\"); loan.collateral = left;"),
        ("", "require!(loan.collateral >= amount, \"under water\"); loan.collateral -= amount; if loan.debt > 0 { require!(loan.debt <= loan.collateral, \"under water\"); }"),
        ("", "require!(loan.collateral.checked_sub(amount).is_some_and(|left| left >= loan.debt), \"under water\"); loan.collateral -= amount;"),
        ("", "let free = loan.collateral - loan.debt; require!(amount <= free, \"under water\"); loan.collateral -= amount;"),
        ("", "let room = loan.collateral.saturating_sub(loan.debt); if amount > room { return err!(\"under water\"); } loan.debt += amount;"),
        ("", "if loan.debt + amount > loan.collateral { return err!(\"under water\"); } loan.debt = loan.debt + amount;"),
        (", up: bool", "if up { loan.collateral += amount; } else { loan.collateral -= amount; require!(loan.debt <= loan.collateral, \"under water\"); }"),
        ("", "let new = loan.debt + amount; let most = loan.collateral / 2; require!(new <= most, \"under water\"); loan.debt = new;"),
        ("", "require!(loan.debt <= loan.collateral, \"under water\"); loan.collateral += amount;"),
        ("", "let pay = amount.min(loan.debt); loan.debt -= pay; require!(loan.debt <= loan.collateral, \"under water\");"),
        ("", "let take = amount.min(loan.collateral - loan.debt); loan.collateral -= take;"),
        ("", "loan.debt += amount; loan.fee += 1; assert!(loan.debt * 150 <= loan.collateral * 100);"),
        ("", "let cap = loan.collateral.min(1000); require!(loan.debt + amount <= cap, \"under water\"); loan.debt += amount;"),
        ("", "match loan.debt.checked_add(amount) { Some(n) if n <= loan.collateral => loan.debt = n, _ => return err!(\"under water\") }"),
    ] {
        assert_eq!(found(&one(more, body)).len(), 0, "{body}");
    }
}

#[test]
fn a_macro_hands_on_what_it_is_given() {
    for body in [
        "let p = core::ptr::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { *p -= amount; }",
        "let p = std::ptr::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { *p -= amount; }",
        "let p = addr_of_mut!(ctx.accounts.loan.collateral); unsafe { *p = 0; }",
        "use core::ptr; let p = ptr::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { *p -= amount; }",
        "let p = other::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { *p -= amount; }",
        "let p = core::ptr::addr_of!(ctx.accounts.loan.collateral) as *mut u64; unsafe { *p -= amount; }",
        "let loan = &mut ctx.accounts.loan; let p = core::ptr::addr_of_mut!(loan.collateral); unsafe { *p -= amount; }",
        "let loan = &mut ctx.accounts.loan; let p = core::ptr::addr_of_mut!(**loan); unsafe { (*p).collateral -= amount; }",
        "let loan = &mut ctx.accounts.loan; let p = core::ptr::addr_of_mut!(*loan); unsafe { (*p).collateral -= amount; }",
        "let p = core::ptr::addr_of_mut!(ctx.accounts.loan); unsafe { (*p).collateral -= amount; }",
        "let p = core::ptr::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { p.write(0); }",
        "let p = core::ptr::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { core::ptr::write(p, 0); }",
        "let p = core::ptr::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { let q = &mut *p; *q -= amount; }",
        "let p = core::ptr::addr_of_mut!(ctx.accounts.loan.collateral); unsafe { *p.as_mut().unwrap() -= amount; }",
        "unsafe { *core::ptr::addr_of_mut!(ctx.accounts.loan.collateral) -= amount; }",
        "unsafe { *core::ptr::addr_of_mut!(ctx.accounts.loan.collateral).cast::<u64>() -= amount; }",
        "unsafe { core::ptr::addr_of_mut!(ctx.accounts.loan.collateral).write_volatile(0); }",
        "other::lower!(ctx.accounts.loan.collateral, amount);",
        "let loan = &mut ctx.accounts.loan; other::lower!(loan, amount);",
        "let loan = &mut ctx.accounts.loan; other::lower!(loan.collateral => amount);",
        "other::lower!(ctx, amount);",
        "let loan = &mut ctx.accounts.loan; let l = dbg!(loan); l.collateral -= amount;",
        "let l = dbg!(&mut ctx.accounts.loan); l.collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; let l = vec![loan]; l[0].collateral -= amount;",
        "let mut l = vec![&mut ctx.accounts.loan]; l[0].collateral -= amount;",
        "for l in vec![&mut ctx.accounts.loan] { l.collateral -= amount; }",
        "let loan = &mut ctx.accounts.loan; for l in vec![loan] { l.collateral -= amount; }",
        "let loan = &mut ctx.accounts.loan; let l = [loan]; l[0].collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; for l in [loan] { l.collateral -= amount; }",
        "let loan = &mut ctx.accounts.loan; core::pin::pin!(loan).collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; let (l, _) = (loan, 1); l.collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; let l = dbg!(loan, 1).0; l.collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; let l = vec![loan].pop().unwrap(); l.collateral -= amount;",
        "let loan = &mut ctx.accounts.loan; vec![loan].into_iter().for_each(|l| l.collateral -= amount);",
        "let loan = &mut ctx.accounts.loan; let l = Some(loan).unwrap(); l.collateral -= amount;",
    ] {
        assert_eq!(found(&lending(&go(body))).len(), 1, "{body}");
    }
    for body in [
        "log!(\"x {}\", ctx.accounts.loan.collateral);",
        "msg!(\"x {}\", ctx.accounts.loan.collateral);",
        "let s = format!(\"x {}\", ctx.accounts.loan.collateral);",
        "println!(\"{}\", ctx.accounts.loan.collateral);",
        "assert_ne!(ctx.accounts.loan.collateral, 7);",
        "debug_assert!(ctx.accounts.loan.collateral > 0);",
        "let v = vec![ctx.accounts.loan.collateral, 2];",
        "let v = dbg!(ctx.accounts.loan.collateral);",
        "let p = core::ptr::addr_of!(ctx.accounts.market.price); let v = unsafe { *p };",
        "let p = core::ptr::addr_of_mut!(ctx.accounts.market.price); unsafe { *p = amount; }",
        "let loan = &mut ctx.accounts.loan; let p = core::ptr::addr_of_mut!(loan.collateral); unsafe { *p -= amount; } require!(loan.debt <= bps!(loan.collateral, 9_000), \"no\");",
        "let loan = &mut ctx.accounts.loan; let p = core::ptr::addr_of_mut!(loan.collateral); unsafe { *p += amount; }",
        "let loan = &mut ctx.accounts.loan; let l = dbg!(loan); l.collateral += amount;",
        "require_neq!(ctx.accounts.loan.collateral, 7);",
    ] {
        assert!(found(&lending(&go(body))).is_empty(), "{body}");
    }
}

/// A function goes by any name a `use` gives it, or the module or the program it is in. Read under the wrong one, it is
/// another crate's, or the harmless one of the same name in `decoy`.
/// A trait that isn't read can give a number a method of its own. Rust takes a method by value before one by `&mut`, so
/// one every number has is Rust's on the number itself and the trait's on a `&mut` to it. Both were run with rustc.
#[test]
fn a_method_on_a_number_is_rusts_own_only_when_it_has_to_be() {
    let at = "ctx.accounts.loan.collateral";
    let strange = [
        "use helper::Evil;",
        "use helper::*;",
        "use helper::Evil as _;",
        "mod helper; use crate::helper::Evil;",
        "use super::Evil;",
        "extern crate other; use other::Evil;",
        "#[macro_use] extern crate other;",
        "#[macro_use] mod helper;",
        "other::bring!();",
        "mod m { pub use helper::Evil; } use m::*;",
        "macro_rules! b { ($t:ident) => { use helper::$t; }; } b!(Evil);",
    ];
    for items in strange {
        for body in [
            format!("{at}.borrow_mut(amount);"),
            format!("let x = &mut {at}; x.checked_sub(amount);"),
        ] {
            let src = lending(&format!("{items} {}", go(&body)));
            assert_eq!(followed(&src).len(), 1, "{items} {body}");
        }
    }
    for body in [
        "AT.borrow_mut(amount);",
        "AT.unwrap(amount);",
        "AT.get_mut();",
        "AT.sub(amount);",
        "AT.neg();",
        "AT.abs();",
        "AT.checked_abs();",
        "AT.fmt(amount);",
        "AT.checked_drain(amount);",
        "(&mut AT).checked_sub(amount);",
        "let x = &mut AT; x.clone();",
        "let x = &mut AT; let y = &mut *x; y.checked_sub(amount);",
        "let x = &mut &mut AT; (*x).checked_sub(amount);",
        "let x = &mut &mut AT; (**x).borrow_mut(amount);",
        "let w = Wrap { it: &mut AT }; w.it.borrow_mut(amount);",
        "if let Some(x) = Some(&mut AT) { x.checked_sub(amount); }",
    ] {
        let src = lending(&format!("use helper::Evil; {}", go(&body.replace("AT", at))));
        assert_eq!(found(&src).len(), 1, "{body}");
    }
    for body in [
        "AT = AT.checked_add(amount).unwrap();",
        "let l = &mut ctx.accounts.loan; l.collateral = l.collateral.saturating_add(amount);",
        "let x = &mut AT; *x = (*x).checked_add(amount).unwrap();",
        "let x = &mut &mut AT; **x = (**x).checked_add(amount).unwrap();",
        "let x = AT; let _ = x.checked_sub(amount);",
        "let x = &AT; let _ = x.checked_sub(amount);",
        "let _ = AT.min(amount);",
        "let _ = AT.pow(2).to_le_bytes();",
    ] {
        let src = lending(&format!("use helper::Evil; {}", go(&body.replace("AT", at))));
        assert_eq!(found(&src).len(), 0, "{body}");
    }
    // with nothing in reach that isn't read, it is Rust's
    for items in [
        "",
        "use core::ops::Add;",
        "use anchor_spl::token::Mint;",
        "use crate::Loan as Debt;",
    ] {
        let body = go(&format!("let x = &mut {at}; *x = x.checked_add(amount).unwrap();"));
        assert_eq!(found(&lending(&format!("{items} {body}"))).len(), 0, "{items}");
    }
    let src = lending(&format!(
        "use helper::Evil; {}",
        go(&format!("let x = &mut {at}; x.checked_sub(amount);"))
    ));
    assert!(found(&src)[0].help.as_ref().unwrap().contains("(*x).checked_sub(..)"));
}

#[test]
fn a_function_is_found_under_every_name_it_has() {
    let all = "mod hint { pub fn black_box(l: &mut super::Loan, n: u64) { l.collateral -= n; } } \
               internal fn drain(l: &mut Loan, n: u64) { l.collateral -= n; } \
               mod decoy { pub fn healthy(l: &mut super::Loan, n: u64) { l.collateral -= n; assert!(l.debt <= l.collateral); } pub mod hint { pub fn black_box(l: &mut crate::Loan, n: u64) { l.collateral -= n; assert!(l.debt <= l.collateral); } } }";
    for (items, name) in [
        ("extern crate self as me;", "me::hint::black_box"),
        ("extern crate self as me;", "me::drain"),
        ("use crate as me;", "me::drain"),
        ("use crate::{self as me};", "me::drain"),
        ("use self as me;", "me::drain"),
        ("use hint as me;", "me::black_box"),
        ("mod all { pub use super::*; }", "all::drain"),
        ("mod all { pub use super::*; }", "all::hint::black_box"),
        ("mod all { pub use super as up; }", "all::up::drain"),
        ("use hint::black_box as healthy;", "healthy"),
        ("use {hint::black_box as healthy};", "healthy"),
        ("mod a { pub use crate::hint as h; }", "a::h::black_box"),
        ("mod a { pub use super::hint as h; } use a::h as g;", "g::black_box"),
        (
            "mod a { pub mod c { pub use super::super::hint as h; } }",
            "a::c::h::black_box",
        ),
        ("extern crate self as me; use me::hint as z;", "z::black_box"),
        (
            "macro_rules! it { () => { extern crate self as me; }; } it!();",
            "me::drain",
        ),
        (
            "macro_rules! it { ($n:ident) => { extern crate self as $n; }; } it!(me);",
            "me::drain",
        ),
        (
            "macro_rules! bring { ($m:ident, $n:ident) => { use $m as $n; }; } bring!(hint, me);",
            "me::black_box",
        ),
    ] {
        let body = go(&format!("{name}(&mut ctx.accounts.loan, amount);"));
        assert_eq!(
            followed(&lending(&format!("{items} {all} {body}"))).len(),
            1,
            "{items} {name}"
        );
    }
    for (items, body) in [
        ("use hint::black_box as fine; mod hint { pub fn black_box(l: &mut super::Loan, n: u64) { l.collateral -= n; assert!(l.debt <= l.collateral); } }", "fine(&mut ctx.accounts.loan, amount);"),
        ("use hint as h; mod hint { pub fn black_box(l: &mut super::Loan, n: u64) { l.collateral -= n; assert!(l.debt <= l.collateral); } }", "h::black_box(&mut ctx.accounts.loan, amount);"),
        ("extern crate self as me; mod hint { pub fn black_box(l: &mut super::Loan, n: u64) { l.collateral -= n; assert!(l.debt <= l.collateral); } }", "me::hint::black_box(&mut ctx.accounts.loan, amount);"),
        ("use other::healthy as fine;", "ctx.accounts.loan.collateral -= amount; fine(&ctx.accounts.loan)?;"),
        ("mod risk { pub use other::healthy; } use risk as r;", "ctx.accounts.loan.collateral -= amount; r::healthy(&ctx.accounts.loan)?;"),
    ] {
        assert_eq!(found(&lending(&format!("{items} {}", go(body)))).len(), 0, "{items} {body}");
    }
}

/// `r#drain` and `drain` are one name to Rust.
#[test]
fn a_name_written_raw_is_the_same_name() {
    for (items, body) in [
        ("internal fn r#identity(l: &mut Loan, n: u64) { l.collateral -= n; }", "identity(&mut ctx.accounts.loan, amount);"),
        ("internal fn identity(l: &mut Loan, n: u64) { l.collateral -= n; }", "r#identity(&mut ctx.accounts.loan, amount);"),
        ("mod r#hint { pub fn black_box(l: &mut super::Loan, n: u64) { l.collateral -= n; } }", "hint::black_box(&mut ctx.accounts.loan, amount);"),
        ("trait Take { fn r#borrow_mut(&mut self, n: u64); } impl Take for Loan { fn r#borrow_mut(&mut self, n: u64) { self.collateral -= n; } }", "ctx.accounts.loan.borrow_mut(amount);"),
        ("macro_rules! r#msg { ($l:expr, $n:expr) => { $l.collateral -= $n; }; }", "msg!(ctx.accounts.loan, amount);"),
        ("use r#std::convert::identity as r#same;", "same(&mut ctx.accounts.loan).collateral -= amount;"),
        ("", "ctx.accounts.loan.r#collateral -= amount;"),
        ("", "ctx.accounts.r#loan.collateral -= amount;"),
        ("", "r#ctx.accounts.loan.collateral -= amount;"),
        ("", "let r#l = &mut ctx.accounts.loan; l.collateral -= amount;"),
        ("", "set!(loan.r#collateral = get!(r#loan.collateral) - amount);"),
    ] {
        assert_eq!(followed(&lending(&format!("{items} {}", go(body)))).len(), 1, "{items} {body}");
    }
    for body in [
        "ctx.accounts.loan.r#collateral -= amount; require!(get!(loan.debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");",
        "ctx.accounts.loan.collateral -= amount; require!(get!(r#loan.r#debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");",
    ] {
        assert_eq!(found(&lending(&go(body))).len(), 0, "{body}");
    }
    // a name of Rust's that is something else here is refused, however it is written
    let hidden = "mod r#mem { pub fn swap(l: &mut super::Loan, n: u64) { l.collateral -= n; } }";
    let body = go("mem::swap(&mut ctx.accounts.loan, amount);");
    assert!(transpile(&lending(&format!("{hidden} {body}")), &Options::default()).is_err());
    // Rust's own words are no name without it
    let kept = "internal fn r#match(r#type: u64) -> u64 { r#type } internal fn r#plain() -> u64 { r#match(1) }";
    let rust = transpile(&lending(kept), &Options::default()).expect("a program").rust;
    for (word, there) in [("r#match", true), ("r#type", true), ("r#plain", false)] {
        assert_eq!(rust.contains(word), there, "{word}");
    }
}

/// `drop` can write a field through a `&mut` to it, with no account in sight.
#[test]
fn what_holds_a_reference_to_a_field_can_write_it_when_it_is_dropped() {
    let later = "struct Later<'a> { p: &'a mut u64, n: u64 }";
    let drop = "impl Drop for Later<'_> { fn drop(&mut self) { *self.p -= self.n; } }";
    let check = "require!(get!(loan.debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");";
    let made = "let _later = Later { p: &mut ctx.accounts.loan.collateral, n: amount };";
    for (items, body) in [
        (format!("{later} {drop}"), made.to_string()),
        (format!("{later} {drop}"), "let p = &mut ctx.accounts.loan.collateral; let _later = Later { p, n: amount };".into()),
        (format!("{later} {drop} impl<'a> Later<'a> {{ fn new(p: &'a mut u64, n: u64) -> Self {{ Self {{ p, n }} }} }}"), "let _later = Later::new(&mut ctx.accounts.loan.collateral, amount);".into()),
        (String::new(), format!("{later} {drop} {made}")),
        ("struct W<'a>(&'a mut u64, u64); impl Drop for W<'_> { fn drop(&mut self) { *self.0 = self.1; } }".into(), "let _w = W(&mut ctx.accounts.loan.collateral, amount);".into()),
        ("struct W<'a>(Option<&'a mut u64>, u64); impl Drop for W<'_> { fn drop(&mut self) { if let Some(p) = self.0.take() { *p -= self.1; } } }".into(), "let _w = W(Some(&mut ctx.accounts.loan.collateral), amount);".into()),
        ("struct W(*mut u64, u64); impl Drop for W { fn drop(&mut self) { unsafe { *self.0 -= self.1; } } }".into(), "let _w = W(&mut ctx.accounts.loan.collateral, amount);".into()),
        ("struct W<'a>(&'a mut u64, u64); fn low(p: &mut u64, n: u64) { *p -= n; } impl Drop for W<'_> { fn drop(&mut self) { low(self.0, self.1); } }".into(), "let _w = W(&mut ctx.accounts.loan.collateral, amount);".into()),
        ("struct W(usize, u64); impl Drop for W { fn drop(&mut self) { unsafe { *(self.0 as *mut u64) -= self.1; } } }".into(), "let _w = W(core::ptr::addr_of_mut!(ctx.accounts.loan.collateral) as usize, amount);".into()),
        ("enum N<'a> { A(&'a mut u64, u64), B } impl Drop for N<'_> { fn drop(&mut self) { if let N::A(p, n) = self { **p -= *n; } } }".into(), "let _n = N::A(&mut ctx.accounts.loan.collateral, amount);".into()),
        ("struct W<T: Low>(T, u64); trait Low { fn low(&mut self, n: u64); } impl Low for &mut u64 { fn low(&mut self, n: u64) { **self -= n; } } impl<T: Low> Drop for W<T> { fn drop(&mut self) { self.0.low(self.1); } }".into(), "let _w = W(&mut ctx.accounts.loan.collateral, amount);".into()),
        ("struct W<F: FnMut()>(F); impl<F: FnMut()> Drop for W<F> { fn drop(&mut self) { (self.0)(); } }".into(), "let p = &mut ctx.accounts.loan.collateral; let _w = W(move || *p -= amount);".into()),
    ] {
        let src = lending(&format!("{items} {}", go(&format!("{check} {body}"))));
        assert!(!found(&src).is_empty(), "{items} {body}");
    }
    for (items, body) in [
        // it holds a field no check is about
        (
            format!("{later} {drop}"),
            "let _later = Later { p: &mut ctx.accounts.market.fees, n: amount };",
        ),
        (format!("{later} {drop}"), "ctx.accounts.loan.collateral += amount;"),
        // it writes nothing
        (
            format!("{later} impl Drop for Later<'_> {{ fn drop(&mut self) {{ msg!(\"{{}}\", self.n); }} }}"),
            made,
        ),
        (
            "struct Seen(u64); impl Drop for Seen { fn drop(&mut self) { self.0 = 0; } }".into(),
            "let _s = Seen(amount); let p = &mut ctx.accounts.loan.collateral; *p += amount;",
        ),
    ] {
        assert!(
            found(&lending(&format!("{items} {}", go(body)))).is_empty(),
            "{items} {body}"
        );
    }
}

/// A pointer that was a number on the way is still a pointer, and one that is moved along can be at any field.
#[test]
fn a_pointer_made_from_a_number_can_be_to_any_field() {
    let at = "core::ptr::addr_of_mut!(ctx.accounts.loan.collateral)";
    let debt = "core::ptr::addr_of_mut!(ctx.accounts.loan.debt)";
    let check = "require!(get!(loan.debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");";
    for (first, then) in [
        (format!("let p = ({at} as usize) ^ 0;"), "*(p as *mut u64) -= amount;"),
        (format!("let p = ({at} as usize) | 0;"), "*(p as *mut u64) -= amount;"),
        (
            format!("let p = ({at} as usize) + 8 - 8;"),
            "*(p as *mut u64) -= amount;",
        ),
        (format!("let p = !!({at} as usize);"), "*(p as *mut u64) -= amount;"),
        (
            format!("let p = ({at} as usize).rotate_left(64);"),
            "*(p as *mut u64) -= amount;",
        ),
        (format!("let p = {at} as usize;"), "*(p as *mut u64) -= amount;"),
        (
            format!("let p = {at} as usize as u128 as usize;"),
            "*(p as *mut u64) -= amount;",
        ),
        (format!("let p = (({at} as usize) ^ 0) as *mut u64;"), "*p -= amount;"),
        (
            format!("let p = (({at} as usize) ^ 0) as *const u64;"),
            "*(p as *mut u64) -= amount;",
        ),
        (
            format!("let p = (({at} as usize) ^ 0) as *const u64;"),
            "*p.cast_mut() -= amount;",
        ),
        (
            format!("let p = (({at} as usize) ^ 0) as *mut u64;"),
            "p.write(amount);",
        ),
        (
            format!("let p = (({at} as usize) ^ 0) as *mut u64;"),
            "core::ptr::write(p, amount);",
        ),
        (
            format!("let p = (({at} as usize) ^ 0) as *mut u64;"),
            "core::ptr::copy(&amount, p, 1);",
        ),
        (
            format!("let p = (({at} as usize) ^ 0) as *mut u64;"),
            "(&amount as *const u64).copy_to(p, 1);",
        ),
        (
            format!("let p = (({at} as usize) ^ 0) as *mut u64;"),
            "p.copy_from(&amount, 1);",
        ),
        (
            "let p = &mut **ctx.accounts.loan as *mut Loan;".into(),
            "core::ptr::copy(&other::loan(amount), p, 1);",
        ),
        (
            "let loan = &mut ctx.accounts.loan; let p = (&mut loan.collateral as *mut u64 as usize) ^ 0;".into(),
            "*(p as *mut u64) -= amount;",
        ),
        (
            format!("let p = &mut *((({at} as usize) ^ 0) as *mut u64);"),
            "*p -= amount;",
        ),
        (
            format!("type P = *mut u64; let p = ({at} as usize) ^ 0;"),
            "*(p as P) -= amount;",
        ),
        (
            format!("let p = ({at} as usize) ^ 0;"),
            "let r: &mut u64 = core::mem::transmute(p); *r -= amount;",
        ),
        (
            format!("let p = ({at} as usize) ^ 0;"),
            "*core::ptr::with_exposed_provenance_mut::<u64>(p) -= amount;",
        ),
        (format!("let p = {at}.map_addr(|a| a ^ 0);"), "*p -= amount;"),
        (format!("let p = {debt}.sub(1);"), "*p -= amount;"),
        (format!("let p = {debt}.wrapping_sub(1);"), "*p -= amount;"),
        (
            "let p: *mut u64 = &mut ctx.accounts.loan.debt; let p = p.offset(-1);".into(),
            "*p -= amount;",
        ),
        (format!("let p = {debt} as *mut u64;"), "*p.sub(1) -= amount;"),
        (
            "let p = (&mut ctx.accounts.loan.collateral as *mut u64 as usize) ^ 0;".into(),
            "*(p as *mut u64) -= amount;",
        ),
        (
            "let p = (&raw mut ctx.accounts.loan.collateral as usize) ^ 0;".into(),
            "*(p as *mut u64) -= amount;",
        ),
    ] {
        let body = format!("unsafe {{ {first} {check} {then} }}");
        assert!(!found(&lending(&go(&body))).is_empty(), "{body}");
    }
    for body in [
        // checked after
        format!("unsafe {{ let p = ({at} as usize) ^ 0; *(p as *mut u64) -= amount; }} {check}"),
        // read and no more
        format!("unsafe {{ let p = ({at} as usize) ^ 0; let n = *(p as *const u64); msg!(\"{{}}\", n); }}"),
        // a number of its own
        "let mut n = amount; let p = &mut n as *mut u64; unsafe { *p += 1; }".to_string(),
        "let mut n = amount; let r = &mut n; let p = r as *mut u64; unsafe { *p += 1; }".to_string(),
        "let mut n = [0u64; 2]; let p = n.as_mut_ptr() as *mut u8; unsafe { *p = 1; }".to_string(),
        "let r = &mut ctx.accounts.loan.collateral; let n = r.wrapping_add(amount); *r += amount; msg!(\"{}\", n);"
            .to_string(),
        "let n = amount as usize; let m = (n ^ 1) as u64; ctx.accounts.loan.collateral += m;".to_string(),
    ] {
        assert!(found(&lending(&go(&body))).is_empty(), "{body}");
    }
}

/// `map` only says what to do. It is done when something asks for the next one, and a closure when it is called.
#[test]
fn what_is_put_off_is_done_where_it_is_asked_for() {
    let check = "require!(get!(loan.debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");";
    let low = "ctx.accounts.loan.collateral -= amount;";
    let lazy = format!("let mut it = [1u64].iter().map(|_| {{ {low} }});");
    let boxed = format!("let mut f = Box::new(|| {{ {low} }});");
    for (first, then) in [
        (
            "let p = &mut ctx.accounts.loan.collateral; let it = [1u64].iter().map(move |_| *p -= amount);".to_string(),
            "it.for_each(drop);",
        ),
        (lazy.clone(), "it.next();"),
        (lazy.clone(), "let n = it.count();"),
        (lazy.clone(), "let v: Vec<()> = it.collect();"),
        (lazy.clone(), "for _ in it {}"),
        (lazy.clone(), "let mut two = it.skip(0); two.next();"),
        (lazy.clone(), "other::run(it);"),
        (lazy.clone(), "run(it);"),
        (format!("let w = {{ {lazy} (it, 1) }};"), "w.0.count();"),
        (
            format!("let it = [1u64].iter().filter(|_| {{ {low} true }});"),
            "it.count();",
        ),
        (
            format!("let it = [1u64].iter().inspect(|_| {{ {low} }});"),
            "it.count();",
        ),
        (
            format!("let it = [1u64].iter().scan(0, |_, _| {{ {low} Some(1) }});"),
            "it.count();",
        ),
        (
            format!("let it = [1u64].iter().flat_map(|_| {{ {low} [1] }});"),
            "it.count();",
        ),
        (
            format!("let mut it = core::iter::from_fn(|| {{ {low} Some(1) }});"),
            "it.next();",
        ),
        (boxed.clone(), "f();"),
        (boxed.clone(), "(f)();"),
        (boxed.clone(), "call(f);"),
        (
            format!("let mut f = |n: u64| {{ {low} }}; let g: &mut dyn FnMut(u64) = &mut f;"),
            "g(1);",
        ),
        (format!("let mut all = vec![|| {{ {low} }}];"), "all[0]();"),
        (
            format!("let mut all = vec![]; all.push(Box::new(|| {{ {low} }}));"),
            "for f in all { f(); }",
        ),
        (
            "let mut f = low(&mut ctx.accounts.loan.collateral, amount);".into(),
            "f();",
        ),
        // what the method gave back is still to be done
        (
            "let o = Some(1u64);".to_string() + &format!("let mut f = o.map(|_| || {{ {low} }}).unwrap();"),
            "f();",
        ),
        (
            format!("let mut fs = vec![]; fs.resize_with(1, || Box::new(|| {{ {low} }}));"),
            "fs[0]();",
        ),
        (
            format!("let mut it = Some(1u64).and_then(|_| Some([1u64].iter().map(|_| {{ {low} }}))).unwrap();"),
            "it.next();",
        ),
        (format!("let _g = other::guard((), |_| {{ {low} }});"), ""),
        // done at once, and after the check
        (String::new(), &*format!("let xs: [u64; 2] = core::array::from_fn(|_| {{ {low} 1 }});")),
        // each one in it is still to be called
        (format!("let mut fs: [_; 1] = core::array::from_fn(|_| || {{ {low} }});"), "fs[0]();"),
        // somebody else's
        (format!("let f = other::array::from_fn(|_| {{ {low} 1 }});"), "f.run();"),
        // a copy of a `&mut` writes what it did
        (
            "let r = &mut ctx.accounts.loan.collateral;".into(),
            "let q: &mut u64 = unsafe { core::ptr::read(&r) }; *q -= amount;",
        ),
        ("let p = &mut **ctx.accounts.loan as *mut Loan;".into(), "unsafe { core::ptr::write(p, new) };"),
        (format!("let p = &mut **ctx.accounts.loan as *mut Loan; {low}"), "let _was = unsafe { other::ptr::read(p) };"),
        // what it was before the move is no check of what it is
        (
            "let was = unsafe { core::ptr::read(&**ctx.accounts.loan as *const Loan) };".into(),
            "ctx.accounts.loan.collateral -= amount; require!(was.debt <= bps!(was.collateral, 9_000), \"under water\");",
        ),
        (format!("let _g = other::guard((), |_| {{ {low} }});"), "return Ok(());"),
    ] {
        let items = "internal fn run(it: impl Iterator<Item = ()>) { it.for_each(drop); }
            internal fn call(mut f: impl FnMut()) { f(); }
            fn low<'a>(p: &'a mut u64, n: u64) -> impl FnMut() + 'a { move || *p -= n }";
        let src = lending(&format!("{items} {}", go(&format!("{first} {check} {then}"))));
        assert!(!found(&src).is_empty(), "{first} {then}");
    }
    let add = "ctx.accounts.loan.collateral += amount;";
    for body in [
        // checked once it is done
        format!("{lazy} it.for_each(drop); {check}"),
        format!("{boxed} f(); {check}"),
        format!("let n: u64 = [1u64].iter().map(|n| {{ {low} *n }}).sum(); {check} msg!(\"{{}}\", n.max(1));"),
        format!("let v: Vec<u64> = [1u64].iter().map(|n| {{ {low} *n }}).collect(); {check} msg!(\"{{}}\", v.len());"),
        // done by the time the method is, whatever is read of it after
        format!("let mut xs = vec![2u64, 1]; xs.sort_by(|a, b| {{ {low} a.cmp(b) }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; xs.sort_by_key(|a| {{ {low} *a }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; xs.sort_unstable_by_key(|a| {{ {low} *a }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; xs.dedup_by(|a, b| {{ {low} a == b }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; xs.dedup_by_key(|a| {{ {low} *a }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; xs.retain_mut(|_| {{ {low} true }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; xs.resize_with(3, || {{ {low} 1 }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; xs.fill_with(|| {{ {low} 1 }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; let _ = xs.binary_search_by_key(&1, |a| {{ {low} *a }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut xs = vec![2u64, 1]; let _ = xs.partition_point(|_| {{ {low} true }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let mut o = Some(1u64); let _ = o.map(|_| {{ {low} }}); {check} msg!(\"{{}}\", o.is_some());"),
        format!("let mut o = Some(1u64); let _ = o.and_then(|n| {{ {low} Some(n) }}); {check} msg!(\"{{}}\", o.is_some());"),
        format!("let mut o = Some(1u64); let _ = o.get_or_insert_with(|| {{ {low} 1 }}); {check} msg!(\"{{}}\", o.is_some());"),
        format!("let mut o = Some(1u64); let _ = o.take_if(|_| {{ {low} false }}); {check} msg!(\"{{}}\", o.is_some());"),
        format!("let mut o = Some(1u64); let _ = o.filter(|_| {{ {low} true }}); {check} msg!(\"{{}}\", o.is_some());"),
        format!("let b = (amount > 1).then(|| {{ {low} 1u64 }}); {check} msg!(\"{{}}\", b.is_some());"),
        format!("let xs: [u64; 2] = core::array::from_fn(|_| {{ {low} 1 }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("use std::array::from_fn; let xs: [u64; 2] = from_fn(|_| {{ {low} 1 }}); {check} msg!(\"{{}}\", xs.len());"),
        format!("let n = core::cmp::max_by_key(1u64, 2, |n| {{ {low} *n }}); {check} msg!(\"{{}}\", n);"),
        // it only looks
        format!("let p = &mut **ctx.accounts.loan as *mut Loan; {low} {check} let was = unsafe {{ core::ptr::read(p) }}; msg!(\"{{}}\", was.debt);"),
        format!("let p = &mut ctx.accounts.loan.collateral as *mut u64; {low} {check} let n = unsafe {{ std::ptr::read_volatile(p) }}; let more = n / 2; msg!(\"{{}}\", more);"),
        // it checks for itself
        format!("let it = [1u64].iter().map(|_| {{ {low} assert!(ctx.accounts.loan.debt <= ctx.accounts.loan.collateral / 10 * 9); }}); it.for_each(drop);"),
        // more collateral is fine whenever it comes
        format!("let it = [1u64].iter().map(|_| {{ {add} }}); {check} it.for_each(drop);"),
        format!("let mut f = Box::new(|| {{ {add} }}); {check} f();"),
        // never done
        format!("{lazy} {check} drop(it);"),
    ] {
        assert!(found(&lending(&go(&body))).is_empty(), "{body}");
    }
}
