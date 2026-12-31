//! A name in capitals is not always a constant, and a constant is not always in capitals. The caller picks what
//! `#[instruction(WHO: Pubkey)]` is, and `const off: bool = false` in a `match` is compared with.

use tock::{transpile, Diag, Options};

const LENDING: &str = "
    const ADMIN: Pubkey = pubkey!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
    account Loan { owner: Pubkey, collateral: u64, debt: u64 }
    account Config { admin: Pubkey }
    accounts Withdraw { #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer }
    instruction fn withdraw(ctx, amount: u64) -> Result<()> {
        set!(loan.collateral = get!(loan.collateral) - amount);
        require!(get!(loan.debt) <= get!(loan.collateral), \"no\");
        Ok(())
    }";

/// Whether SHI013 refuses `go`.
fn refused(go: &str) -> bool {
    let src = format!("declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\"); program p {{ {LENDING} {go} }}");
    let diags = match transpile(&src, &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    };
    let errors: Vec<_> = diags.into_iter().filter(Diag::is_error).collect();
    // SHI003 is about an account nobody checks, which some of these have on purpose
    let own = |d: &Diag| matches!(d.code, Some("SHI013" | "SHI003"));
    assert!(
        errors.iter().all(own),
        "{go}: {:?}",
        errors.iter().map(|d| &d.msg).collect::<Vec<_>>()
    );
    errors.iter().any(|d| d.code == Some("SHI013"))
}

/// Each line of `constants.txt` is an instruction that lowers a loan's collateral. `CHECK` is the check it needs.
#[test]
fn what_a_name_looks_like_decides_nothing() {
    let wrong: Vec<_> = (include_str!("fixtures/constants.txt").lines())
        .filter(|line| {
            let part: Vec<&str> = line.split('|').collect();
            let go = match part[1..] {
                ["body", items, args, body] => format!(
                    "{items} accounts Go {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer }}
                     instruction fn go(ctx, {args}) -> Result<()> {{ let loan = &mut ctx.accounts.loan; {} Ok(()) }}",
                    body.replace("CHECK", "require!(loan.debt <= loan.collateral, \"no\");")
                ),
                ["seed", instruction, config, admin, arg] => format!(
                    "{instruction} accounts Go {{ #[account(mut, public)] loan: Account<Loan>, {config}, {admin} admin: Signer }}
                     instruction fn go(ctx, {arg}: Pubkey, amount: u64) -> Result<()> {{
                         ctx.accounts.loan.collateral -= amount;
                         Ok(())
                     }}"
                ),
                _ => panic!("{line}"),
            };
            refused(&go) != (part[0] == "refused")
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
