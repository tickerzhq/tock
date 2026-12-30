//! An account's type is the same type however it is written, and so are the checks on it.
use tock::{transpile, Options};

const ID: &str = "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");";

/// Every way to write an account of `Data`: the type, and what the program declares for it.
const WAYS: [(&str, &str); 23] = [
    ("Account<Data>", ""),
    ("Account<'info, Data>", ""),
    ("Box<Account<Data>>", ""),
    ("Box<Account<'info, Data>>", ""),
    ("Option<Account<'info, Data>>", ""),
    ("(Account<'info, Data>)", ""),
    ("r#Account<Data>", ""),
    ("anchor_lang::prelude::Account<'info, Data>", ""),
    ("::anchor_lang::accounts::account::Account<Data>", ""),
    ("Account<self::Data>", ""),
    ("Account<'info, crate::Data>", ""),
    ("InterfaceAccount<Data>", ""),
    ("InterfaceAccount<'info, Data>", ""),
    ("AccountLoader<Data>", ""),
    ("AccountLoader<'info, Data>", ""),
    ("LazyAccount<'info, Data>", ""),
    ("Migration<'info, Old, Data>", "account Old { x: u64 }"),
    ("Account<Same>", "type Same = Data;"),
    ("Account<Same>", "use self::Data as Same;"),
    ("Same<'info>", "type Same<'info> = Account<'info, Data>;"),
    ("Same<'info, Data>", "type Same<'info, T> = Account<'info, T>;"),
    (
        "Same<Data>",
        "use anchor_lang::prelude::{Signer as S, Account as Same};",
    ),
    (
        "deep::Same<'info>",
        "mod deep { use super::*; pub type Same<'info> = Account<'info, Data>; }",
    ),
];

fn codes(src: &str) -> Vec<String> {
    let all = match transpile(src, &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    };
    let errors = all.into_iter().filter(|d| d.is_error());
    errors.map(|d| d.code.map_or(d.msg, |c| c.to_string())).collect()
}

/// A loan one instruction checks and another lowers.
fn loan(ty: &str, more: &str, checked: bool) -> String {
    let check = if checked {
        "require!(get!(loan.debt) <= get!(loan.collateral), \"under water\");"
    } else {
        ""
    };
    format!(
        "{ID}
        program p {{
            {more}
            account Data {{ owner: Pubkey, collateral: u64, #[owed] debt: u64 }}
            accounts Lower {{ #[account(mut, has_one = owner)] loan: {ty}, owner: Signer }}
            accounts Donate {{ #[account(mut, has_one = owner)] loan: {ty}, owner: Signer }}
            instruction fn lower(ctx, x: u64) -> Result<()> {{
                set!(loan.collateral = get!(loan.collateral) - x);
                require!(get!(loan.debt) <= get!(loan.collateral), \"under water\");
                Ok(())
            }}
            instruction fn donate(ctx, x: u64) -> Result<()> {{
                set!(loan.collateral = get!(loan.collateral) - x);
                {check}
                Ok(())
            }}
        }}"
    )
}

/// An account that stores who owns it, written by whoever signs.
fn vault(ty: &str, more: &str, owner: &str, has_one: bool) -> String {
    let tied = if has_one { ", has_one = owner" } else { "" };
    format!(
        "{ID}
        program p {{
            {more}
            account Data {{ owner: {owner}, amount: u64 }}
            accounts Take {{ #[account(mut{tied})] vault: {ty}, owner: Signer }}
            instruction fn take(ctx, x: u64) -> Result<()> {{ set!(vault.amount = x); Ok(()) }}
        }}"
    )
}

#[test]
fn an_account_is_checked_however_its_type_is_written() {
    for (ty, more) in WAYS {
        assert_eq!(codes(&loan(ty, more, false)), ["SHI013"], "{ty} {more}");
        assert_eq!(codes(&vault(ty, more, "Pubkey", false)), ["SHI001"], "{ty} {more}");
    }
}

#[test]
fn a_safe_program_compiles_however_its_types_are_written() {
    for (ty, more) in WAYS {
        assert!(
            codes(&loan(ty, more, true)).is_empty(),
            "{ty} {more}: {:?}",
            codes(&loan(ty, more, true))
        );
        let safe = codes(&vault(ty, more, "Pubkey", true));
        assert!(safe.is_empty(), "{ty} {more}: {safe:?}");
    }
}

#[test]
fn an_owner_is_an_owner_however_its_type_is_written() {
    for (owner, more) in [
        ("anchor_lang::prelude::Pubkey", ""),
        ("Address", ""),
        ("(Pubkey)", ""),
        ("Option<Pubkey>", ""),
        ("Key", "type Key = Pubkey;"),
        ("Key", "use anchor_lang::prelude::Pubkey as Key;"),
    ] {
        assert_eq!(
            codes(&vault("Account<Data>", more, owner, false)),
            ["SHI001"],
            "{owner} {more}"
        );
    }
}

#[test]
fn an_unchecked_account_is_one_by_any_name() {
    for (ty, more, code) in [
        ("UncheckedAccount", "", "SHI003"),
        ("(UncheckedAccount<'info>)", "", "SHI003"),
        ("Any<'info>", "type Any<'info> = UncheckedAccount<'info>;", "SHI003"),
        ("Any<'info>", "use anchor_lang::prelude::AccountInfo as Any;", "SHI003"),
        ("Any<'info>", "type Any<'info> = Program<'info>;", "SHI004"),
    ] {
        let src = vault("Account<Data>", more, "Pubkey", true)
            .replace("owner: Signer }", &format!("owner: Signer, any: {ty} }}"));
        assert_eq!(codes(&src), [code], "{ty} {more}");
    }
}

#[test]
fn accounts_written_as_plain_rust_are_read() {
    let data = |src: String| {
        src.replace("account Data", "#[account] pub struct Data")
            .replace("#[owed]", "")
    };
    let list = |src: String| {
        let src = src.replace("accounts Take {", "#[derive(Accounts)] pub struct Take<'info> {");
        src.replace(
            "accounts Donate {",
            "#[derive(Clone, Accounts)] pub(crate) struct Donate<'info> {",
        )
        .replace("owner: Signer }", "pub owner: Signer<'info> }")
    };
    let ty = "Account<'info, Data>";
    for change in [&data as &dyn Fn(String) -> String, &list, &|s| list(data(s))] {
        assert_eq!(codes(&change(loan(ty, "", false))), ["SHI013"]);
        assert_eq!(codes(&change(vault(ty, "", "Pubkey", false))), ["SHI001"]);
        assert!(codes(&change(loan(ty, "", true))).is_empty());
        assert!(codes(&change(vault(ty, "", "Pubkey", true))).is_empty());
    }
}

#[test]
fn a_context_names_its_accounts_however_it_is_written() {
    for (ctx, more) in [
        ("Context<Donate>", ""),
        ("Context<'_, '_, '_, 'info, Donate<'info>>", ""),
        ("anchor_lang::context::Context<self::Donate>", ""),
        ("Ctx<'_>", "type Ctx<'a> = Context<'a, Donate<'a>>;"),
    ] {
        let with =
            |checked| loan("Account<Data>", more, checked).replace("fn donate(ctx,", &format!("fn donate(ctx: {ctx},"));
        assert_eq!(codes(&with(false)), ["SHI013"], "{ctx}");
        assert!(codes(&with(true)).is_empty(), "{ctx}: {:?}", codes(&with(true)));
    }
}

#[test]
fn what_tock_cannot_read_is_refused() {
    let says = |src: &str, words: &str| {
        let all = codes(src);
        assert!(all.iter().any(|m| m.contains(words)), "{words}: {all:?}\n{src}");
    };
    // two types of one name
    says(
        &vault("Account<Data>", "mod a { pub type Data = u64; }", "Pubkey", true),
        "more than one type",
    );
    // a list inside a list
    let nested = vault("Account<Data>", "", "Pubkey", true)
        .replace(
            "instruction fn take(ctx,",
            "accounts Outer { inner: Take<'info>, owner: Signer } entry fn outer(ctx,",
        )
        .replace("set!(vault.amount = x)", "ctx.accounts.inner.vault.amount = x");
    says(&nested, "a list of accounts inside another");
    // a list in a module, which tock doesn't read
    let deep = vault("Account<Data>", "", "Pubkey", true)
        .replace(
            "accounts Take {",
            "mod m { #[derive(Accounts)] pub struct Take<'info> {",
        )
        .replace("owner: Signer }", "owner: Signer<'info> } } use m::Take;");
    says(&deep, "has no `accounts Take`");
    for (more, mark) in [
        ("", "#[program] pub mod q"),
        ("", "#[anchor_lang::program] #[allow(dead_code)] mod q"),
        ("use anchor_lang::program as run;", "#[run] mod q"),
        ("", "mod deep { #[program] pub mod q { } } mod r"),
    ] {
        says(
            &format!("{ID} {more} {mark} {{ pub fn go() {{}} }}"),
            "written as plain Rust",
        );
    }
}

#[test]
fn everyday_types_are_left_alone() {
    let more = "use anchor_spl::token_interface::{Mint as M, TokenAccount};
        mod a { pub struct Info { pub x: u64 } pub type Out = u64; }
        mod b { pub struct Info { pub y: u64 } pub type Out = u8; }";
    let src = vault("Account<Data>", more, "Pubkey", true).replace(
        "owner: Signer }",
        "owner: Signer, m: InterfaceAccount<M>, t: Box<InterfaceAccount<'info, TokenAccount>>, k: Sysvar<Clock>,
         c: Interface<anchor_spl::token_interface::TokenInterface> }",
    );
    assert!(codes(&src).is_empty(), "{:?}", codes(&src));
}
