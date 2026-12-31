//! A `static` that can be written is refused: a Solana program has nowhere to keep one, and a number the caller chose
//! would come back out of it as the program's own.

use tock::{transpile, Options};

const ID: &str = r#"declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");"#;

/// What is wrong with a lending program that has `items` in it, and `body` in an instruction with a number `amount`.
fn wrong(items: &str, body: &str) -> Vec<String> {
    let accounts = |name: &str| {
        format!(
            "accounts {name} {{ #[account(mut, has_one = owner)] loan: Account<Loan>,
                #[account(mut, seeds = [b\"market\"], bump)] market: Account<Market>, owner: Signer }}\n"
        )
    };
    let src = format!(
        "{ID}
        program p {{
            account Market {{ reserves: u64 }}
            account Loan {{ owner: Pubkey, collateral: u64, debt: u64 }}
            {} {}
            instruction fn withdraw(ctx, amount: u64) -> Result<()> {{
                set!(loan.collateral = get!(loan.collateral) - amount);
                require!(get!(loan.debt) <= bps!(get!(loan.collateral), 9_000), \"under water\");
                Ok(())
            }}
            {items}
            instruction fn give(ctx, amount: u64) -> Result<()> {{ {body} Ok(()) }}
        }}",
        accounts("Withdraw"),
        accounts("Give"),
    );
    let diags = match transpile(&src, &Options::default()) {
        Ok(out) => out.diags,
        Err(diags) => diags,
    };
    diags.iter().filter(|d| d.is_error()).map(|d| d.msg.clone()).collect()
}

/// Euler's loss, with the caller's number put down and picked up again on the way.
fn through(put: &str, get: &str) -> String {
    format!(
        "{put} let n = {get};
        ctx.accounts.loan.collateral -= n; ctx.accounts.market.reserves += n;"
    )
}

#[test]
fn a_number_cannot_go_through_a_static() {
    let store = |name: &str| {
        through(
            &format!("{name}.store(amount, Ordering::Relaxed);"),
            &format!("{name}.load(Ordering::Relaxed)"),
        )
    };
    let lock = through("*S.lock().unwrap() = amount;", "*S.lock().unwrap()");
    let cases = [
        (
            "static mut S: u64 = 0;",
            through("unsafe { S = amount; }", "unsafe { S }"),
        ),
        (
            "mod keep { pub static mut S: u64 = 0; }",
            through("unsafe { keep::S = amount; }", "unsafe { keep::S }"),
        ),
        (
            "",
            through("static mut S: u64 = 0; unsafe { S = amount; }", "unsafe { S }"),
        ),
        (
            "static S: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);",
            store("S"),
        ),
        (
            "static S: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];",
            store("S[0]"),
        ),
        ("static S: (u8, AtomicU64) = (0, AtomicU64::new(0));", store("S.1")),
        (
            "struct Slot { n: AtomicU64 } static S: Slot = Slot { n: AtomicU64::new(0) };",
            store("S.n"),
        ),
        (
            "struct A { b: [B; 1] } struct B(AtomicU64); static S: A = A { b: [B(AtomicU64::new(0))] };",
            store("S.b[0].0"),
        ),
        (
            "use core::sync::atomic::AtomicU64 as Slot; static S: Slot = Slot::new(0);",
            store("S"),
        ),
        (
            "type Slot = std::sync::Mutex<u64>; static S: Slot = Slot::new(0);",
            lock.clone(),
        ),
        ("lazy_static! { static ref S: Mutex<u64> = Mutex::new(0); }", lock),
        (
            "thread_local! { static S: Cell<u64> = Cell::new(0); }",
            through("S.set(amount);", "S.get()"),
        ),
        (
            "static S: OnceCell<u64> = OnceCell::new();",
            through("", "*S.get_or_init(|| amount)"),
        ),
        (
            "macro_rules! keep { ($n:ident) => { static mut $n: u64 = 0; } } keep!(S);",
            through("unsafe { S = amount; }", "unsafe { S }"),
        ),
        // what another crate's type does, or one a macro is given, can't be seen
        (
            "static S: other::Slot = other::Slot::new();",
            through("S.put(amount);", "S.get()"),
        ),
        (
            "static S: &[other::Slot] = &[];",
            through("S[0].put(amount);", "S[0].get()"),
        ),
        (
            "macro_rules! keep { ($n:ident, $t:ty) => { static $n: $t = <$t>::new(0); } } keep!(S, AtomicU64);",
            store("S"),
        ),
    ];
    for (items, body) in &cases {
        let found = wrong(items, body);
        assert!(
            found.iter().any(|m| m.contains("can be written")),
            "{items}\n{body}\n{found:?}"
        );
    }
    assert_eq!(cases.len(), 17);
}

#[test]
fn one_that_never_changes_is_fine() {
    for items in [
        "static FEE: u64 = 30;",
        "static SEED: &[u8] = b\"market\";",
        "static SEEDS: [&[u8]; 2] = [b\"a\", b\"b\"];",
        "static ADMIN: Pubkey = Pubkey::new_from_array([0; 32]);",
        "static HALF: fn(u64) -> u64 = |n| n / 2;",
        "static NAME: &'static str = \"x\";",
        "static MOST: Option<u64> = None;",
        "static SPAN: core::ops::Range<u64> = 0..4;",
        "const N: usize = 2; static WIDE: [u32; N] = [1, 2];",
        "struct Tier { from: u64, kind: Kind } enum Kind { Low, High }
         static TIERS: [Tier; 1] = [Tier { from: 0, kind: Kind::Low }];",
        "macro_rules! seed { ($n:ident) => { static $n: &[u8] = b\"x\"; } } seed!(A);",
        "internal fn long(x: &'static str) -> usize { x.len() }",
    ] {
        assert_eq!(wrong(items, ""), Vec::<String>::new(), "{items}");
    }
}

/// `SHI012` doesn't take what one starts as for what it is, either.
#[test]
fn a_shift_of_one_is_refused_twice() {
    let found = wrong(
        "static mut M: u64 = 3; internal fn p() -> u64 { unsafe { M << 62 } }",
        "",
    );
    assert!(found[0].contains("`M` can be written"), "{found:?}");
    assert!(found[1].contains("can drop the top bits"), "{found:?}");
    assert_eq!(found.len(), 2, "{found:?}");
}
