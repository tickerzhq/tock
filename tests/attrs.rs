//! An attribute macro gives back any code it likes, after tock has read what it sat on. So tock takes only the attributes that
//! leave the code as it is.

use tock::{transpile, Diag, Options};

fn refused(items: &str, body: &str) -> Vec<String> {
    let src = format!(
        "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
        {items}
        program p {{
            account Loan {{ owner: Pubkey, collateral: u64, #[owed] debt: u64 }}
            accounts Go {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer, }}
            instruction fn go(ctx, amount: u64) -> Result<()> {{ {body} log!(\"a\"); Ok(()) }}
        }}"
    );
    match transpile(&src, &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    }
    .into_iter()
    .filter(Diag::is_error)
    .map(|d| d.msg)
    .collect()
}

#[test]
fn an_attribute_that_may_write_the_code_over_is_refused() {
    for (items, name) in [
        (
            "#[evil] internal fn take(l: &mut Loan) -> Result<()> { Ok(()) }",
            "evil",
        ),
        ("#[evil::twin(now)] fn take() {}", "evil::twin"),
        ("#[inline] #[evil] pub(crate) fn take() {}", "evil"),
        ("#[cfg_attr(feature = \"x\", inline, evil)] fn take() {}", "evil"),
        (
            "#[cfg_attr(not(feature = \"x\"), cfg_attr(all(), evil))] fn take() {}",
            "evil",
        ),
        ("#[evil] impl Loan { fn take(&mut self) {} }", "evil"),
        ("impl Loan { #[evil] fn take(&mut self) {} }", "evil"),
        ("impl<T> Loan for T { #[evil] const A: u8 = 1; }", "evil"),
        ("trait Take { #[evil] fn take(&mut self) {} }", "evil"),
        ("#[evil] mod m { pub fn take() {} }", "evil"),
        (
            "mod m { mod n { #[evil] pub unsafe extern \"C\" fn take() {} } }",
            "evil",
        ),
        ("#[evil] struct Loans { a: u8 }", "evil"),
        ("#[evil] account Loans { a: u8 }", "evil"),
        ("#[evil] accounts Loans { a: Signer }", "evil"),
        ("#[serde] struct Loans { a: u8 }", "serde"),
        ("fn f() { #[evil] fn take() {} }", "evil"),
        ("#[evil] thread_local! { }", "evil"),
        ("#[evil] helper::make! { }", "evil"),
        ("macro_rules! m { () => { #[evil] fn take() {} } }", "evil"),
        ("macro_rules! m { ($v:vis) => { #[evil] $v fn take() {} } }", "evil"),
        ("macro_rules! m { ($a:ident) => { #[$a] fn take() {} } }", "$a"),
        ("macro_rules! m { ($a:meta) => { #[$a] fn take() {} } }", "$a"),
        (
            "macro_rules! m { ($a:ident $(#[$b:meta])*) => { #[$a] $(#[$b])* fn take() {} } }",
            "$a",
        ),
        (
            "macro_rules! m { ($(#[$a:meta])* $n:ident: $b:block) => { $(#[$a])* fn $n() $b } } m!(#[evil] take: {});",
            "evil",
        ),
        ("#[cfg(test)] fn a() {} #[evil] fn take() {}", "evil"),
        ("#[cfg(test)] use a::b; #[evil] fn take() {}", "evil"),
        ("use evil::account;", "account"),
        ("use evil::twin as program;", "program"),
        (
            "use evil::{a, access_control}; #[access_control(a())] fn take() {}",
            "access_control",
        ),
        ("use super::m::event;", "event"),
        // a crate or a module may be called `clippy`
        (
            "mod clippy { pub use evil::msrv; } #[clippy::msrv] fn take() {}",
            "clippy::msrv",
        ),
        ("mod m { use evil::*; #[account] fn take() {} }", "account"),
        ("mod m { use super::w::*; #[event] pub fn take() {} }", "event"),
        (
            "mod m { use a::{b, evil::*}; mod n { #[event] pub fn take() {} } }",
            "event",
        ),
        ("fn f() { use evil::*; #[account] fn take() {} }", "account"),
        (
            "#[macro_use] extern crate evil; mod m { #[account] fn take() {} }",
            "account",
        ),
        ("use evil::*; #[derive(Clone)] #[serde(a)] struct A { a: u8 }", "serde"),
    ] {
        let found = refused(items, "");
        let says = format!("tock can't tell what `#[{name}]` does to the code under it.");
        assert!(found.contains(&says), "{items}\n{found:?}");
    }
    assert!(refused("", "#[evil] fn take() {}")[0].contains("`#[evil]`"));
}

#[test]
fn an_attribute_that_leaves_the_code_as_it_is_is_fine() {
    for items in [
        "#[inline(always)] #[must_use = \"it\"] #[allow(dead_code, clippy::all)] #[doc = \"a\"] fn take() -> u8 { 1 }",
        "#[cfg_attr(feature = \"x\", inline(never), cold)] #[track_caller] fn take() {}",
        "mod m { use super::*; use anchor_lang::prelude::*; use crate::*; #[account] #[derive(InitSpace)] pub struct A { a: u8 } }",
        "use helper::*; mod m { use super::*; #[event] pub struct A { a: u8 } }",
        "fn f() { use Side::*; }",
        "/// A note.\n#[derive(Clone, Copy, AnchorSerialize, AnchorDeserialize)] #[repr(u8)] pub enum Side { #[default] Buy = 1, Sell }",
        "#[derive(Clone, Serialize)] #[serde(rename_all = \"camelCase\")] struct A { #[serde(skip)] a: u8, #[arg(long)] pub(crate) event: u8 }",
        "#[derive(Clone)] struct A(#[note] u8, #[note] pub u8);",
        "#[cfg(test)] mod tests { #[tokio::test] async fn a() {} #[rstest] fn b() {} }",
        "#[cfg(test)] #[evil] fn a() {}",
        "#[cfg_attr(test, evil)] fn a() {}",
        "macro_rules! m { ($(#[$a:meta])* $n:ident) => { $(#[$a])* pub fn $n() {} } } m!(#[inline] take);",
        "use solana_program::program; use anchor_lang::prelude::account; use spl_token::instruction;",
        "#[access_control(ok())] fn take() {}",
        "#[constant] pub const SEED: &[u8] = b\"a\";",
        "#[macro_export] macro_rules! m { () => {} }",
        "extern \"C\" { #[link_name = \"a\"] fn b(); }",
    ] {
        let found = refused(items, "");
        assert!(!found.iter().any(|m| m.contains("can't tell what `#[")), "{items}\n{found:?}");
    }
    assert!(!refused(
        "",
        "#[allow(unused)] let a = 1; match a { #[allow(unused)] 1 => {} _ => {} }"
    )
    .iter()
    .any(|m| m.contains("can't tell what `#[")));
}
