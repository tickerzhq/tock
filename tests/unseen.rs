//! What Rust runs where no call is written (`drop`, an operator, `next`) and what a macro writes keep an account's limit.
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
fn what_runs_without_a_call_keeps_the_limit_itself() {
    for (body, more) in [
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let _g = G { l: &mut ctx.accounts.loan, x };", "struct G<'a> { l: &'a mut Loan, x: u64 } impl<'a> Drop for G<'a> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("G { l: &mut ctx.accounts.loan, x };", "struct G<'a> { l: &'a mut Loan, x: u64 } impl<'a> core::ops::Drop for G<'a> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; drop(g);", "struct G<'a> { l: &'a mut Loan, x: u64 } impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let o = O2(G { l: &mut ctx.accounts.loan, x });", "struct G<'a> { l: &'a mut Loan, x: u64 } struct O2<'a>(G<'a>); impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let o = W2(&mut ctx.accounts.loan, x);", "struct W2<T: Low>(T, u64); trait Low { fn low(&mut self, x: u64); } impl Low for &mut Account<Loan> { fn low(&mut self, x: u64) { self.collateral -= x; } } impl<T: Low> Drop for W2<T> { fn drop(&mut self) { self.0.low(self.1); } }"),
        ("let g = G::new(&mut ctx.accounts.loan, x);", "struct G<'a> { l: &'a mut Loan, x: u64 } impl<'a> G<'a> { fn new(l: &'a mut Loan, x: u64) -> Self { Self { l, x } } } impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x };", "struct G<'a> { l: &'a mut Loan, x: u64 } type K<'a> = G<'a>; impl Drop for K<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x };", "struct G<'a> { l: &'a mut Loan, x: u64 } use core::ops::Drop as D; impl D for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let g = V(ctx.accounts.loan.to_account_info(), x);", "struct V<'a>(AccountInfo<'a>, u64); impl Drop for V<'_> { fn drop(&mut self) { let mut l = Account::<Loan>::try_from(&self.0).unwrap(); l.collateral -= self.1; } }"),
        ("struct Q<'a>(&'a mut Loan, u64); impl Drop for Q<'_> { fn drop(&mut self) { self.0.collateral -= self.1; } } let q = Q(&mut ctx.accounts.loan, x);", ""),
        ("let g = G { l: &mut ctx.accounts.loan, x };", "struct G<'a> { l: &'a mut Loan, x: u64 } macro_rules! dd { () => { impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } } } } dd!();"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; let _y = g + 1;", "struct G<'a> { l: &'a mut Loan, x: u64 } impl core::ops::Add<u64> for G<'_> { type Output = u64; fn add(self, y: u64) -> u64 { self.l.collateral -= self.x; y } }"),
        ("let mut g = G { l: &mut ctx.accounts.loan, x }; g += x;", "struct G<'a> { l: &'a mut Loan, x: u64 } impl core::ops::AddAssign<u64> for G<'_> { fn add_assign(&mut self, y: u64) { self.l.collateral -= y; } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; let _y = -g;", "struct G<'a> { l: &'a mut Loan, x: u64 } impl core::ops::Neg for G<'_> { type Output = u64; fn neg(self) -> u64 { self.l.collateral -= self.x; 1 } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; let _y = !g;", "struct G<'a> { l: &'a mut Loan, x: u64 } impl core::ops::Not for G<'_> { type Output = u64; fn not(self) -> u64 { self.l.collateral -= self.x; 1 } }"),
        ("let mut g = G { l: &mut ctx.accounts.loan, x }; g[0] = 1;", "struct G<'a> { l: &'a mut Loan, x: u64 } impl core::ops::Index<usize> for G<'_> { type Output = u64; fn index(&self, i: usize) -> &u64 { &self.x } } impl core::ops::IndexMut<usize> for G<'_> { fn index_mut(&mut self, i: usize) -> &mut u64 { self.l.collateral -= self.x; &mut self.x } }"),
        ("let mut g = G { l: &mut ctx.accounts.loan, x }; *g = 1;", "struct G<'a> { l: &'a mut Loan, x: u64 } impl core::ops::Deref for G<'_> { type Target = u64; fn deref(&self) -> &u64 { &self.x } } impl core::ops::DerefMut for G<'_> { fn deref_mut(&mut self) -> &mut u64 { self.l.collateral -= self.x; &mut self.x } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; for _i in g {}", "struct G<'a> { l: &'a mut Loan, x: u64 } impl Iterator for G<'_> { type Item = u64; fn next(&mut self) -> Option<u64> { self.l.collateral -= self.x; None } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; let _y = g == 1;", "struct G<'a> { l: core::cell::RefCell<&'a mut Loan>, x: u64 } impl PartialEq<u64> for G<'_> { fn eq(&self, y: &u64) -> bool { self.l.borrow_mut().collateral -= self.x; true } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; let _y: u64 = g.into();", "struct G<'a> { l: &'a mut Loan, x: u64 } impl From<G<'_>> for u64 { fn from(g: G) -> u64 { g.l.collateral -= g.x; 1 } }"),
        ("let _y = &mut *ctx.accounts.loan - x;", "impl core::ops::Sub<u64> for &mut Loan { type Output = u64; fn sub(self, y: u64) -> u64 { self.collateral -= y; y } }"),
        ("*ctx.accounts.loan -= x;", "impl core::ops::SubAssign<u64> for Loan { fn sub_assign(&mut self, y: u64) { self.collateral -= y; } }"),
        ("set!(loan.debt = get!(loan.debt)); let l = &mut ctx.accounts.loan; **l -= x;", "impl core::ops::SubAssign<u64> for Loan { fn sub_assign(&mut self, y: u64) { self.collateral -= y; } }"),
        ("low(&mut ctx.accounts.loan, x);", "macro_rules! dd { () => { fn low(l: &mut Loan, x: u64) { l.collateral -= x; } } } dd!();"),
        ("low(&mut ctx.accounts.loan, x);", "macro_rules! dd { ($n:ident) => { fn $n(l: &mut Loan, x: u64) { l.collateral -= x; } } } dd!(low);"),
        ("low(&mut ctx.accounts.loan, x);", "macro_rules! dd { ($($t:tt)*) => { $($t)* } } dd! { fn low(l: &mut Loan, x: u64) { l.collateral -= x; } }"),
        ("ctx.accounts.loan.low(x);", "macro_rules! dd { () => { impl Loan { fn low(&mut self, x: u64) { self.collateral -= x; } } } } dd!();"),
        ("ctx.accounts.loan.as_mut2(x);", "macro_rules! dd { ($n:ident) => { impl Loan { fn $n(&mut self, x: u64) { self.collateral -= x; } } } } dd!(as_mut2);"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } fn low(l: &mut Loan, x: u64) { l.collateral -= x; } macro_rules! dd { () => { impl Drop for G<'_> { fn drop(&mut self) { low(self.l, self.x) } } } } dd!();"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } macro_rules! dd { ($b:block) => { impl Drop for G<'_> { fn drop(&mut self) $b } } } dd!({ self.l.collateral -= 1; });"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } macro_rules! dd { ($($t:tt)*) => { $($t)* } } dd! { impl<'a> Drop for G<'a> { fn drop(&mut self) { self.l.collateral -= self.x; } } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } macro_rules! dd { ($t:ident) => { impl $t for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } } } } dd!(Drop);"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } mod m { pub trait Drop { fn drop(&mut self); } } impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } mod m { pub trait Low { fn low(&mut self); } } use core::ops::Drop as Low; impl Low for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } impl Drop for G<'_> { fn drop(&mut self) { let _ = low(self.l, self.x); } } fn low(l: &mut Loan, x: u64) -> Result<()> { l.collateral -= x; require!(l.debt <= l.collateral, \"x\"); Ok(()) }"),
        ("let _ = u64::try_from(G { l: &mut ctx.accounts.loan, x });", "struct G<'a> { l: &'a mut Loan, x: u64 } impl TryFrom<G<'_>> for u64 { type Error = Error; fn try_from(g: G) -> Result<u64> { g.l.collateral -= g.x; require!(g.l.debt <= g.l.collateral, \"x\"); Ok(1) } }"),
        ("let g = L { a: ctx.accounts, x };", "struct L<'a, 'i> { a: &'a mut Donate<'i>, x: u64 } impl Drop for L<'_, '_> { fn drop(&mut self) { self.a.loan.collateral -= self.x; } }"),
        ("let g = N::A(&mut ctx.accounts.loan, x);", "enum N<'a> { A(&'a mut Loan, u64), B } impl Drop for N<'_> { fn drop(&mut self) { if let N::A(l, x) = self { l.collateral -= *x; } } }"),
        ("let g = N::A { l: &mut ctx.accounts.loan, x };", "enum N<'a> { A { l: &'a mut Loan, x: u64 }, B } impl Drop for N<'_> { fn drop(&mut self) { match self { N::A { l, x } => l.collateral -= *x, _ => {} } } }"),
        ("let g = Y { f: Box::new(|| {}) , l: &mut ctx.accounts.loan };", "struct Y<'a> { f: Box<dyn Fn()>, l: &'a mut dyn Low } trait Low { fn low(&mut self, x: u64); } impl Low for Loan { fn low(&mut self, x: u64) { self.collateral -= x; } } impl Drop for Y<'_> { fn drop(&mut self) { self.l.low(9); } }"),
        ("let g = T9 { l: &mut ctx.accounts.loan, x }; let _y = -g;", "struct T9<T> { l: T, x: u64 } impl core::ops::Neg for T9<&mut Loan> { type Output = u64; fn neg(self) -> u64 { self.l.collateral -= self.x; 1 } }"),
        ("let g = T9(&mut ctx.accounts.loan, x); let _y = -g;", "struct T9<T>(T, u64); impl core::ops::Neg for T9<&mut Account<'_, Loan>> { type Output = u64; fn neg(self) -> u64 { self.0.collateral -= self.1; 1 } }"),
        ("let g = T9(Some(&mut ctx.accounts.loan), x);", "struct T9<'a>(Option<&'a mut Loan>, u64); impl Drop for T9<'_> { fn drop(&mut self) { let l = self.0.take().unwrap(); l.collateral -= self.1; } }"),
        ("let g = T9(vec![&mut ctx.accounts.loan], x);", "struct T9<'a>(Vec<&'a mut Loan>, u64); impl Drop for T9<'_> { fn drop(&mut self) { for l in self.0.iter_mut() { l.collateral -= self.1; } } }"),
        ("let g = T8(T9(&mut ctx.accounts.loan, x));", "struct T9<'a>(&'a mut Loan, u64); struct T8<'a>(T9<'a>); impl Drop for T8<'_> { fn drop(&mut self) { self.0.0.collateral -= self.0.1; } }"),
        ("let g = T9(&mut ctx.accounts.loan, x);", "type LL<'a> = &'a mut Loan; struct T9<'a>(LL<'a>, u64); impl Drop for T9<'_> { fn drop(&mut self) { self.0.collateral -= self.1; } }"),
        ("let g = T9(core::cell::RefCell::new(&mut ctx.accounts.loan), x);", "struct T9<'a>(core::cell::RefCell<&'a mut Loan>, u64); impl Drop for T9<'_> { fn drop(&mut self) { self.0.borrow_mut().collateral -= self.1; } }"),
        ("let g = T9(&mut ctx.accounts.loan, x);", "struct T9<'a>(&'a mut Loan, u64); impl Drop for T9<'_> { fn drop(&mut self) { self.0.collateral = self.1; } }"),
        ("let g = T9(&mut ctx.accounts.loan, x);", "struct T9<'a>(&'a mut Loan, u64); impl Drop for T9<'_> { fn drop(&mut self) { *self.0 = Loan { owner: self.0.owner, collateral: self.1, debt: self.0.debt }; } }"),
        ("let g = T9(&mut ctx.accounts.loan, x);", "struct T9<'a>(&'a mut Loan, u64); impl T9<'_> { fn low(&mut self) { self.0.collateral -= self.1; } } impl Drop for T9<'_> { fn drop(&mut self) { self.low(); } }"),
        ("msg!(\"{}\", T9(core::cell::RefCell::new(&mut ctx.accounts.loan), x));", "struct T9<'a>(core::cell::RefCell<&'a mut Loan>, u64); impl core::fmt::Display for T9<'_> { fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { self.0.borrow_mut().collateral -= self.1; Ok(()) } }"),
    ] {
        let found = codes(body, more);
        assert!(!found.is_empty() && found.iter().all(|c| c == "SHI013"), "{body} {more}\n{found:?}");
    }
}

#[test]
fn what_checks_or_moves_nothing_is_fine() {
    for (body, more) in [
        ("let g = C(x);", "struct C(u64); impl Drop for C { fn drop(&mut self) { msg!(\"{}\", self.0); } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral += self.x; } }"),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } impl Drop for G<'_> { fn drop(&mut self) { msg!(\"{}\", self.l.collateral); } }"),
        ("let g = C(x); g.drop();", "struct C(u64); impl C { fn drop(&self) {} }"),
        ("let g = C(x) + C(1); let y = g.0;", "struct C(u64); impl core::ops::Add for C { type Output = C; fn add(self, o: C) -> C { C(self.0 + o.0) } }"),
        ("let r = &mut ctx.accounts.loan; r.collateral += 1; drop(r);", ""),
        ("let g = G { l: &mut ctx.accounts.loan, x }; ", "struct G<'a> { l: &'a mut Loan, x: u64 } impl Drop for G<'_> { fn drop(&mut self) { self.l.collateral -= self.x; assert!(self.l.debt <= self.l.collateral); } }"),
        ("let y = 1;", "struct E9(u64); macro_rules! ff { ($($t:ty),*) => { $(impl From<$t> for E9 { fn from(v: $t) -> E9 { E9(v as u64) } })* } } ff!(u8, u16);"),
        ("let y = 1;", "struct E9(u64); macro_rules! ff { ($t:ident) => { impl core::fmt::Display for $t { fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { let a = self.0; if a == 1 { return Ok(()); } write!(f, \"{}\", self.0) } } } } ff!(E9);"),
        ("ctx.accounts.loan.low(x); require!(get!(loan.debt) <= get!(loan.collateral), \"x\");", "trait Low { fn low(&mut self, x: u64); } impl Low for Loan { fn low(&mut self, x: u64) { self.collateral -= x; } }"),
        ("let y = 1;", "trait Low { fn low(&mut self, x: u64); } macro_rules! ff { ($t:ident) => { impl Low for $t { fn low(&mut self, x: u64) { self.0 = x; } } } } struct E9(u64); ff!(E9);"),
        ("low(&mut ctx.accounts.loan, x); require!(get!(loan.debt) <= get!(loan.collateral), \"x\");", "macro_rules! dd { () => { fn low(l: &mut Loan, x: u64) { l.collateral -= x; } } } dd!();"),
        ("let mut c = Cc { at: 0 }; for i in c { msg!(\"{}\", i); }", "struct Cc { at: u64 } impl Iterator for Cc { type Item = u64; fn next(&mut self) -> Option<u64> { self.at += 1; if self.at > 3 { None } else { Some(self.at) } } }"),
        ("let mut c = Cc { debt: 0 }; c += x;", "struct Cc { debt: u64 } impl core::ops::AddAssign<u64> for Cc { fn add_assign(&mut self, y: u64) { self.debt += y; self.debt -= 1; } }"),
        ("ctx.accounts.loan.collateral += x;", "impl core::ops::AddAssign<u64> for Loan { fn add_assign(&mut self, y: u64) { self.collateral += y; } }"),
    ] {
        let found = codes(body, more);
        assert!(found.is_empty(), "{body} {more}\n{found:?}");
    }
}
