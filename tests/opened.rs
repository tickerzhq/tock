//! An account the code opens itself is an account like the ones in the instruction's list.
use tock::{transpile, Options};

fn codes(body: &str, more: &str) -> Vec<String> {
    let src = format!(
        "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
        program p {{
            {more}
            account Loan {{ owner: Pubkey, collateral: u64, debt: u64 }}
            accounts Lower {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer }}
            accounts Donate {{ #[account(mut, has_one = owner)] loan: Account<Loan>, owner: Signer }}
            instruction fn lower(ctx, x: u64) -> Result<()> {{
                set!(loan.collateral = get!(loan.collateral) - x);
                require!(get!(loan.debt) <= get!(loan.collateral), \"under water\");
                Ok(())
            }}
            instruction fn donate(ctx, x: u64) -> Result<()> {{ {body} Ok(()) }}
        }}"
    );
    let all = match transpile(&src, &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    };
    let errors = all.into_iter().filter(|d| d.is_error());
    errors.map(|d| d.code.map_or(d.msg, |c| c.to_string())).collect()
}

#[test]
fn an_account_opened_in_the_code_keeps_its_limit() {
    for (body, more) in [
        ("let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x; l.exit(&crate::ID)?;", ""),
        ("let info = ctx.accounts.loan.to_account_info(); let mut l = Loan::try_deserialize(&mut &info.data.borrow()[..])?; l.collateral -= x; l.try_serialize(&mut *info.data.borrow_mut())?;", ""),
        ("let mut l: Account<Loan> = Account::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x;", ""),
        ("let mut l: Box<Account<Loan>> = Box::new(Account::try_from(&ctx.remaining_accounts[0])?); l.collateral -= x;", ""),
        ("let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0]).unwrap(); l.collateral -= x;", ""),
        ("for i in ctx.remaining_accounts.iter() { let mut l = Account::<Loan>::try_from(i)?; l.collateral -= x; l.exit(&crate::ID)?; }", ""),
        ("let mut l = Acc::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x;", "type Acc<'a> = Account<'a, Loan>;"),
        ("let l = AccountLoader::<Loan>::try_from(&ctx.remaining_accounts[0])?; let mut l = l.load_mut()?; l.collateral -= x;", ""),
        ("let mut l = open(&ctx.remaining_accounts[0])?; l.collateral -= x;", "fn open<'a>(i: &'a AccountInfo<'a>) -> Result<Account<'a, Loan>> { Ok(Account::try_from(i)?) }"),
        ("low(&mut Account::<Loan>::try_from(&ctx.remaining_accounts[0])?, x);", "fn low(l: &mut Loan, x: u64) { l.collateral -= x; }"),
        ("let mut l = Account::try_from(&ctx.remaining_accounts[0])?; low(&mut l, x);", "fn low(l: &mut Account<Loan>, x: u64) { l.collateral -= x; }"),
        ("let mut d = ctx.accounts.loan.to_account_info().data.borrow_mut(); let l: &mut Loan = bytemuck::from_bytes_mut(&mut d[8..]); l.collateral -= x;", ""),
        ("let l = bytemuck::from_bytes_mut::<Loan>(&mut d[8..]); l.collateral -= x;", ""),
        ("let mut l = ctx.remaining_accounts[0].deserialize_data::<Loan>()?; l.collateral -= x;", ""),
        ("let mut l: Loan = ctx.remaining_accounts[0].deserialize_data()?; l.collateral -= x;", ""),
        ("let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x; require!(get!(loan.debt) <= get!(loan.collateral), \"x\");", ""),
        ("let mut loan = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; loan.collateral -= x; require!(ctx.accounts.loan.debt <= ctx.accounts.loan.collateral, \"x\");", ""),
        ("{ let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x; } { let l = Account::<Loan>::try_from(&ctx.remaining_accounts[1])?; require!(l.debt <= l.collateral, \"x\"); }", ""),
        ("if let Ok(mut l) = Account::<Loan>::try_from(&ctx.remaining_accounts[0]) { l.collateral -= x; }", ""),
        ("let mut all: Vec<Account<Loan>> = ctx.remaining_accounts.iter().map(|i| Account::<Loan>::try_from(i).unwrap()).collect(); for l in all.iter_mut() { l.collateral -= x; }", ""),
        ("let mut l = <Account<Loan>>::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x;", ""),
        ("let mut l = <Loan as AccountDeserialize>::try_deserialize(&mut &d[..])?; l.collateral -= x;", ""),
        ("let mut l = self::Loan::try_deserialize(&mut &d[..])?; l.collateral -= x;", ""),
    ] {
        let found = codes(body, more);
        assert!(!found.is_empty() && found.iter().all(|c| c == "SHI013"), "{body} {more}\n{found:?}");
    }
}

#[test]
fn an_opened_account_that_is_checked_or_only_read_is_fine() {
    for (body, more) in [
        ("let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x; require!(l.debt <= l.collateral, \"x\"); l.exit(&crate::ID)?;", ""),
        ("for i in ctx.remaining_accounts.iter() { let mut l = Account::<Loan>::try_from(i)?; l.collateral -= x; require!(l.debt <= l.collateral, \"x\"); l.exit(&crate::ID)?; }", ""),
        ("let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; l.collateral -= x; fine(&l)?;", "fn fine(l: &Loan) -> Result<()> { require!(l.debt <= l.collateral, \"x\"); Ok(()) }"),
        ("let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; msg!(\"{}\", l.collateral);", ""),
        ("let l = Loan::try_deserialize(&mut &ctx.remaining_accounts[0].data.borrow()[..])?; require!(l.collateral > x, \"x\");", ""),
        ("let n = u64::try_from(x as u128 * 2)?; let m: u64 = u64::try_from(x)?; let k = u64::from_le_bytes([0; 8]); require!(n > m && k == 0, \"x\");", ""),
        ("let t: Account<anchor_spl::token::TokenAccount> = Account::try_from(&ctx.remaining_accounts[0])?; require!(t.amount > x, \"x\");", ""),
        ("let mut l = Account::<Loan>::try_from(&ctx.remaining_accounts[0])?; l.collateral += x;", ""),
    ] {
        let found = codes(body, more);
        assert!(found.is_empty(), "{body} {more}\n{found:?}");
    }
}
