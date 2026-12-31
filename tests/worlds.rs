//! Rust takes out what sits under a `#[cfg]` that is off. A check that may not be there is no check.

use tock::{transpile, Diag, Options};

fn diags(items: &str, body: &str) -> Vec<Diag> {
    let src = format!(
        "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
        program p {{
            account Loan {{ owner: Pubkey, collateral: u64, #[owed] debt: u64 }}
            accounts Withdraw {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer, }}
            accounts Go {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer, }}
            instruction fn withdraw(ctx, amount: u64) -> Result<()> {{
                set!(loan.collateral = get!(loan.collateral) - amount);
                require!(get!(loan.debt) <= get!(loan.collateral), \"under water\");
                Ok(())
            }}
            {items}
            instruction fn go(ctx, amount: u64, x: u64) -> Result<()> {{ {body} Ok(()) }}
        }}"
    );
    match transpile(&src, &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    }
    .into_iter()
    .filter(Diag::is_error)
    .collect()
}

fn codes(items: &str, body: &str) -> Vec<&'static str> {
    diags(items, body).iter().map(|d| d.code.unwrap_or("none")).collect()
}

const TAKE: &str = "set!(loan.collateral = get!(loan.collateral) - amount);";
const SAFE: &str = "require!(get!(loan.debt) <= get!(loan.collateral), \"under water\");";

#[test]
fn a_check_rust_may_take_out_is_no_check() {
    for cfg in [
        "#[cfg(any())]",
        "#[cfg(false)]",
        "#[cfg(test)]",
        "#[cfg(debug_assertions)]",
        "#[cfg(feature = \"strict\")]",
        "#[cfg(not(feature = \"fast\"))]",
        "#[cfg(not(target_os = \"solana\"))]",
        "#[cfg(all(target_os = \"solana\", feature = \"strict\"))]",
        "#[cfg_attr(all(), cfg(any()))]",
        "#[cfg_attr(feature = \"fast\", allow(unused), cfg(any()))]",
        "#[r#cfg(any())]",
        "#[allow(unused)] #[cfg(any())]",
    ] {
        assert_eq!(codes("", &format!("{TAKE} {cfg} {SAFE}")), ["SHI013"], "{cfg}");
        assert_eq!(
            codes("", &format!("{TAKE} {cfg} {{ {SAFE} }}")),
            ["SHI013"],
            "{cfg} on a block"
        );
        for bound in [
            "require!(x <= 255, \"big\");",
            "if x > 255 { return Ok(()); }",
            "let x = x & 255;",
            "let x = x.min(255);",
        ] {
            let body = format!("{cfg} {bound} let y = x << 56;");
            assert_eq!(codes("", &body), ["SHI012"], "{body}");
        }
        let inside = format!("if x > 255 {{ {cfg} return Ok(()); }} let y = x << 56;");
        assert_eq!(codes("", &inside), ["SHI012"], "{inside}");
    }
}

#[test]
fn a_check_that_is_always_there_counts() {
    for cfg in [
        "#[cfg(all())]",
        "#[cfg(true)]",
        "#[cfg(not(test))]",
        "#[cfg(not(any()))]",
        "#[cfg(target_os = \"solana\")]",
        "#[cfg(any(feature = \"strict\", not(feature = \"strict\")))]",
        "#[cfg_attr(any(), cfg(any()))]",
        "#[cfg_attr(feature = \"strict\", allow(unused))]",
        "#[allow(unused)]",
    ] {
        let none: [&str; 0] = [];
        assert_eq!(codes("", &format!("{TAKE} {cfg} {SAFE}")), none, "{cfg}");
        let body = format!("{cfg} require!(x <= 255, \"big\"); let y = x << 56;");
        assert_eq!(codes("", &body), none, "{body}");
    }
}

#[test]
fn each_program_is_read_by_itself() {
    let two = |a: &str, b: &str| format!("#[cfg(feature = \"a\")] {a} #[cfg(not(feature = \"a\"))] {b}");
    let none: [&str; 0] = [];
    // a check in each
    assert_eq!(codes("", &format!("{TAKE} {}", two(SAFE, SAFE))), none);
    assert_eq!(
        codes("", &format!("{TAKE} {}", two(SAFE, ""))),
        ["SHI013"],
        "one has none"
    );
    let y = "let z = y << 56;";
    assert_eq!(codes("", &(two("let y = x & 1;", "let y = 7u64;") + y)), none);
    assert_eq!(codes("", &(two("let y = x & 1;", "let y = x;") + y)), ["SHI012"]);
    assert_eq!(codes("", &(two("let y = x;", "let y = x & 1;") + y)), ["SHI012"]);
    // the move and its check are there together
    let body = format!("#[cfg(feature = \"a\")] {{ {TAKE} {SAFE} }}");
    assert_eq!(codes("", &body), none);
    let body = format!("#[cfg(feature = \"a\")] {TAKE} #[cfg(feature = \"a\")] {SAFE}");
    assert_eq!(codes("", &body), none);
    let body = format!("#[cfg(feature = \"a\")] {TAKE} #[cfg(feature = \"b\")] {SAFE}");
    let found = diags("", &body);
    assert_eq!(found.len(), 1);
    let help = found[0].help.as_deref().unwrap();
    assert!(
        help.contains("`feature = \"a\"` is on and `feature = \"b\"` is off"),
        "{help}"
    );
}

#[test]
fn items_fields_and_arms_can_be_off_too() {
    let y = "let z = (small(x) as u64) << 56;";
    let two = |a: &str, b: &str| format!("#[cfg(feature = \"a\")] {a} #[cfg(not(feature = \"a\"))] {b}");
    let none: [&str; 0] = [];
    for (items, body, want) in [
        (two("internal fn small(x: u64) -> u8 { 1 }", "internal fn small(x: u64) -> u8 { 2 }"), y.to_string(), 0),
        (two("internal fn small(x: u64) -> u8 { 1 }", "internal fn small(x: u64) -> u64 { x }"), y.to_string(), 1),
        (two("internal fn small(x: u64) -> u64 { x }", "internal fn small(x: u64) -> u8 { 1 }"), y.to_string(), 1),
        (two("type W = u8;", "type W = u64;"), "let w: W = make(); let z = (w as u64) << 56;".into(), 1),
        (two("type W = u64;", "type W = u8;"), "let w: W = make(); let z = (w as u64) << 56;".into(), 1),
        (two("const M: u64 = 255;", "const M: u64 = u64::MAX;"), "let z = x.min(M) << 56;".into(), 1),
        (two("const M: u64 = 255;", "const M: u64 = 3;"), "let z = x.min(M) << 56;".into(), 0),
        (format!("struct S {{ {} }}", two("v: u8,", "v: u64,")), "let s: S = make(); let z = (s.v as u64) << 56;".into(), 1),
        ("mod m { #[cfg(any())] pub fn small() -> u8 { 1 } #[cfg(all())] pub fn small() -> u64 { 1 } }".into(), "let z = (m::small() as u64) << 56;".into(), 1),
        ("struct S { v: u64 } impl S { #[cfg(any())] fn v(&self) -> u8 { 1 } #[cfg(all())] fn v(&self) -> u64 { self.v } }".into(), "let s: S = make(); let z = (s.v() as u64) << 56;".into(), 1),
    ] {
        assert_eq!(codes(&items, &body), &["SHI012"; 1][..want], "{items} {body}");
    }
    let helper = |cfg: &str| {
        format!(
            "internal fn check(l: &Loan) -> Result<()> {{ {cfg} require!(l.debt <= l.collateral, \"no\"); Ok(()) }}"
        )
    };
    let body = format!("{TAKE} check(&ctx.accounts.loan)?;");
    assert_eq!(codes(&helper(""), &body), none);
    assert_eq!(codes(&helper("#[cfg(any())]"), &body), ["SHI013"]);
    let off = two(&helper(""), "internal fn check(l: &Loan) -> Result<()> { Ok(()) }");
    assert_eq!(codes(&off, &body), ["SHI013"]);
    let arm = |cfg: &str| {
        format!("{TAKE} match get!(loan.debt) <= get!(loan.collateral) {{ {cfg} false => fail!(\"no\"), _ => {{}} }}")
    };
    assert_eq!(codes("", &arm("")), none);
    assert_eq!(codes("", &arm("#[cfg(any())]")), ["SHI013"]);
}

#[test]
fn a_cfg_tock_cannot_follow_is_refused() {
    for body in [
        "let y = pick(1, #[cfg(any())] 2);",
        "let y = [#[cfg(any())] 1, 2];",
        "cfg_if! { if #[cfg(any())] { log!(\"a\"); } }",
        "{ #![cfg(any())] log!(\"a\"); }",
    ] {
        let found = diags("", body);
        assert!(
            !found.is_empty() && found[0].msg.contains("can't follow a `#[cfg]`"),
            "{body} {found:?}"
        );
    }
    let many: String = (0..9)
        .map(|i| format!("#[cfg(feature = \"f{i}\")] log!(\"a\");"))
        .collect();
    let found = diags("", &many);
    assert_eq!(found.len(), 1);
    assert!(found[0].msg.contains("9 settings"), "{found:?}");
}

#[test]
fn a_check_inside_a_macro_that_may_leave_it_out_is_no_check() {
    for body in [
        format!("cfg_select! {{ any() => {{ {SAFE} }} _ => {{}} }}"),
        "debug_assert!(get!(loan.debt) <= get!(loan.collateral));".into(),
        format!("if cfg!(debug_assertions) {{ {SAFE} }}"),
        format!("if core::cfg!(any()) {{ {SAFE} }}"),
        format!("if !cfg!(feature = \"strict\") {{ return Ok(()); }} {SAFE}"),
        format!("let strict = cfg!(feature = \"strict\"); if strict {{ {SAFE} }}"),
        "require!(cfg!(feature = \"fast\") || get!(loan.debt) <= get!(loan.collateral), \"no\");".into(),
    ] {
        assert_eq!(codes("", &format!("{TAKE} {body}")), ["SHI013"], "{body}");
    }
    let none: [&str; 0] = [];
    for body in [
        format!("if cfg!(feature = \"loud\") {{ log!(\"a\"); }} {SAFE}"),
        format!("if cfg!(target_os = \"solana\") {{ {SAFE} }}"),
        format!("if cfg!(feature = \"a\") {{ {SAFE} }} else {{ {SAFE} }}"),
    ] {
        assert_eq!(codes("", &format!("{TAKE} {body}")), none, "{body}");
    }
    for bound in [
        "debug_assert!(x <= 255);",
        "cfg_select! { any() => { require!(x <= 255, \"big\"); } _ => {} }",
        "if cfg!(debug_assertions) { require!(x <= 255, \"big\"); }",
    ] {
        assert_eq!(codes("", &format!("{bound} let y = x << 56;")), ["SHI012"], "{bound}");
    }
}

#[test]
fn an_account_a_cfg_picks_between_is_refused() {
    let safe = "#[account(mut, has_one = owner)] loan: Account<Loan>,";
    let weak = "#[account(mut)] loan: Account<Loan>,";
    let one = |inside: &str| format!("accounts Other {{ {inside} owner: Signer, }}");
    let two = |a: &str, b: &str| format!("#[cfg(feature = \"a\")] {a} #[cfg(not(feature = \"a\"))] {b}");
    let none: [&str; 0] = [];
    assert_eq!(codes(&one(safe), ""), none);
    for items in [
        one(&two(safe, weak)),
        one(&two(weak, safe)),
        one(&format!("#[cfg(any())] {safe} {weak}")),
        two(&one(safe), &one(weak)),
        two("account Note { n: u64 }", "account Note { n: u8 }"),
    ] {
        let found = diags(&items, "");
        assert!(
            found.iter().any(|d| d.msg.contains("is written twice")),
            "{items} {found:?}"
        );
    }
}
