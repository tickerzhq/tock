//! SHI013: a way around a limit.
//!
//! When an instruction checks one field of an account against another as it moves it (a withdrawal
//! that leaves enough collateral for the debt), the program has said the two belong together. An
//! instruction that lets the same person move the field with no such check is a way around it.
//!
//! Each instruction is read once, helper functions and methods included where they are called, for
//! what it moves and what it checks. A value is a sum of terms, and each term knows which fields it
//! was worked out from and whether a larger field makes it larger. What can't be followed (a loop's
//! total, a function from another crate) is unknown, and nothing is refused because of it.
//!
//! A check counts when it is about what the move leaves, and when every way through the instruction
//! that ends well makes it: one made before the move, or only when the caller asks for it, does not.

use crate::body::{
    self, again, bound, functions, leaves, macro_args, macro_name, name_of, path_of, type_args, type_name, Func, Given,
    Home, Macros,
};
use crate::diag::Diag;
use crate::guard::{self, Account, Table};
use crate::shift;
use crate::shift::Declared;
use crate::types::{self, Types};
use crate::unread::Unread;
use proc_macro2::{Ident, Span, TokenTree};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::mem::{replace, take};
use std::rc::Rc;
use syn::spanned::Spanned;
use syn::{BinOp, Block, Expr, Member, Pat, Stmt, Type, UnOp};

pub struct World<'a> {
    pub tables: &'a [Table],
    /// account -> field -> its type, when that is one name
    pub data_fields: &'a HashMap<String, HashMap<String, String>>,
    /// account -> its `Pubkey` fields
    pub data_keys: &'a HashMap<String, Vec<String>>,
    /// (account, field) marked `#[owed]`
    pub owed: &'a HashSet<(String, String)>,
    /// `unit USDC = 6;`: each is a `u64`
    pub units: &'a HashMap<String, u8>,
    /// The macros the program writes itself.
    pub macros: &'a Macros,
    /// The code no check can read.
    pub unread: &'a [Unread],
    /// What each name for a type stands for.
    pub types: &'a Types,
    /// The constants the program writes.
    pub declared: &'a Declared,
    pub lent: Lent,
}

/// The fields some instruction makes a `&mut` or a pointer to, as (account, field). Something that holds one can write it
/// where no account is in sight.
#[derive(Default)]
pub struct Lent {
    all: RefCell<BTreeSet<(String, String)>>,
    /// Whether anything read so far depends on which they are.
    asked: Cell<bool>,
}

impl World<'_> {
    /// What an expression of literals and constants comes to: `false` for `CHECKED` with `const CHECKED: bool = false`.
    fn constant(&self, e: &Expr, depth: usize) -> Option<Fixed> {
        match body::bare(e) {
            Expr::Lit(l) => Fixed::of(&l.lit),
            Expr::Unary(u) if matches!(u.op, UnOp::Not(_)) => match self.constant(&u.expr, depth)? {
                Fixed::Is(b) => Some(Fixed::Is(!b)),
                Fixed::Number(_) => None,
            },
            Expr::Binary(b) => match (&b.op, self.constant(&b.left, depth)?, self.constant(&b.right, depth)?) {
                (BinOp::And(_), Fixed::Is(l), Fixed::Is(r)) => Some(Fixed::Is(l && r)),
                (BinOp::Or(_), Fixed::Is(l), Fixed::Is(r)) => Some(Fixed::Is(l || r)),
                (op, l, r) => Fixed::both(op, l, r),
            },
            Expr::Path(p) if p.qself.is_none() && depth < CHAIN => {
                let path: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                let value = self.declared.constant(path.last()?)?;
                self.macros
                    .one_constant(&path)
                    .then(|| self.constant(value, depth + 1))?
            }
            _ => None,
        }
    }
}

/// How many constants, each set to the next, are followed.
const CHAIN: usize = 16;

/// One field of one account: `loan.collateral`, where `loan` is a `Loan`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Field {
    /// The account in the instruction.
    account: String,
    data: String,
    name: String,
}

impl Field {
    fn shown(&self) -> String {
        format!("{}.{}", shown(&self.account), self.name)
    }
}

/// An account by its name in the instruction. One the code opens itself has a mark of its own after it, so that it
/// isn't taken for another of the same name.
fn shown(account: &str) -> &str {
    match account.split('\0').next() {
        Some("") | None => "this account",
        Some(name) => name,
    }
}

/// What a larger field does to a value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pull {
    Up,
    Down,
    Either,
}

impl Pull {
    fn turned(self) -> Pull {
        match self {
            Pull::Up => Pull::Down,
            Pull::Down => Pull::Up,
            Pull::Either => Pull::Either,
        }
    }
}

/// One term of a sum.
#[derive(Clone, Debug, Default)]
struct Term {
    minus: bool,
    /// The term is this field and nothing else.
    pure: Option<Field>,
    /// Every field it was worked out from.
    fields: BTreeMap<Field, Pull>,
    /// What else it was worked out from. `$amount` is a param: the caller picks it.
    names: BTreeSet<String>,
    /// It is, or was worked out from, a number that can go below zero.
    signed: bool,
    /// A constant tock can't read is in it: `other::CHECKED`, which may be the one that leaves the check out.
    unread: bool,
    /// Which value it is, when it is a name's and nothing can change that: two terms with one of these are the same
    /// number. Empty when it was read into something that can be written since.
    same: Option<String>,
    /// The term is its one field, or a part of it: `bps!(loan.collateral, 9_000)`.
    part: bool,
}

impl Term {
    /// The caller says how much: one of the instruction's arguments is in it.
    fn said(&self) -> bool {
        self.names.iter().any(|n| n.starts_with('$'))
    }
}

/// Fields, each with when it was last read, on the clock that counts the moves.
type Reads = BTreeMap<Field, usize>;

fn merge(into: &mut Reads, from: &Reads) {
    for (f, at) in from {
        let last = into.entry(f.clone()).or_default();
        *last = (*last).max(*at);
    }
}

/// `terms >= 0`, `terms == 0` or `terms != 0`.
#[derive(Clone, Debug)]
struct Test {
    kind: Kind,
    terms: Vec<Term>,
    reads: Reads,
    /// For [`Kind::Either`]: what holds on each side.
    sides: Vec<Vec<Test>>,
    /// Nobody wrote it as a check: it is why something else can fail, so which way it points matters.
    aimed: bool,
}

impl Test {
    /// It says nothing about any field.
    fn nothing() -> Test {
        Test {
            kind: Kind::Opaque,
            terms: vec![],
            reads: Reads::new(),
            sides: vec![],
            aimed: false,
        }
    }

    /// It never holds.
    fn never() -> Test {
        either(vec![])
    }
}

/// These, as the reason something else can fail.
fn aimed(mut tests: Vec<Test>) -> Vec<Test> {
    for t in &mut tests {
        t.aimed = true;
        t.sides = take(&mut t.sides).into_iter().map(aimed).collect();
    }
    tests
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    AtLeast,
    Equal,
    Differ,
    /// One of its sides holds.
    Either,
    /// Something about these fields that can't be put as a sum.
    Opaque,
}

/// What an expression names, when it isn't a number.
#[derive(Clone, Debug, Default, PartialEq)]
enum Thing {
    #[default]
    Value,
    /// `ctx`
    Ctx,
    /// `ctx.accounts`
    Accounts,
    /// An account: its name in the instruction, and its data.
    Account(String, String),
    /// `let take = |n| ..`: one of [`Reader::closures`], read where it is called.
    Closure(usize),
}

/// A value the code spells out: the `false` in `take(loan, amount, false)`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fixed {
    Is(bool),
    Number(i128),
}

impl Fixed {
    fn of(l: &syn::Lit) -> Option<Fixed> {
        match l {
            syn::Lit::Bool(b) => Some(Fixed::Is(b.value)),
            syn::Lit::Int(i) => i.base10_parse().ok().map(Fixed::Number),
            _ => None,
        }
    }

    /// What `l op r` comes to. Not a number that may not fit.
    fn both(op: &BinOp, l: Fixed, r: Fixed) -> Option<Fixed> {
        let (Fixed::Number(a), Fixed::Number(b)) = (l, r) else {
            return match op {
                BinOp::Eq(_) => Some(Fixed::Is(l == r)),
                BinOp::Ne(_) => Some(Fixed::Is(l != r)),
                _ => None,
            };
        };
        let is = |b| Some(Fixed::Is(b));
        let number = |n: Option<i128>| n.filter(|n| (0..=127).contains(n)).map(Fixed::Number);
        match op {
            BinOp::Eq(_) => is(a == b),
            BinOp::Ne(_) => is(a != b),
            BinOp::Lt(_) => is(a < b),
            BinOp::Le(_) => is(a <= b),
            BinOp::Gt(_) => is(a > b),
            BinOp::Ge(_) => is(a >= b),
            BinOp::Add(_) => number(a.checked_add(b)),
            BinOp::Sub(_) => number(a.checked_sub(b)),
            BinOp::Mul(_) => number(a.checked_mul(b)),
            _ => None,
        }
    }

    /// Whether it goes into this arm of a `match`, or nothing when that can't be told.
    fn goes(self, p: &Pat, world: &World) -> Option<bool> {
        let named = |n: &Ident| world.constant(&syn::parse_quote!(#n), 0).map(|f| f == self);
        match p {
            Pat::Wild(_) => Some(true),
            Pat::Ident(i) if i.subpat.is_none() && !world.macros.value(&i.ident.to_string()) => Some(true),
            Pat::Ident(i) if i.subpat.is_none() => named(&i.ident),
            Pat::Lit(l) => Fixed::of(&l.lit).map(|f| f == self),
            Pat::Paren(x) => self.goes(&x.pat, world),
            Pat::Or(o) => {
                let each: Vec<Option<bool>> = o.cases.iter().map(|c| self.goes(c, world)).collect();
                if each.contains(&Some(true)) {
                    return Some(true);
                }
                each.iter().all(Option::is_some).then_some(false)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Val {
    thing: Thing,
    /// Known from the code alone.
    fixed: Option<Fixed>,
    /// A number as a sum. Empty is zero.
    terms: Vec<Term>,
    /// What a condition says, each part of which holds when it is true.
    tests: Vec<Test>,
    /// Every field it was worked out from, however.
    reads: Reads,
    /// The fields it can write: `&mut loan.collateral`, or anything holding that.
    lent: BTreeSet<Field>,
    /// For an `Option` or a `Result`: what has to hold for it to be `Some` or `Ok`. No tests when it can't be
    /// empty or nothing here says why it would be, and nothing at all when it isn't known to be one of the two.
    full: Option<Vec<Test>>,
    /// The call that gave it: a `Result` is only an error of ours when somebody passes it on.
    call: Option<usize>,
    /// It came from another crate's function that was handed a whole account, which is taken at its word: where its
    /// answer isn't used it may have stopped the program, and where it is, the answer is about that account.
    vouched: bool,
    /// The accounts it may be a way to write, as (account, data), when it isn't plainly one of them: one of two, or
    /// something holding one. [`ALL`] is every account there is.
    holds: BTreeSet<(String, String)>,
    /// How many more `&mut` are around a `&mut`: one for `&mut &mut loan.collateral`.
    deep: usize,
    /// The fields it may be, for a field of one of those.
    may: BTreeSet<Field>,
    /// Behind a `&`: nothing is written through it.
    shared: bool,
    /// A `*mut` or a `*const`, which can be moved along to another field.
    raw: bool,
    /// What it does when it is called or asked for its next one: a closure that is kept, or `iter.map(..)`.
    later: Vec<Rc<Later>>,
    /// A copy of an account, as it was at this moment.
    copied: Option<usize>,
    /// Read out of an account's bytes, with a type that isn't said yet: what to call the account once it is.
    opened: Option<String>,
    /// Its name and its type, for what a function that runs without a call is given.
    typed: Option<Rc<Typed>>,
    /// The fields of a `Loan { .. }` spelled out right here.
    whole: Option<Box<Whole>>,
    /// For what a name stands for: where the name is given.
    at: Option<At>,
    /// The names it was reached through or points at. What is put behind it may be under any of them later.
    names: BTreeSet<At>,
}

/// Where a name is given: its line and column.
type At = (usize, usize);

/// What a closure does, as it was read where it is written, to be done again where it is run.
#[derive(Debug)]
struct Later {
    steps: Vec<Step>,
    /// The first moment in it, and the one after its last.
    from: usize,
    to: usize,
    /// An iterator does it to give its next one, and what it gave is only a value.
    gives: bool,
}

/// The accounts that were put in what each name stands for, after it was given: `loans.push(loan)`, `pair.0 = loan`.
type PutIn = HashMap<At, BTreeSet<(String, String)>>;

/// Every account of the instruction, among the accounts a value holds.
const ALL: (String, String) = (String::new(), String::new());

impl Val {
    fn named(name: String) -> Val {
        let term = Term {
            names: BTreeSet::from([name]),
            ..Term::default()
        };
        Val {
            terms: vec![term],
            ..Val::default()
        }
    }

    fn thing(thing: Thing) -> Val {
        Val {
            thing,
            ..Val::named(String::new())
        }
    }

    /// Several values with the way they were combined lost.
    fn blur<'v>(all: impl IntoIterator<Item = &'v Val>) -> Val {
        let mut term = Term::default();
        let mut reads = Reads::new();
        let mut lent = BTreeSet::new();
        let mut holds = BTreeSet::new();
        let mut through = BTreeSet::new();
        let mut raw = false;
        let mut later = vec![];
        for v in all {
            raw |= v.raw;
            more(&mut later, &v.later);
            holds.extend(v.reach());
            through.extend(&v.names);
            for t in &v.terms {
                term.names.extend(t.names.iter().cloned());
                term.signed |= t.signed;
                term.unread |= t.unread;
            }
            merge(&mut reads, &v.reads);
            lent.extend(v.lent.iter().cloned());
        }
        term.fields = reads.keys().map(|f| (f.clone(), Pull::Either)).collect();
        Val {
            terms: vec![term],
            reads,
            lent,
            holds,
            names: through,
            raw,
            later,
            ..Val::default()
        }
    }

    /// The accounts that can be written through it.
    fn reach(&self) -> BTreeSet<(String, String)> {
        if self.shared {
            return BTreeSet::new();
        }
        let mut all = self.holds.clone();
        match &self.thing {
            Thing::Account(name, data) => {
                all.insert((name.clone(), data.clone()));
            }
            Thing::Ctx | Thing::Accounts => {
                all.insert(ALL);
            }
            Thing::Value | Thing::Closure(_) => {}
        }
        all
    }

    /// Handed over in a way that lets it be written.
    fn given(&self) -> bool {
        self.thing != Thing::Value || !self.lent.is_empty() || !self.holds.is_empty()
    }

    fn negated(mut self) -> Val {
        self.terms = negate(self.terms);
        self.fixed = match self.fixed {
            Some(Fixed::Number(n)) => n.checked_neg().map(Fixed::Number),
            _ => None,
        };
        self
    }

    /// It may be another value by the time it is used.
    fn loose(mut self) -> Val {
        self.fixed = None;
        self
    }

    fn with_reads(mut self, other: &Val) -> Val {
        merge(&mut self.reads, &other.reads);
        self.lent.extend(other.lent.iter().cloned());
        self.holds.extend(other.holds.iter().cloned());
        self.names.extend(&other.names);
        self.raw |= other.raw;
        more(&mut self.later, &other.later);
        self
    }

    /// Some number: which one isn't known from here on. For `written` it is one from before, too.
    fn some(mut self, written: bool) -> Val {
        self.unsure(written);
        self
    }

    fn unsure(&mut self, written: bool) {
        for t in &mut self.terms {
            t.same = (written || t.same.is_some()).then(String::new);
        }
    }

    /// How many `&mut` it is behind.
    fn refs(&self) -> usize {
        match self.lent.is_empty() {
            true => 0,
            false => self.deep + 1,
        }
    }

    /// The number itself, which writes nothing.
    fn read(mut self) -> Val {
        self.lent.clear();
        self
    }

    /// What holds when it is true.
    fn holds(&self) -> Vec<Test> {
        if self.tests.is_empty() {
            return vec![self.opaque()];
        }
        self.tests.clone()
    }

    fn opaque(&self) -> Test {
        Test {
            kind: Kind::Opaque,
            terms: Val::blur([self]).terms,
            reads: self.reads.clone(),
            sides: vec![],
            aimed: false,
        }
    }

    /// What was inside, taken out: no longer an `Option` or a `Result`.
    fn opened(mut self) -> Val {
        self.full = None;
        self.call = None;
        self.vouched = false;
        self
    }

    /// It is an `Option` or a `Result`, with a value in it only when all of `tests` hold.
    fn when(mut self, tests: Vec<Test>) -> Val {
        self.full = Some(tests);
        self.call = None;
        self
    }

    fn signed(&self) -> bool {
        self.terms.iter().any(|t| t.signed)
    }

    /// Below zero is possible from here on, or not any more.
    fn sign(mut self, signed: bool) -> Val {
        self.terms.iter_mut().for_each(|t| t.signed = signed);
        self
    }

    /// The caller has a say in it, or nothing here says who does: something unknown is in it, and no field of the program's.
    fn open(&self) -> bool {
        let any = |f: fn(&String) -> bool| self.terms.iter().any(|t| t.names.iter().any(f));
        any(|n| n.starts_with('$'))
            || (self.reads.is_empty() && any(|n| n.is_empty()))
            || (self.reads.is_empty() && self.terms.iter().any(|t| t.unread) && !any(|n| !n.is_empty()))
    }
}

fn more(to: &mut Vec<Rc<Later>>, from: &[Rc<Later>]) {
    for l in from {
        if !to.iter().any(|t| Rc::ptr_eq(t, l)) {
            to.push(l.clone());
        }
    }
}

fn at(name: Span) -> At {
    (name.start().line, name.start().column)
}

/// More terms or conditions than this in one value, and only what it was read from is kept.
const LONG: usize = 256;

/// A number written out.
fn number(l: &syn::ExprLit) -> Term {
    let same = match &l.lit {
        syn::Lit::Int(i) => Some(format!("#{}", i.base10_digits())),
        _ => None,
    };
    Term {
        same,
        ..Term::default()
    }
}

fn negate(mut terms: Vec<Term>) -> Vec<Term> {
    terms.iter_mut().for_each(|t| t.minus = !t.minus);
    terms
}

fn sum(l: Val, r: Val) -> Val {
    let mut out = Val {
        thing: Thing::Value,
        fixed: None,
        terms: l.terms,
        tests: vec![],
        reads: l.reads,
        ..Val::default()
    };
    out.terms.extend(r.terms);
    merge(&mut out.reads, &r.reads);
    if out.terms.len() > LONG {
        return Val::blur([&out]);
    }
    out
}

/// A plain number: no field and no name in it.
fn plain(v: &Val) -> bool {
    matches!(v.terms.as_slice(), [t] if t.fields.is_empty() && t.names.is_empty() && !t.minus)
}

/// `l * r`, or `l / r` when `over`. Times or over a plain number, a sum stays a sum.
fn product(l: Val, r: Val, over: bool) -> Val {
    let scaled = |v: Val| Val {
        terms: v
            .terms
            .into_iter()
            .map(|t| Term {
                pure: None,
                same: None,
                part: false,
                ..t
            })
            .collect(),
        reads: v.reads,
        thing: v.thing,
        fixed: v.fixed,
        ..Val::default()
    };
    if l.terms.is_empty() || plain(&r) {
        return scaled(l);
    }
    if !over && (r.terms.is_empty() || plain(&l)) {
        return scaled(r);
    }
    let mut term = Term::default();
    for (v, flip) in [(&l, false), (&r, over)] {
        for t in &v.terms {
            term.names.extend(t.names.iter().cloned());
            term.signed |= t.signed;
            term.unread |= t.unread;
            for (f, pull) in &t.fields {
                let pull = if t.minus != flip { pull.turned() } else { *pull };
                term.fields
                    .entry(f.clone())
                    .and_modify(|p| {
                        if *p != pull {
                            *p = Pull::Either;
                        }
                    })
                    .or_insert(pull);
            }
        }
    }
    Val {
        terms: vec![term],
        reads: l.reads,
        ..Val::default()
    }
    .with_reads(&Val {
        reads: r.reads,
        ..Val::default()
    })
}

/// `bps!(whole, rate)`: a part of the whole, when the rate is written out and is no more than all of it.
fn share(whole: Val, rate: Val) -> Val {
    let some = matches!(whole.terms.as_slice(), [t] if t.pure.is_some() && !t.minus);
    let part = some && matches!(rate.fixed, Some(Fixed::Number(0..=10_000)));
    let mut v = product(whole, rate, false);
    if let [t] = v.terms.as_mut_slice() {
        t.part = part;
    }
    v
}

/// `big >= small`, or the two compared some other way.
fn compare(big: &Val, small: &Val, kind: Kind) -> Val {
    let mut terms = big.terms.clone();
    terms.extend(negate(small.terms.clone()));
    let both = Val::blur([big, small]);
    Val {
        tests: vec![Test {
            kind,
            terms,
            reads: both.reads.clone(),
            sides: vec![],
            aimed: false,
        }],
        ..both
    }
}

fn size(tests: &[Test]) -> usize {
    tests
        .iter()
        .map(|t| 1 + t.sides.iter().map(|s| size(s)).sum::<usize>())
        .sum()
}

/// `l && r`.
fn and(l: &Val, r: &Val) -> Val {
    let both = Val::blur([l, r]);
    let tests = [l.holds(), r.holds()].concat();
    let tests = if size(&tests) > LONG { vec![] } else { tests };
    Val { tests, ..both }
}

/// `l || r`.
fn or(l: &Val, r: &Val) -> Val {
    let both = Val::blur([l, r]);
    let tests = vec![either(vec![l.holds(), r.holds()])];
    let tests = if size(&tests) > LONG { vec![] } else { tests };
    Val { tests, ..both }
}

fn either(sides: Vec<Vec<Test>>) -> Test {
    let mut reads = Reads::new();
    sides.iter().flatten().for_each(|t| merge(&mut reads, &t.reads));
    Test {
        kind: Kind::Either,
        terms: vec![],
        reads,
        sides,
        aimed: false,
    }
}

/// `matches!(value, pattern if guard)`
struct Fits(Expr, Pat, Option<Expr>);

impl syn::parse::Parse for Fits {
    fn parse(from: syn::parse::ParseStream) -> syn::Result<Fits> {
        let on = from.parse()?;
        from.parse::<syn::Token![,]>()?;
        let pat = Pat::parse_multi_with_leading_vert(from)?;
        let guard = match from.parse::<Option<syn::Token![if]>>()? {
            Some(_) => Some(from.parse()?),
            None => None,
        };
        from.parse::<Option<syn::Token![,]>>()?;
        Ok(Fits(on, pat, guard))
    }
}

/// A type that can go below zero, anywhere in it: `i64`, `Option<i128>`.
fn signed(t: &Type) -> bool {
    let mut words = HashSet::new();
    body::words(quote::ToTokens::to_token_stream(t), &mut words);
    ["i8", "i16", "i32", "i64", "i128", "isize"]
        .iter()
        .any(|i| words.contains(*i))
}

/// What a pattern asks of an `Option`, a `Result` or anything else.
#[derive(Clone, Copy, PartialEq)]
enum Asks {
    /// It takes whatever comes.
    Nothing,
    /// `Some(_)`, `Ok(_)`
    Full,
    /// `None`, `Err(_)`
    Empty,
    Else,
}

fn asks(p: &Pat, macros: &Macros) -> Asks {
    let plain = |p: &Pat| asks(p, macros) == Asks::Nothing;
    let last = |p: &syn::Path| p.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
    match p {
        Pat::Wild(_) | Pat::Rest(_) => Asks::Nothing,
        Pat::Ident(i) if i.subpat.is_none() && i.ident == "None" => Asks::Empty,
        Pat::Ident(i) if i.subpat.is_none() && !macros.value(&i.ident.to_string()) => Asks::Nothing,
        Pat::Paren(x) => asks(&x.pat, macros),
        Pat::Reference(x) => asks(&x.pat, macros),
        Pat::Type(x) => asks(&x.pat, macros),
        Pat::Path(x) if last(&x.path) == "None" => Asks::Empty,
        Pat::TupleStruct(x) if matches!(last(&x.path).as_str(), "Some" | "Ok") => Asks::Full,
        Pat::TupleStruct(x) if last(&x.path) == "Err" => Asks::Empty,
        Pat::Tuple(x) if x.elems.iter().all(plain) => Asks::Nothing,
        Pat::Struct(x) if x.path.segments.len() == 1 && x.fields.iter().all(|f| plain(&f.pat)) => Asks::Nothing,
        Pat::Or(x) if x.cases.iter().any(plain) => Asks::Nothing,
        _ => Asks::Else,
    }
}

/// What holds when `tests`, all of them together, do not.
fn fails(tests: &[Test]) -> Vec<Test> {
    match tests {
        [] => vec![],
        [t] => {
            let (kind, terms) = match t.kind {
                Kind::Either => return t.sides.iter().flat_map(|s| fails(s)).collect(),
                Kind::AtLeast => (Kind::AtLeast, negate(t.terms.clone())),
                Kind::Equal => (Kind::Differ, t.terms.clone()),
                Kind::Differ => (Kind::Equal, t.terms.clone()),
                Kind::Opaque => (Kind::Opaque, t.terms.clone()),
            };
            vec![Test {
                kind,
                terms,
                ..t.clone()
            }]
        }
        many => vec![either(many.iter().map(|t| fails(std::slice::from_ref(t))).collect())],
    }
}

/// The condition that holds when `v` doesn't.
fn not(v: &Val) -> Val {
    Val {
        tests: fails(&v.tests),
        fixed: match v.fixed {
            Some(Fixed::Is(b)) => Some(Fixed::Is(!b)),
            _ => None,
        },
        ..v.clone()
    }
}

/// One field going up or down.
#[derive(Clone, Debug)]
struct Move {
    order: usize,
    field: Field,
    lowers: bool,
    /// By how much, or nothing when it is set to zero.
    by: Val,
    at: (usize, usize, usize),
    /// What was handed the account, or `&mut` one field of it, when that is code tock can't read: `take!`.
    /// It may move anything, so it counts as moving everything.
    unread: Option<String>,
    /// It is part of a whole account put in the place of this one, whose fields aren't spelled out.
    over: bool,
    /// It is set to something that may be more or less than it was.
    either: bool,
    /// What it was before was read into a name first.
    old: bool,
    /// It moved since that was read.
    late: bool,
}

impl Move {
    /// The caller says how much, or it is all there is. Interest and fees the program works out are not.
    fn chosen(&self) -> bool {
        let all = |t: &Term| t.pure.as_ref() == Some(&self.field);
        self.unread.is_some()
            || self.by.terms.is_empty()
            || self.by.terms.iter().any(|t| t.said() || (self.lowers && all(t)))
    }
}

/// A condition the instruction stops on.
#[derive(Clone, Debug)]
struct Check {
    order: usize,
    tests: Vec<Test>,
    line: usize,
    /// How it stops when they don't hold.
    how: How,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    /// With an error, which leaves the function it is in. A caller can drop it.
    Error,
    /// For good: a panic. Or it can't be otherwise on this way through.
    Always,
}

/// What happens in an instruction, in order, with the ways it can go.
#[derive(Clone, Debug)]
enum Step {
    /// One of [`Facts::moves`].
    Move(usize),
    /// One of [`Facts::checks`]: the program stops unless it holds.
    Check(usize),
    /// What is true here because of the branch taken.
    Known(Vec<Test>),
    Branch {
        ways: Vec<Vec<Step>>,
        /// The caller has a say in which.
        asked: bool,
        /// What the choice was read from.
        on: Reads,
    },
    Loop {
        body: Vec<Step>,
        /// Whether the caller can make it run no times.
        asked: bool,
        /// `loop`: only a `break` ends it.
        endless: bool,
        /// How many loops and labels are around it, in its function.
        at: usize,
    },
    /// `'a: { .. }`, which a `break 'a` ends.
    Labelled(usize, Vec<Step>),
    /// A function's own steps, with a number to know this call by: a `return` in it ends it and no more. Whether
    /// its error is passed on, with `?` or as what the function around it gives back: `let _ = healthy(loan);`
    /// checks nothing.
    Call(usize, Vec<Step>, bool),
    /// The call of this number, made again from inside itself, and whether its error is passed on.
    Again(usize, bool),
    Return,
    /// `break` out of the loop or the block with this many around it, or `continue` with its next time round.
    Jump(usize, bool),
    /// It ends in an error, and with it the function it is in.
    Fail,
    /// The whole transaction fails, whoever called.
    Panic,
}

impl Step {
    /// Nothing moves in it and nothing ends, so it makes no difference what comes before it and what after.
    fn still(&self) -> bool {
        match self {
            Step::Check(_) | Step::Known(_) => true,
            Step::Call(_, inside, _) => !moves(inside),
            Step::Branch { ways, .. } => ways.iter().flatten().all(Step::still),
            Step::Loop { body, .. } | Step::Labelled(_, body) => body.iter().all(Step::still),
            _ => false,
        }
    }
}

fn moves(steps: &[Step]) -> bool {
    steps.iter().any(|s| match s {
        Step::Move(_) | Step::Again(..) => true,
        Step::Call(_, s, _) | Step::Loop { body: s, .. } | Step::Labelled(_, s) => moves(s),
        Step::Branch { ways, .. } => ways.iter().any(|w| moves(w)),
        _ => false,
    })
}

/// What one instruction does.
#[derive(Default)]
struct Facts {
    moves: Vec<Move>,
    checks: Vec<Check>,
    steps: Vec<Step>,
    /// Too much to read.
    lost: bool,
    /// Functions written inside this one that can run where no call of them is.
    apart: Vec<(Rc<Func>, Facts)>,
}

/// How many calls deep a helper is followed, how many expressions one instruction may take, and how many steps
/// one move may be followed through. No program gets near them. One that does is refused, not let through unread.
const DEEP: usize = 64;
const MANY: usize = 100_000;
const FAR: usize = 10_000_000;
/// How many loops and labelled blocks may stand inside each other in one function.
const NESTED: usize = 16;

struct Reader<'w> {
    world: &'w World<'w>,
    funcs: &'w [Func],
    table: Option<&'w Table>,
    scopes: Vec<HashMap<String, Val>>,
    /// The functions being read, the instruction first, each with the number of its call.
    calls: Vec<(usize, usize)>,
    /// How many calls have been read.
    called: usize,
    /// What the function being read has given back with `return` so far.
    returned: Vec<Val>,
    /// The conditions it is inside of.
    under: Vec<Val>,
    /// What holds in the rest of a block after `if .. { return None; }`, in the function being read.
    since: Vec<Val>,
    /// The loops and the labelled blocks around it in the function being read: each one's label, and whether it is a
    /// loop.
    around: Vec<(Option<String>, bool)>,
    order: usize,
    /// How many values have been given a name.
    names_given: usize,
    steps: usize,
    facts: Facts,
    /// Functions written inside a function, after `funcs` in the count, each with the names it can see from there.
    inner: Vec<(Rc<Func>, Names)>,
    /// Where each of them is written: a block that is read again has the same ones.
    met: HashMap<(usize, usize), usize>,
    /// The inner functions a bare name can mean here, a map for each open block.
    names: Names,
    /// Where each `impl`, `mod` and `trait` inside a function is written, once it has been read.
    seen: HashSet<(usize, usize)>,
    closures: Vec<Rc<syn::ExprClosure>>,
    /// How many closures it is inside of.
    open: usize,
    /// What is read next is what the function gives back, or what a `?` is put on: an `Err` there ends the function.
    tail: bool,
    /// See [`PutIn`]. A loop can use a name before it puts something in it, so the function is read again with what
    /// was found, until nothing new is.
    put_in: PutIn,
    /// The closures that were put in what each name stands for.
    kept: HashMap<At, Vec<Rc<Later>>>,
    /// What another crate was handed to do, which it may do when the instruction is over: `defer(|| ..)`.
    at_end: Vec<Rc<Later>>,
}

/// A whole account spelled out: what each field is set to, and where the others come from.
#[derive(Clone, Debug)]
struct Whole {
    set: Vec<(String, Val)>,
    from: Option<Val>,
}

/// What a call comes to: a function to read, with what it is called on and with, or a value already.
enum Meant {
    Enter(usize, Option<Box<Val>>, Vec<Val>),
    Done(Box<Val>),
}

/// name -> which function, for each block around it, the innermost last.
type Names = Vec<HashMap<String, usize>>;

/// The macros of Rust, Anchor and tock that only read what they are given by its name. What is lent to one is still
/// taken to be written, and a macro that is not here can do anything with it.
#[rustfmt::skip]
const ONLY_READ: [&str; 54] = [
    "assert_ne", "bonding_curve", "burn", "cfg", "close", "column", "compact", "compile_error", "concat", "dbg",
    "debug_assert", "debug_assert_eq", "debug_assert_ne", "declare_id", "emit", "emit_cpi", "env", "eprint",
    "eprintln", "error", "file", "format", "format_args", "include_bytes", "include_str", "lamports", "line", "log",
    "mint", "module_path", "msg", "not_after", "not_before", "option_env", "print", "println", "pubkey",
    "require_in", "require_keys_eq", "require_keys_neq", "require_neq", "revoke_freeze", "revoke_mint", "sol_log",
    "source", "stringify", "transfer", "transfer_lamports", "vec", "write", "writeln", "cfg_select", "addr_of",
    "addr_of_mut",
];

/// Whether a macro of this name is Rust's, Anchor's or tock's, when no `use` says otherwise.
pub fn known_macro(name: &str) -> bool {
    ONLY_READ.contains(&name) || body::KNOWN.contains(&name)
}

/// Methods and calls that give back what they are given.
const SAME: [&str; 30] = [
    "unwrap",
    "expect",
    "ok_or",
    "ok_or_else",
    "map_err",
    "unwrap_or_default",
    "clone",
    "into",
    "try_into",
    "to_owned",
    "as_ref",
    "as_mut",
    "borrow",
    "borrow_mut",
    "load",
    "load_mut",
    "from",
    "try_from",
    "Some",
    "Ok",
    "Box",
    "new",
    "deref",
    "deref_mut",
    "as_deref",
    "as_deref_mut",
    "load_init",
    "by_ref",
    "get_mut",
    "leak",
];

/// The methods of Rust's own that call the last thing they are handed.
#[rustfmt::skip]
const CALLS: [&str; 44] = [
    "all", "and_then", "any", "filter", "filter_map", "find", "find_map", "flat_map", "fold", "for_each", "inspect",
    "is_none_or", "is_ok_and", "is_some_and", "map", "map_err", "map_or", "map_or_else", "map_while", "max_by",
    "max_by_key", "min_by", "min_by_key", "or_else", "partition", "position", "reduce", "retain", "rfind", "rfold",
    "rposition", "scan", "skip_while", "sort_by", "sort_by_key", "sort_unstable_by", "sort_unstable_by_key",
    "take_while", "then", "try_fold", "try_for_each", "unwrap_or_else", "update", "update_with",
];

/// The calls that put something else in the place of a whole value. `reload` puts what the account's bytes say now, and
/// any instruction can write those bytes: through `to_account_info()`, or the same account in `ctx.remaining_accounts`.
const OVER: [&str; 4] = ["set_inner", "clone_from", "clone_into", "reload"];

/// The methods that put something else in an `Option`.
const PUTS: [&str; 4] = ["replace", "insert", "get_or_insert", "get_or_insert_with"];

/// What gives a number, a key or the account Solana holds, through which none of the program's own fields are written.
const APART: [&str; 6] = [
    "key",
    "to_account_info",
    "to_account_infos",
    "to_account_metas",
    "as_ref",
    "borrow",
];

/// How the methods start that every number has from Rust itself, and `known` follows.
const ARITHMETIC: [&str; 3] = ["checked_", "saturating_", "wrapping_"];

/// The methods Rust's own numbers have that leave the number as it is. The rest of what a number can be asked comes
/// from a trait, which may write it: `loan.collateral.sub_assign(amount)`.
#[rustfmt::skip]
const READS: [&str; 86] = [
    "abs", "abs_diff", "add", "as_bytes", "as_str", "bitand", "bitor", "bitxor", "checked_abs", "checked_ilog",
    "checked_ilog10", "checked_ilog2", "checked_isqrt", "checked_neg", "checked_next_multiple_of",
    "checked_next_power_of_two", "checked_pow", "checked_rem", "checked_shl", "checked_shr", "clamp", "clone", "cmp",
    "count_ones", "count_zeros", "div", "div_ceil", "div_euclid", "div_floor", "eq", "fmt", "ge", "gt", "hash",
    "ilog", "ilog10", "ilog2", "is_multiple_of", "is_negative", "is_positive", "is_power_of_two", "isqrt", "le",
    "leading_ones", "leading_zeros", "lt", "max", "midpoint", "min", "mul", "ne", "neg", "next_multiple_of",
    "next_power_of_two", "not", "overflowing_add", "overflowing_mul", "overflowing_neg", "overflowing_sub",
    "partial_cmp", "pow", "rem", "rem_euclid", "reverse_bits", "rotate_left", "rotate_right", "saturating_pow",
    "shl", "shr", "signum", "sub", "swap_bytes", "to_be_bytes", "to_bits", "to_le_bytes", "to_ne_bytes", "to_string",
    "trailing_ones", "trailing_zeros", "try_to_vec", "unsigned_abs", "wrapping_neg", "wrapping_pow", "wrapping_rem",
    "wrapping_shl", "wrapping_shr",
];

/// Names a number doesn't have from Rust until a trait is brought in, or that only its type has. A trait from anywhere
/// can give a number a method of one of these, which may write it.
#[rustfmt::skip]
const LOOSE: [&str; 32] = [
    "as_bytes", "as_str", "div_floor", "eq_ignore_ascii_case", "fmt", "hash", "is_ascii", "is_ascii_alphabetic",
    "is_ascii_alphanumeric", "is_ascii_control", "is_ascii_digit", "is_ascii_graphic", "is_ascii_hexdigit",
    "is_ascii_lowercase", "is_ascii_punctuation", "is_ascii_uppercase", "is_ascii_whitespace", "to_ascii_lowercase",
    "to_ascii_uppercase", "to_bits", "add", "bitand", "bitor", "bitxor", "div", "mul", "neg", "not", "rem", "shl",
    "shr", "sub",
];

/// The traits of the last twelve, in that order. Once one is brought in, it comes first.
const OPS: [&str; 12] = [
    "Add", "BitAnd", "BitOr", "BitXor", "Div", "Mul", "Neg", "Not", "Rem", "Shl", "Shr", "Sub",
];

/// Those only a number that can go below zero has, and those only one that can't.
#[rustfmt::skip]
const SIGNED: [&str; 23] = [
    "abs", "cast_unsigned", "checked_abs", "checked_add_unsigned", "checked_isqrt", "checked_sub_unsigned",
    "is_negative", "is_positive", "overflowing_abs", "overflowing_add_unsigned", "overflowing_sub_unsigned",
    "saturating_abs", "saturating_add_unsigned", "saturating_neg", "saturating_sub_unsigned", "signum", "strict_abs",
    "strict_add_unsigned", "strict_sub_unsigned", "unsigned_abs", "wrapping_abs", "wrapping_add_unsigned",
    "wrapping_sub_unsigned",
];
#[rustfmt::skip]
const UNSIGNED: [&str; 24] = [
    "bit_width", "borrowing_sub", "carrying_add", "carrying_mul", "carrying_mul_add", "cast_signed",
    "checked_add_signed", "checked_next_multiple_of", "checked_next_power_of_two", "checked_signed_diff",
    "checked_sub_signed", "div_ceil", "is_multiple_of", "is_power_of_two", "next_multiple_of", "next_power_of_two",
    "overflowing_add_signed", "overflowing_sub_signed", "saturating_add_signed", "saturating_sub_signed",
    "strict_add_signed", "strict_sub_signed", "wrapping_add_signed", "wrapping_sub_signed",
];

/// What `known` follows of those every number has.
#[rustfmt::skip]
const FOLLOWED: [&str; 18] = [
    "checked_add", "checked_sub", "checked_mul", "checked_div", "saturating_add", "saturating_sub", "saturating_mul",
    "saturating_div", "wrapping_add", "wrapping_sub", "wrapping_mul", "wrapping_div", "min", "max", "clone", "into",
    "try_into", "to_owned",
];

/// A value by its name and its type, in a function that Rust runs by itself.
#[derive(Debug)]
struct Typed {
    name: String,
    ty: Vec<TokenTree>,
    given: Rc<Given>,
}

/// What an account's type can be written in: `&mut Box<Account<Loan>>` is a `Loan`.
const AROUND: [&str; 9] = [
    "mut",
    "Account",
    "AccountLoader",
    "Box",
    "InterfaceAccount",
    "LazyAccount",
    "Migration",
    "Ref",
    "RefMut",
];

/// What a type has in it when a value of it can write a number that is somewhere else.
const WRITES: [&str; 9] = [
    "mut",
    "Cell",
    "RefCell",
    "UnsafeCell",
    "OnceCell",
    "NonNull",
    "AtomicPtr",
    "IterMut",
    "RefMut",
];

/// The methods that end with an iterator, and give what came out of it. A closure in any other may be for later.
#[rustfmt::skip]
const TAKES: [&str; 53] = [
    "all", "any", "cmp", "collect", "count", "eq", "find", "find_map", "fold", "for_each", "ge", "gt", "is_none_or",
    "is_ok_and", "is_partitioned", "is_some_and", "is_sorted", "is_sorted_by", "is_sorted_by_key", "last", "le", "len",
    "lt", "map_err", "map_or", "map_or_else", "max", "max_by", "max_by_key", "min", "min_by", "min_by_key", "ne",
    "next", "next_back", "nth", "nth_back", "partial_cmp", "partition", "position", "product", "reduce", "rfind",
    "rfold", "rposition", "size_hint", "sum", "try_fold", "try_for_each", "unwrap_or_else", "unzip", "retain",
    "try_collect",
];

/// The rest of Rust's own methods that call what they are given before they are done: `xs.sort_by(..)`.
#[rustfmt::skip]
const NOW: [&str; 60] = [
    "and_modify", "and_then", "binary_search_by", "binary_search_by_key", "call_once", "call_once_force",
    "cmp_by", "eq_by", "fetch_update", "fill_with", "get_mut_or_init", "get_or_init",
    "get_or_insert_with", "get_or_try_init", "inspect_err", "is_err_and", "map_addr", "map_break",
    "map_continue", "map_or_default", "next_if", "next_if_map", "ok_or_else", "or_else",
    "or_insert_with", "or_insert_with_key", "partial_cmp_by", "partition_dedup_by", "partition_dedup_by_key", "partition_point",
    "pop_back_if", "pop_front_if", "pop_if", "replace_with", "resize_with", "retain_mut",
    "rsplit_once", "select_nth_unstable_by", "select_nth_unstable_by_key", "sort_by", "sort_by_cached_key", "sort_by_key",
    "sort_unstable_by", "sort_unstable_by_key", "split_once", "take_if", "then", "then_with",
    "trim_end_matches", "trim_matches", "trim_start_matches", "try_find", "try_map", "try_reduce",
    "try_rfold", "try_update", "try_with", "with_borrow", "with_borrow_mut", "zip_with",
];

/// And those whose answer may call it later, `iter.map(..)`. What they are called on never does: `opt` after `opt.map(..)`.
#[rustfmt::skip]
const ANSWERS: [&str; 22] = [
    "chunk_by", "chunk_by_mut", "dedup_by", "dedup_by_key", "extract_if", "filter",
    "filter_map", "flat_map", "inspect", "intersperse_with", "map", "map_ok",
    "map_while", "map_windows", "scan", "skip_while", "split", "split_inclusive",
    "split_mut", "splitn", "take_while", "update",
];

/// The functions of Rust's own that are done with what they call when they are: `core::array::from_fn(..)`.
/// `core::iter::from_fn` isn't one.
const AT_ONCE: [&str; 6] = [
    "array::from_fn",
    "array::try_from_fn",
    "cmp::max_by",
    "cmp::max_by_key",
    "cmp::min_by",
    "cmp::min_by_key",
];

/// And those that only look through a pointer.
const LOOKS: [&str; 5] = [
    "ptr::read",
    "ptr::read_volatile",
    "ptr::read_unaligned",
    "ptr::eq",
    "ptr::addr_eq",
];

/// How the names of the methods start or end that move a pointer along.
const ALONG: [&str; 7] = ["add", "sub", "offset", "map_addr", "with_addr", "mask", "cast_mut"];

/// What makes a pointer out of a number.
const MADE_UP: [&str; 5] = [
    "with_exposed_provenance_mut",
    "with_exposed_provenance",
    "from_exposed_addr_mut",
    "from_exposed_addr",
    "transmute",
];

fn tokens(t: &Type) -> Vec<TokenTree> {
    quote::ToTokens::to_token_stream(t).into_iter().collect()
}

/// Every piece of a path by itself: in `Loan::try_deserialize` the type is not the name at the end.
fn apart(func: &Expr) -> proc_macro2::TokenStream {
    let Expr::Path(p) = body::bare(func) else {
        return Default::default();
    };
    let (of, all) = (p.qself.iter().map(|q| &q.ty), p.path.segments.iter());
    quote::quote!(#(#of,)* #(#all,)*)
}

/// What is in the names of the functions that make an account out of its bytes, in Anchor, borsh and bytemuck.
const OPENS: [&str; 9] = [
    "try_from",
    "deserial",
    "from_bytes",
    "from_slice",
    "unpack",
    "cast",
    "transmute",
    "from_account",
    "load",
];

/// How far along the steps of a closure are, the time they are done again.
struct Shift {
    from: usize,
    by: usize,
}

impl Shift {
    /// What was read before the closure ran is as old as it was.
    fn time(&self, order: usize) -> usize {
        if order < self.from {
            return order;
        }
        order + self.by
    }

    fn tests(&self, all: &[Test]) -> Vec<Test> {
        let one = |t: &Test| Test {
            reads: t.reads.iter().map(|(f, o)| (f.clone(), self.time(*o))).collect(),
            sides: t.sides.iter().map(|s| self.tests(s)).collect(),
            ..t.clone()
        };
        all.iter().map(one).collect()
    }
}

impl<'w> Reader<'w> {
    fn next(&mut self) -> usize {
        self.order += 1;
        self.order
    }

    fn account(&self, name: &str) -> Option<Val> {
        let a = self.table?.accounts.iter().find(|a| a.name == name)?;
        let data = a.data.clone().filter(|d| self.world.data_fields.contains_key(d))?;
        Some(Val::thing(Thing::Account(a.name.clone(), data)))
    }

    fn local(&self, name: &str) -> Option<&Val> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    /// The name an expression starts from: `pair` of `pair.0[1]`. What `*r` stands for is somewhere else, and what
    /// `*cell.borrow_mut()` does is in the cell.
    fn starts(&self, e: &Expr) -> Option<&Val> {
        match e {
            Expr::Field(f) => self.starts(&f.base),
            Expr::Index(i) => self.starts(&i.expr),
            Expr::MethodCall(m) => self.starts(&m.receiver),
            Expr::Try(t) => self.starts(&t.expr),
            Expr::Paren(p) => self.starts(&p.expr),
            Expr::Group(g) => self.starts(&g.expr),
            Expr::Reference(r) => self.starts(&r.expr),
            Expr::Unary(u) if !matches!(body::bare(&u.expr), Expr::Path(_)) => self.starts(&u.expr),
            _ => self.local(&name_of(e)?),
        }
    }

    /// Any of `what` may be behind `to` from here on, and in the name `from` starts with.
    fn stored(&mut self, from: Option<&Expr>, to: &Val, what: &[&Val]) {
        let mut later = vec![];
        what.iter().for_each(|v| more(&mut later, &v.later));
        // a copy of an account is not a way to write it
        let what = what.iter().filter(|v| v.copied.is_none());
        let what: BTreeSet<_> = what.flat_map(|v| v.reach()).collect();
        if what.is_empty() && later.is_empty() {
            return;
        }
        let mut names = to.names.clone();
        if let Some(v) = from.and_then(|e| self.starts(e)) {
            names.extend(v.names.iter().chain(&v.at));
        }
        for at in names {
            if !later.is_empty() {
                more(self.kept.entry(at).or_default(), &later);
            }
            if what.is_empty() {
                continue;
            }
            self.put_in.entry(at).or_default().extend(what.iter().cloned());
        }
    }

    /// What a name stands for by now, with what was put in it.
    fn by_now(&self, v: &Val) -> Val {
        if matches!(v.thing, Thing::Closure(_) | Thing::Ctx | Thing::Accounts) {
            return v.clone();
        }
        let had = v.reach();
        let all = v.at.iter().chain(&v.names).filter_map(|at| self.put_in.get(at));
        let more: BTreeSet<_> = all.flatten().filter(|a| !had.contains(a)).cloned().collect();
        let mut now = match more.is_empty() {
            true => v.clone(),
            false => Val::blur([v]),
        };
        now.holds.extend(more);
        for at in v.at.iter().chain(&v.names) {
            self::more(&mut now.later, self.kept.get(at).map_or(&[], Vec::as_slice));
        }
        if now.given() {
            now.names.extend(v.at);
        }
        now
    }

    fn bind(&mut self, p: &Pat, v: Val) {
        match p {
            Pat::Ident(i) if i.subpat.is_none() => {
                let mut v = if i.mutability.is_some() {
                    v.loose().some(true)
                } else {
                    v
                };
                if v.shared || !v.lent.is_empty() || i.by_ref.is_some() {
                    v = v.some(true);
                }
                for t in &mut v.terms {
                    self.names_given += 1;
                    t.same.get_or_insert(format!("{}", self.names_given));
                }
                if i.by_ref.is_some() && i.mutability.is_some() {
                    v.lent.extend(Self::target(&v));
                    self.lends(&v.lent);
                    (v.copied, v.shared) = (None, false);
                }
                if let Thing::Account(name, _) = &mut v.thing {
                    if name.starts_with('\0') {
                        name.insert_str(0, &i.ident.to_string());
                    }
                }
                v.at = Some(at(i.ident.span()));
                self.scopes.last_mut().unwrap().insert(i.ident.to_string(), v);
            }
            Pat::Type(t) => {
                let v = self.said(v, &t.ty);
                let below = v.signed() || signed(&t.ty);
                let v = self.pointed(v, &t.ty);
                self.bind(&t.pat, v.sign(below))
            }
            Pat::Paren(x) => self.bind(&x.pat, v),
            Pat::Reference(r) => self.bind(&r.pat, v),
            // Some(loan), Ok(loan)
            Pat::TupleStruct(t)
                if t.elems.len() == 1 && matches!(asks(p, self.world.macros), Asks::Full) && v.given() =>
            {
                self.bind(&t.elems[0], v.opened())
            }
            // Loan { collateral, .. }, and every account by its name
            Pat::Struct(s) if v.given() => {
                for f in &s.fields {
                    let name = match &f.member {
                        Member::Named(m) => m.to_string(),
                        Member::Unnamed(i) => i.index.to_string(),
                    };
                    let mut part = self.part(v.clone(), name);
                    if !v.shared && v.copied.is_none() {
                        part.lent.extend(Self::target(&part));
                        self.lends(&part.lent);
                    }
                    self.bind(&f.pat, part);
                }
            }
            _ => {
                let mut names = vec![];
                bound(p, &mut names);
                let part = Val::blur([&v]);
                let scope = self.scopes.last_mut().unwrap();
                let at = Some(at(p.span()));
                scope.extend(names.into_iter().map(|(n, _)| (n, Val { at, ..part.clone() })));
            }
        }
    }

    /// The account of the program's that is named in some tokens: `Loan` in `Account::<'info, Loan>::try_from`.
    fn data_in(&self, t: proc_macro2::TokenStream) -> Option<String> {
        let real = self.world.types.real(&t.into_iter().collect::<Vec<_>>(), &[]).ty;
        let mut all = types::names(&real);
        all.reverse();
        all.into_iter().find(|n| self.world.data_fields.contains_key(n))
    }

    /// `v` with its type written next to it: `let loan: Account<Loan> = Account::try_from(info)?;`
    fn said(&self, v: Val, ty: &impl quote::ToTokens) -> Val {
        match v.opened.clone().zip(self.data_in(ty.to_token_stream())) {
            Some((name, data)) => Val {
                thing: Thing::Account(name, data),
                opened: None,
                ..v
            },
            None => v,
        }
    }

    /// What a call gives that makes an account out of bytes: one that is not in the instruction's list, whatever
    /// else is known of it. `with`: where its type would be written, in the call.
    fn may_open(&self, name: &str, with: &impl quote::ToTokens, at: Span, v: Val) -> Val {
        if !OPENS.iter().any(|o| name.contains(o)) {
            return v;
        }
        let (at, call) = (at.start(), self.calls.last().map_or(0, |c| c.1));
        let v = Val {
            opened: Some(format!("\0{}:{}:{call}", at.line, at.column)),
            ..v
        };
        self.said(v, with)
    }

    fn lends(&self, fields: &BTreeSet<Field>) {
        let new = fields.iter().map(|f| (f.data.clone(), f.name.clone()));
        self.world.lent.all.borrow_mut().extend(new);
    }

    /// How many `*`, `&` and names of a type come before its last, when it is a pointer: `*mut u64` is 1 deep.
    fn pointer(&self, t: &Type) -> Option<usize> {
        let real = self.world.types.real(&tokens(t), &[]).ty;
        let mark = |t: &TokenTree, c| matches!(t, TokenTree::Punct(p) if p.as_char() == c);
        let first = real.first().is_some_and(|t| mark(t, '*'));
        first.then(|| real.iter().filter(|t| mark(t, '*') || mark(t, '&')).count())
    }

    /// `let p: *mut u64 = &mut loan.debt;`
    fn pointed(&self, v: Val, t: &Type) -> Val {
        let raw = v.raw || (v.given() && self.pointer(t).is_some());
        Val { raw, ..v }
    }

    /// A pointer to nobody knows what: made from a number, or moved along from another.
    fn astray() -> Val {
        Val {
            holds: BTreeSet::from([ALL]),
            raw: true,
            ..Val::named(String::new())
        }
    }

    /// Read `f`, and keep what it did for where that is run.
    fn put_off(&mut self, gives: bool, f: impl FnOnce(&mut Self) -> Val) -> Val {
        let (from, first) = (self.order, self.facts.steps.len());
        let mut v = f(self);
        let steps = &self.facts.steps[first..];
        if moves(steps) {
            v.later.push(Rc::new(Later {
                steps: steps.to_vec(),
                from,
                to: self.order,
                gives,
            }));
        }
        v
    }

    /// `v` is called, or asked for its next one: what was put off is done now, as often as anybody likes.
    fn runs(&mut self, v: &Val) {
        for l in v.later.clone() {
            self.steps += 1;
            let shift = Shift {
                from: l.from,
                by: self.order - l.from,
            };
            self.order += l.to - l.from;
            let steps = self.anew(&l.steps, &shift);
            self.branch(&Val::named(String::new()), vec![steps, vec![]]);
        }
    }

    /// The same steps at another time.
    fn anew(&mut self, steps: &[Step], shift: &Shift) -> Vec<Step> {
        self.steps += steps.len();
        if self.steps > MANY {
            self.facts.lost = true;
            return vec![];
        }
        let mut out = Vec::with_capacity(steps.len());
        for s in steps {
            out.push(match s {
                Step::Move(i) => {
                    let mut m = self.facts.moves[*i].clone();
                    m.order = shift.time(m.order);
                    self.facts.moves.push(m);
                    Step::Move(self.facts.moves.len() - 1)
                }
                Step::Check(i) => {
                    let mut c = self.facts.checks[*i].clone();
                    c.order = shift.time(c.order);
                    c.tests = shift.tests(&c.tests);
                    self.facts.checks.push(c);
                    Step::Check(self.facts.checks.len() - 1)
                }
                Step::Known(tests) => Step::Known(shift.tests(tests)),
                Step::Branch { ways, asked, on } => Step::Branch {
                    ways: ways.iter().map(|w| self.anew(w, shift)).collect(),
                    asked: *asked,
                    on: on.clone(),
                },
                Step::Loop {
                    body,
                    asked,
                    endless,
                    at,
                } => Step::Loop {
                    body: self.anew(body, shift),
                    asked: *asked,
                    endless: *endless,
                    at: *at,
                },
                Step::Labelled(at, body) => Step::Labelled(*at, self.anew(body, shift)),
                Step::Call(id, body, passed) => Step::Call(*id, self.anew(body, shift), *passed),
                s => s.clone(),
            });
        }
        out
    }

    fn func(&self, i: usize) -> Rc<Func> {
        self.inner[i - self.funcs.len()].0.clone()
    }

    fn home(&self, i: usize) -> Home {
        match self.funcs.get(i) {
            Some(f) => f.home.clone(),
            None => self.func(i).home.clone(),
        }
    }

    /// A field's type, when it is one name.
    fn typed(&self, f: &Field) -> Option<&str> {
        let ty = self.world.data_fields.get(&f.data)?.get(&f.name)?;
        Some(ty.as_str())
    }

    /// Whether a field is one of Rust's whole numbers, or money, which is one.
    fn number_field(&self, f: &Field) -> bool {
        self.typed(f).is_some_and(|t| {
            let digits = t.strip_prefix(['u', 'i']);
            let whole = digits.is_some_and(|n| matches!(n, "8" | "16" | "32" | "64" | "128" | "size"));
            whole || t == "Bps" || self.world.units.contains_key(t)
        })
    }

    /// Whether a method of this name on a number is Rust's own whatever other traits there are. That is so on the number
    /// itself, where Rust looks for one that takes it by value first. On a `&mut` to it, a trait's `&mut self` comes
    /// before all of Rust's.
    fn rusts_on(&self, f: &Field, name: &str) -> bool {
        let signed = self.typed(f).is_some_and(|t| t.starts_with('i'));
        let op = LOOSE.iter().position(|n| *n == name);
        let trait_of = op
            .and_then(|i| (i + OPS.len()).checked_sub(LOOSE.len()))
            .map(|i| OPS[i]);
        let has = match op {
            Some(_) => trait_of.is_some_and(|t| self.world.macros.from_standard(t)),
            None if signed => !UNSIGNED.contains(&name),
            None => !SIGNED.contains(&name),
        };
        let all = [&READS[..], &FOLLOWED].iter().any(|l| l.contains(&name)) || shift::of_numbers(name);
        has && all
    }

    /// Whether an expression is the field itself, and not a `&mut` to it that is kept under some name.
    fn is_place(&mut self, f: &Field, e: &Expr) -> bool {
        match e {
            Expr::Paren(p) => self.is_place(f, &p.expr),
            Expr::Group(g) => self.is_place(f, &g.expr),
            Expr::Macro(m) => macro_name(&m.mac) == "get",
            Expr::Field(m) => {
                let named = matches!(&m.member, syn::Member::Named(n) if *n == f.name);
                let (of, _) = self.aside(|me| me.eval(&m.base));
                named && matches!(&of.thing, Thing::Account(_, d) if *d == f.data)
            }
            _ => false,
        }
    }

    /// Every function a path or a method call can mean: the program's, and what a block's `impl` and `mod` hold.
    fn whole(&self) -> impl Iterator<Item = (usize, &Func)> {
        let inner = self.inner.iter().map(|(f, _)| &**f);
        self.funcs
            .iter()
            .chain(inner)
            .enumerate()
            .filter(|(i, _)| *i < self.funcs.len() || !self.met.values().any(|m| m == i))
    }

    /// The functions written in a block, which are there from its first line to its last.
    fn meet(&mut self, b: &Block) {
        let here = self.calls.last().map(|(i, _)| self.home(*i)).unwrap_or_default();
        let mut names = HashMap::new();
        let mut new = vec![];
        for s in &b.stmts {
            let Stmt::Item(item) = s else { continue };
            let at = item.span().start();
            let bare = body::call_name(item);
            let mut found = vec![];
            if let (Some(name), Some(i)) = (&bare, self.met.get(&(at.line, at.column))) {
                names.insert(name.clone(), *i);
                continue;
            }
            if bare.is_none() && !self.seen.insert((at.line, at.column)) {
                continue;
            }
            functions(again(item), &here.module, &mut found);
            for f in found {
                let i = self.funcs.len() + self.inner.len();
                if bare.is_some() {
                    self.met.insert((at.line, at.column), i);
                    names.insert(f.name.clone(), i);
                }
                self.inner.push((Rc::new(f), vec![]));
                new.push(i - self.funcs.len());
            }
        }
        self.names.push(names);
        for i in &new {
            self.inner[*i].1 = self.names.clone();
        }
        for i in new {
            let f = self.inner[i].0.clone();
            if f.given.as_ref().is_some_and(|g| !self.world.macros.own_trait(&g.path)) {
                let facts = self.alone(self.funcs.len() + i);
                self.facts.apart.push((f, facts));
            }
        }
    }

    fn block(&mut self, b: &Block) -> Val {
        let tail = take(&mut self.tail);
        let since = self.since.len();
        self.meet(b);
        self.scopes.push(HashMap::new());
        let mut last = Val::named(String::new());
        for s in &b.stmts {
            last = match s {
                Stmt::Local(l) => self.bound_to(l),
                Stmt::Expr(e, Some(_)) => {
                    let v = self.eval(e);
                    if v.vouched {
                        self.check(&v, e.span(), How::Always);
                    }
                    Val::named(String::new())
                }
                Stmt::Expr(e, None) => self.given(e, tail),
                Stmt::Macro(m) => {
                    let v = self.mac(&m.mac);
                    if tail && m.semi_token.is_none() && macro_name(&m.mac) == "err" {
                        self.facts.steps.push(Step::Fail);
                    }
                    v
                }
                Stmt::Item(_) => Val::named(String::new()),
            };
        }
        self.since.truncate(since);
        self.scopes.pop();
        self.names.pop();
        last
    }

    /// `let pattern = value;`
    fn bound_to(&mut self, l: &syn::Local) -> Val {
        let v = match &l.init {
            Some(i) => {
                let v = match &*i.expr {
                    Expr::Closure(c) => {
                        self.closures.push(Rc::new(again(c)));
                        Val::thing(Thing::Closure(self.closures.len() - 1))
                    }
                    e => self.eval(e),
                };
                if let Some((_, other)) = &i.diverge {
                    // `let Some(left) = a.checked_sub(b) else { return .. }` stops when b is more than a
                    let some = self.matched(&l.pat, &v);
                    let held = self.note(&some, i.expr.span(), How::Always);
                    let (_, otherwise) = self.aside(|me| me.eval(other));
                    match some.fixed {
                        // only one side ever runs
                        Some(Fixed::Is(true)) => {}
                        Some(_) => self.facts.steps.extend(otherwise),
                        None => {
                            let on = if v.fixed.is_some() { &some } else { &v };
                            self.branch(on, vec![vec![Step::Check(held)], otherwise]);
                        }
                    }
                }
                v
            }
            None => Val::named(String::new()),
        };
        self.bind(&l.pat, v);
        Val::named(String::new())
    }

    /// `a.b` with `a` an account of the instruction, as `get!`, `set!` and `add!` read it.
    fn in_accounts(&mut self, e: &Expr) -> Val {
        let names: Vec<String> = self
            .table
            .iter()
            .flat_map(|t| t.accounts.iter().map(|a| a.name.clone()))
            .collect();
        let scope = names
            .into_iter()
            .map(|n| {
                let v = self.account(&n).unwrap_or_else(|| Val::named(n.clone()));
                (n, v)
            })
            .collect();
        self.scopes.push(scope);
        let v = self.eval(e);
        self.scopes.pop();
        v
    }

    fn check(&mut self, v: &Val, at: Span, how: How) {
        let held = self.note(v, at, how);
        self.facts.steps.push(Step::Check(held));
    }

    /// Write down a condition the instruction stops on, for the caller to place among the steps.
    fn note(&mut self, v: &Val, at: Span, how: How) -> usize {
        let order = self.next();
        self.facts.checks.push(Check {
            order,
            tests: v.holds(),
            line: at.start().line,
            how,
        });
        self.facts.checks.len() - 1
    }

    /// It stops here, `how`, unless there is something in `v`: `v?`, `v.unwrap()`.
    fn opens(&mut self, v: &Val, at: Span, how: How) -> Val {
        let passed = self.passed(v);
        let why = match &v.full {
            Some(t) if passed => t.clone(),
            None if passed => vec![],
            _ => self.why(v),
        };
        if !why.is_empty() {
            let tests = Val {
                tests: why,
                ..Val::blur([v])
            };
            self.check(&tests, at, how);
        }
        v.clone().opened()
    }

    /// The error of the call that gave `v` is passed on, so what that call checks is checked. Only the last one: what
    /// moves between a call and its `?` is not what it looked at.
    fn passed(&mut self, v: &Val) -> bool {
        let Some(id) = v.call else { return false };
        for s in self.facts.steps.iter_mut().rev() {
            match s {
                Step::Call(i, _, passed) | Step::Again(i, passed) if *i == id => {
                    *passed = true;
                    return true;
                }
                s if s.still() => {}
                _ => return false,
            }
        }
        false
    }

    /// Everything that has to hold for there to be something in `v`, as far as that is known.
    fn why(&self, v: &Val) -> Vec<Test> {
        let mut all = v.full.clone().unwrap_or_default();
        let made = self.facts.steps.iter().rev().find_map(|s| match s {
            Step::Call(i, inside, _) if Some(*i) == v.call => Some(inside),
            _ => None,
        });
        if let Some(inside) = made {
            all.extend(self.held(inside).0.unwrap_or_else(|| vec![Test::never()]));
        }
        if size(&all) > LONG {
            all.clear();
        }
        all
    }

    /// What holds once these steps have ended without an error, or nothing when they can't, and whether they always
    /// run to the last one.
    fn held(&self, steps: &[Step]) -> (Option<Vec<Test>>, bool) {
        let mut all = vec![];
        for s in steps {
            match s {
                Step::Check(i) => all.extend(self.facts.checks[*i].tests.iter().cloned()),
                Step::Known(t) => all.extend(aimed(t.clone())),
                Step::Call(_, inside, true) => match self.held(inside).0 {
                    Some(t) => all.extend(t),
                    None => return (None, false),
                },
                Step::Branch { ways, .. } => {
                    let each: Vec<_> = ways.iter().map(|w| self.held(w)).collect();
                    let sides: Vec<_> = each.iter().filter_map(|e| e.0.clone()).collect();
                    if sides.is_empty() {
                        return (None, false);
                    }
                    all.push(either(sides));
                    if each.iter().any(|e| e.0.is_some() && !e.1) {
                        return (Some(all), false);
                    }
                }
                Step::Loop { body, .. } if !body.iter().all(Step::still) => return (Some(all), false),
                Step::Loop { .. } | Step::Move(_) | Step::Again(..) | Step::Call(_, _, false) => {}
                Step::Labelled(_, body) => match self.held(body) {
                    (Some(t), true) => all.extend(t),
                    (Some(_), false) => return (Some(all), false),
                    (None, _) => return (None, false),
                },
                Step::Return | Step::Jump(..) => return (Some(all), false),
                Step::Fail | Step::Panic => return (None, false),
            }
            if size(&all) > LONG {
                all.clear();
            }
        }
        (Some(all), true)
    }

    /// The condition that there is something in `v`: `v.is_some()`.
    fn filled(&self, v: &Val) -> Val {
        let mut tests = self.why(v);
        if tests.is_empty() {
            tests.push(Test::nothing());
        }
        // what a helper looked at to answer `Ok(())` isn't in the `()`
        let mut out = Val::blur([v]);
        tests.iter().for_each(|t| merge(&mut out.reads, &t.reads));
        Val { tests, ..out }
    }

    /// A number the code spells out, next to patterns that name a constant: which one it goes into turns on what that is.
    fn turns<'p>(&self, v: Val, all: impl IntoIterator<Item = &'p Pat>) -> Val {
        let named = |p: &Pat| {
            let mut words = HashSet::new();
            body::words(quote::ToTokens::to_token_stream(p), &mut words);
            words.iter().any(|w| self.world.macros.value(w))
        };
        if v.fixed.is_none() || !all.into_iter().any(named) {
            return v;
        }
        let term = Term {
            unread: true,
            ..Term::default()
        };
        Val {
            fixed: None,
            terms: vec![term],
            ..v
        }
    }

    /// The condition that `v` goes into this pattern.
    fn matched(&self, p: &Pat, v: &Val) -> Val {
        if let Some(goes) = v.fixed.and_then(|f| f.goes(p, self.world)) {
            return Val {
                fixed: Some(Fixed::Is(goes)),
                tests: vec![if goes { Test::nothing() } else { Test::never() }],
                ..Val::blur([v])
            };
        }
        let v = &self.turns(v.clone(), [p]);
        let says = |tests| Val {
            tests,
            ..Val::blur([v])
        };
        match asks(p, self.world.macros) {
            Asks::Nothing => says(vec![Test::nothing()]),
            Asks::Full => self.filled(v),
            Asks::Empty => not(&self.filled(v)),
            Asks::Else if v.full.is_some() || v.call.is_some() => says(vec![Test::nothing()]),
            Asks::Else => says(vec![]),
        }
    }

    /// `f`, and the steps it took, which are not in the list yet.
    fn aside<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> (T, Vec<Step>) {
        let before = take(&mut self.facts.steps);
        let v = f(self);
        (v, replace(&mut self.facts.steps, before))
    }

    fn branch(&mut self, on: &Val, ways: Vec<Vec<Step>>) {
        self.facts.steps.push(Step::Branch {
            ways,
            asked: on.open(),
            on: on.reads.clone(),
        });
    }

    /// What a block or an arm comes to. When that is what the function gives back, `tail`, an `Err(..)` there ends
    /// it, and the error of a call is passed on.
    fn given(&mut self, e: &Expr, tail: bool) -> Val {
        self.tail = tail;
        let mut v = self.eval(e);
        self.tail = false;
        if tail && !self.since.is_empty() {
            let known: Vec<Test> = self.since.iter().flat_map(Val::holds).collect();
            if v.fixed.is_none() {
                v.tests = [v.holds(), known.clone()].concat();
            }
            v.full = v.full.map(|t| [t, aimed(known)].concat());
        }
        if tail {
            if is_err(e) {
                self.facts.steps.push(Step::Fail);
            }
            self.passed(&v);
        }
        v
    }

    /// The field an expression is, if it is one.
    fn target(v: &Val) -> Option<Field> {
        match v.terms.as_slice() {
            [t] if !t.minus => t.pure.clone(),
            _ => None,
        }
    }

    /// `field` becomes `now`: up, down, or one of the two.
    fn write(&mut self, field: Field, now: Val, at: (usize, usize, usize)) {
        let mut by = now.clone();
        // set to zero it goes down, `x = x - n` says which way, and `x = n` can be either
        let mut either = false;
        let mut old = false;
        if !now.terms.is_empty() {
            let me = |t: &Term| !t.minus && t.pure.as_ref() == Some(&field);
            match by.terms.iter().position(me) {
                Some(me) => {
                    old = by.terms.remove(me).same.is_some();
                    let Some(down) = by.terms.first().map(|t| t.minus) else {
                        return;
                    };
                    either = by.terms.iter().any(|t| t.minus != down);
                }
                None => either = true,
            }
        }
        let late = old && {
            let read = now.reads.get(&field).copied().unwrap_or(0);
            (self.facts.moves.iter()).any(|m| m.field == field && m.order >= read)
        };
        by.reads = (by.terms.iter())
            .flat_map(|t| t.fields.keys().map(|f| (f.clone(), self.order)))
            .collect();
        let lowers = by.terms.first().is_none_or(|t| t.minus);
        if either {
            self.moved(field.clone(), !lowers, by.clone(), at);
            self.facts.moves.last_mut().expect("just moved").either = true;
        }
        self.moved(field, lowers, by, at);
        let last = self.facts.moves.last_mut().expect("just moved");
        (last.either, last.old, last.late) = (either, old, late);
    }

    fn moved(&mut self, field: Field, lowers: bool, by: Val, at: (usize, usize, usize)) {
        let order = self.next();
        self.facts.steps.push(Step::Move(self.facts.moves.len()));
        self.facts.moves.push(Move {
            order,
            field,
            lowers,
            by,
            at,
            unread: None,
            over: false,
            either: false,
            old: false,
            late: false,
        });
    }

    /// `who` is code of this program that can't be read, and these accounts are in its reach.
    fn unread(&mut self, who: &str, accounts: impl IntoIterator<Item = (String, String)>, at: Span) {
        for (account, data) in accounts {
            let names: BTreeSet<String> = (self.world.data_fields.get(&data).into_iter())
                .flat_map(|f| f.keys().cloned())
                .collect();
            let field = |name| Field {
                account: account.clone(),
                data: data.clone(),
                name,
            };
            self.written(who, names.into_iter().map(field).collect(), at);
        }
    }

    /// What a function that Rust can run without a call does, read by itself. What it gives back goes nowhere, so an
    /// error it ends with stops nothing.
    fn alone(&mut self, i: usize) -> Facts {
        let inner = (i >= self.funcs.len()).then(|| self.func(i));
        let f = inner.as_deref().unwrap_or_else(|| &self.funcs[i]);
        let Some(given) = f.given.clone() else {
            return Facts::default();
        };
        let me = f
            .self_ty
            .is_some()
            .then(|| self.typed_by("self", tokens(&given.to), &given));
        let args: Vec<Val> = (f.params.iter())
            .enumerate()
            .map(|(n, (p, t))| {
                let mut names = vec![];
                bound(p, &mut names);
                let name = names.pop().map_or_else(|| n.to_string(), |n| n.0);
                self.typed_by(&name, tokens(t), &given)
            })
            .collect();
        let calls = take(&mut self.calls);
        let facts = take(&mut self.facts);
        let (tail, open) = (self.tail, take(&mut self.open));
        self.enter(i, me, args);
        (self.tail, self.open, self.calls) = (tail, open, calls);
        replace(&mut self.facts, facts)
    }

    /// Something of this type: one of the program's accounts, or a value that may have some of them in it.
    fn typed_by(&self, name: &str, mut ty: Vec<TokenTree>, given: &Rc<Given>) -> Val {
        let types = self.world.types;
        let mut deep = types.deep(&ty);
        if deep.contains("Self") {
            ty = tokens(&given.to);
            deep.extend(types.deep(&ty));
        }
        let real = types.real(&ty, &[]);
        let all = types::names(&real.ty);
        let named = |data: &String| (format!("{data}\0{name}"), data.clone());
        let mut left = all.iter().filter(|n| !AROUND.contains(&n.as_str()));
        if let (Some(data), None) = (left.next(), left.next()) {
            if self.world.data_fields.contains_key(data) {
                let (name, data) = named(data);
                return Val::thing(Thing::Account(name, data));
            }
        }
        // the lists of accounts that are in it
        for t in self
            .world
            .tables
            .iter()
            .filter(|t| deep.contains(&t.name))
            .collect::<Vec<_>>()
        {
            deep.extend(t.accounts.iter().filter_map(|a| a.data.clone()));
        }
        let any = given.any || real.lost || ["dyn", "impl", "Context"].iter().any(|w| deep.contains(*w));
        let mut v = Val::named(format!("${name}"));
        v.typed = Some(Rc::new(Typed {
            name: name.to_string(),
            ty,
            given: given.clone(),
        }));
        v.holds = (self.world.data_fields.keys())
            .filter(|d| any || deep.contains(*d))
            .map(named)
            .collect();
        // `p: &mut u64` is any field of that type that something was given a `&mut` to
        if any || deep.iter().any(|n| WRITES.contains(&n.as_str())) {
            self.world.lent.asked.set(true);
            let any = any || deep.iter().any(|n| matches!(n.as_str(), "u8" | "c_void"));
            for (data, field) in &*self.world.lent.all.borrow() {
                let ty = self.world.data_fields.get(data).and_then(|f| f.get(field));
                if any || ty.is_none_or(|t| t.is_empty() || deep.contains(t)) {
                    v.lent.insert(Field {
                        account: named(data).0,
                        data: data.clone(),
                        name: field.clone(),
                    });
                }
            }
        }
        v
    }

    /// The accounts behind a value, each by its name.
    fn behind(&self, v: &Val) -> BTreeSet<(String, String)> {
        let mut all = v.reach();
        if all.remove(&ALL) {
            all.extend(self.accounts());
            // read by itself, it can be any there is
            if self.table.is_none() {
                let data = self.world.data_fields.keys();
                all.extend(data.map(|d| (format!("{d}\0pointer"), d.clone())));
            }
        }
        all
    }

    /// Something else is put in the place of a whole account: `*loan = Loan { .. }`. `now` is what its fields are set
    /// to, where that is spelled out, and what the rest of them come from.
    fn replaced(&mut self, to: &Val, now: Option<Whole>, at: Span) {
        let all = self.behind(to);
        let one = matches!(to.thing, Thing::Account(..)) && all.len() == 1;
        for (account, data) in all {
            let field = |name: &String| Field {
                account: account.clone(),
                data: data.clone(),
                name: name.clone(),
            };
            let names = self.world.data_fields.get(&data).into_iter().flat_map(|f| f.keys());
            let mut rest: BTreeSet<Field> = names.map(field).collect();
            if let (true, Some(Whole { set, from })) = (one, &now) {
                // `..*loan`: the rest stays as it is
                let mine = |v: &Val| v.thing == to.thing && v.copied.is_none_or(|then| !self.touched(&account, then));
                let stays = from.as_ref().is_none_or(mine);
                for (name, v) in set {
                    rest.remove(&field(name));
                    self.write(field(name), v.clone(), body::place(at, at));
                }
                if stays {
                    continue;
                }
            }
            let first = self.facts.moves.len();
            self.written(&account, rest, at);
            self.facts.moves[first..].iter_mut().for_each(|m| m.over = true);
        }
    }

    /// Whether anything in this account was moved after `then`.
    fn touched(&self, account: &str, then: usize) -> bool {
        self.facts
            .moves
            .iter()
            .any(|m| m.order > then && m.field.account == account)
    }

    /// `Loan { debt: 0, ..old }`, read field by field.
    fn spelled(&mut self, e: &Expr) -> Option<Whole> {
        let Expr::Struct(s) = body::bare(e) else { return None };
        let mut set = vec![];
        for f in &s.fields {
            let name = match &f.member {
                Member::Named(m) => m.to_string(),
                Member::Unnamed(i) => i.index.to_string(),
            };
            set.push((name, self.eval(&f.expr)));
        }
        let from = s.rest.as_ref().map(|r| self.eval(r));
        Some(Whole { set, from })
    }

    /// `(a, b) = (1, 2)`: each place on the left becomes something. `from` is what stands on the right, and `now` what
    /// it comes to.
    fn taken_apart(&mut self, left: &Expr, from: &Expr, now: &Val) {
        let (places, values) = match left {
            Expr::Paren(p) => return self.taken_apart(&p.expr, from, now),
            Expr::Group(g) => return self.taken_apart(&g.expr, from, now),
            Expr::Infer(_) | Expr::Range(_) => return,
            Expr::Struct(s) => return (s.fields.iter()).for_each(|f| self.taken_apart(&f.expr, &f.expr, now)),
            Expr::Tuple(l) => (&l.elems, matches!(from, Expr::Tuple(_)).then_some(from)),
            Expr::Array(l) => (&l.elems, matches!(from, Expr::Array(_)).then_some(from)),
            Expr::Call(l) => (&l.args, None),
            place => {
                // each side by itself where both are written out: read once already, so with nothing new to say
                let now = match std::ptr::eq(from, left) {
                    true => now.clone(),
                    false => self.aside(|me| me.eval(from)).0,
                };
                let target = self.place(place);
                return self.assign(place, now, &target);
            }
        };
        let values = match values {
            Some(Expr::Tuple(t)) => Some(&t.elems),
            Some(Expr::Array(a)) => Some(&a.elems),
            _ => None,
        };
        for (i, p) in places.iter().enumerate() {
            match values.filter(|v| v.len() == places.len()).and_then(|v| v.get(i)) {
                Some(v) => self.taken_apart(p, v, now),
                None => self.taken_apart(p, p, now),
            }
        }
    }

    /// `who` can't be read and may write these fields, up or down.
    fn written(&mut self, who: &str, fields: BTreeSet<Field>, at: Span) {
        for field in fields {
            for lowers in [true, false] {
                self.moved(field.clone(), lowers, Val::named(String::new()), body::place(at, at));
                self.facts.moves.last_mut().expect("just moved").unread = Some(who.to_string());
            }
        }
    }

    /// What a `&mut` points at becomes `now`.
    fn put(&mut self, to: &Val, now: Val, at: Span) {
        match Self::target(to) {
            Some(f) => self.write(f, now, body::place(at, at)),
            None => {
                self.written("this reference", to.lent.clone(), at);
                self.replaced(to, None, at);
            }
        }
    }

    /// The fields any of these can write.
    fn lent(vals: &[Val]) -> BTreeSet<Field> {
        vals.iter().flat_map(|v| v.lent.iter().cloned()).collect()
    }

    /// The accounts in some values: each one handed whole, and all of them with `ctx`.
    fn handed(&self, args: &[Val]) -> BTreeSet<(String, String)> {
        let mut out = BTreeSet::new();
        for a in args {
            match &a.thing {
                Thing::Account(name, data) => {
                    out.insert((name.clone(), data.clone()));
                }
                Thing::Ctx | Thing::Accounts => out.extend(self.accounts()),
                Thing::Value | Thing::Closure(_) => {}
            }
        }
        out
    }

    /// Every account of the instruction with data the program knows.
    fn accounts(&self) -> Vec<(String, String)> {
        (self.table.iter().flat_map(|t| &t.accounts))
            .filter_map(|a| Some((a.name.clone(), a.data.clone()?)))
            .collect()
    }

    /// A macro the program wrote. Its rules are not followed, so what it is given, and what they name, may go anywhere.
    fn own_macro(&mut self, name: &str, m: &syn::Macro) -> Val {
        let vals: Vec<Val> = macro_args(m).iter().map(|a| self.eval(a)).collect();
        let mut words = HashSet::new();
        body::words(m.tokens.clone(), &mut words);
        let reach = self.world.macros.reach(name).unwrap_or_default();
        let named = |f: &String| reach.contains(f.as_str()) || words.contains(f);
        let mut all: BTreeSet<_> = vals.iter().flat_map(|v| self.behind(v)).collect();
        all.extend(
            self.accounts()
                .into_iter()
                .filter(|(_, data)| (self.world.data_fields.get(data).into_iter()).any(|f| f.keys().any(named))),
        );
        self.unread(&format!("{name}!"), all, m.span());
        Val::blur(&vals)
    }

    /// A whole number the code spells out.
    fn number(&mut self, e: &Expr) -> Option<i128> {
        match self.aside(|me| me.eval(e)).0.fixed {
            Some(Fixed::Number(n)) => Some(n),
            _ => None,
        }
    }

    /// How many times a `for` goes round, when the code spells it out.
    fn times(&mut self, over: &Expr) -> Option<i128> {
        match over {
            Expr::Paren(p) => self.times(&p.expr),
            Expr::Group(g) => self.times(&g.expr),
            Expr::Reference(r) => self.times(&r.expr),
            Expr::Array(a) => Some(a.elems.len() as i128),
            Expr::MethodCall(m) if m.args.is_empty() => {
                let same = ["iter", "into_iter", "rev", "enumerate"].contains(&m.method.to_string().as_str());
                same.then(|| self.times(&m.receiver)).flatten()
            }
            Expr::Range(r) => {
                let (from, to) = (self.number(r.start.as_deref()?)?, self.number(r.end.as_deref()?)?);
                let one_more = matches!(r.limits, syn::RangeLimits::Closed(_));
                Some(to.checked_sub(from)?.checked_add(one_more.into())?.max(0))
            }
            _ => None,
        }
    }

    /// A value the code spells out, picked by the conditions around it: `if amount > 5 { check = true; }`.
    fn picked(&self, v: Val) -> Val {
        if v.fixed.is_none() || self.under.is_empty() {
            return v;
        }
        Val::blur(self.under.iter().chain([&v]))
    }

    /// What a `return` in the middle gives back. `return true` holds what the conditions around it do, and after a
    /// `return false` nobody who asked for true goes on.
    fn left(&self, v: Val) -> Val {
        let tests = match v.fixed {
            Some(Fixed::Is(true)) => self.under.iter().flat_map(Val::holds).collect(),
            Some(Fixed::Is(false)) => vec![Test::never()],
            _ => return self.picked(v),
        };
        if self.under.is_empty() {
            return v;
        }
        Val {
            tests,
            ..self.picked(v)
        }
    }

    /// Read `f` where it only runs when `on` says so.
    fn inside<T>(&mut self, on: &Val, f: impl FnOnce(&mut Self) -> T) -> (T, Vec<Step>) {
        self.under.push(on.clone());
        let all = self.aside(f);
        self.under.pop();
        all
    }

    /// One of these, whichever `on` picks.
    fn one_of(on: &Val, all: &[Val]) -> Val {
        // the same account whichever way it went
        if let [first, rest @ ..] = all {
            if matches!(first.thing, Thing::Account(..) | Thing::Accounts | Thing::Ctx)
                && rest
                    .iter()
                    .all(|v| v.thing == first.thing && v.copied == first.copied && v.shared == first.shared)
            {
                let mut one = first.clone().opened();
                one.names.extend(rest.iter().flat_map(|v| &v.names));
                return one;
            }
        }
        if all.iter().any(|v| v.fixed.is_some()) {
            return Val::blur(all.iter().chain([on]));
        }
        Val::blur(all)
    }

    fn assign(&mut self, left: &Expr, mut now: Val, target: &Val) {
        let mut left = left;
        while let Expr::Paren(syn::ExprParen { expr, .. }) | Expr::Group(syn::ExprGroup { expr, .. }) = left {
            left = expr;
        }
        self.stored(Some(left), target, &[&now]);
        // `let mut n = loan.collateral; n -= 1;` leaves the loan alone
        let own = matches!(left, Expr::Path(_)) && target.lent.is_empty();
        if let Some(f) = Self::target(target).filter(|_| !own) {
            self.write(f, now, body::place(left.span(), left.span()));
            return;
        }
        // `*r = x`, with `r` one of several fields or part of something that holds one
        if !matches!(left, Expr::Path(_)) {
            let fields: BTreeSet<Field> = target.lent.union(&target.may).cloned().collect();
            let who = body::written(left).unwrap_or_else(|| "this reference".into());
            self.written(&who, fields, left.span());
            // `ctx.accounts.loan = x` and `*loan = x`, but not `pair.0 = loan`
            if target.thing != Thing::Value || matches!(left, Expr::Unary(_)) {
                self.replaced(target, now.whole.take().map(|w| *w), left.span());
            }
            if target.given() || !target.may.is_empty() {
                return;
            }
        }
        if let Some(name) = name_of(left) {
            let now = self.picked(now);
            if let Some(v) = self.scopes.iter_mut().rev().find_map(|s| s.get_mut(&name)) {
                // another account from here on, or in a branch still the one before
                let at = v.at;
                if v.thing != now.thing && !v.reach().is_empty() {
                    let copies = v.copied.is_some() && now.copied.is_some();
                    *v = Val::blur([&now, &*v]);
                    v.at = at;
                    if copies {
                        v.holds.clear();
                    }
                    return;
                }
                // in a branch the old value may be the one that counts, so what it was read from stays
                *v = now.with_reads(&v.clone()).loose().opened().some(true);
                v.at = at;
            }
        }
    }

    /// `&mut e`.
    fn lend(&mut self, e: &Expr) -> Val {
        let mut v = self.place(e);
        v.deep = v.refs().saturating_sub(stars(e));
        v.lent.extend(Self::target(&v));
        v.lent.extend(take(&mut v.may));
        self.lends(&v.lent);
        v.names.extend(self.starts(e).and_then(|v| v.at));
        v.some(true)
    }

    /// What an expression that is written to stands for: `*r` is still what `r` can write.
    fn place(&mut self, e: &Expr) -> Val {
        match e {
            Expr::Paren(p) => self.place(&p.expr),
            Expr::Group(g) => self.place(&g.expr),
            Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => self.place(&u.expr),
            _ => self.worth(e),
        }
    }

    fn eval(&mut self, e: &Expr) -> Val {
        let mut v = self.worth(e);
        // a number read through a reference is a copy
        let number = match e {
            Expr::Unary(_) | Expr::Binary(_) => true,
            Expr::Cast(_) => !v.raw,
            _ => false,
        };
        if number {
            v.lent.clear();
            v.raw = false;
            if !matches!(e, Expr::Unary(_)) {
                v.names.clear();
            }
        }
        let same = match e {
            Expr::Lit(_) | Expr::Paren(_) | Expr::Group(_) | Expr::Path(_) | Expr::Binary(_) => true,
            Expr::Field(_) | Expr::Cast(_) | Expr::MethodCall(_) | Expr::Try(_) | Expr::Assign(_) => true,
            Expr::Reference(r) => r.mutability.is_none(),
            _ => false,
        };
        if !same {
            v.unsure(false);
        }
        let fixed = match e {
            Expr::Lit(_) | Expr::Paren(_) | Expr::Group(_) | Expr::Unary(_) | Expr::Path(_) => true,
            Expr::Binary(_) | Expr::Call(_) | Expr::If(_) | Expr::Let(_) | Expr::Match(_) => true,
            Expr::Macro(m) => m.mac.path.is_ident("matches"),
            Expr::Reference(r) => r.mutability.is_none(),
            Expr::Block(b) => b.label.is_none(),
            _ => false,
        };
        if !fixed {
            v.fixed = None;
        }
        v
    }

    fn worth(&mut self, e: &Expr) -> Val {
        let tail = take(&mut self.tail);
        self.steps += 1;
        if self.steps > MANY {
            self.facts.lost = true;
            return Val::named(String::new());
        }
        match e {
            Expr::Lit(l) => self.literal(l),
            Expr::Paren(p) => self.given(&p.expr, tail),
            Expr::Group(g) => self.given(&g.expr, tail),
            Expr::Reference(r) if r.mutability.is_some() => self.lend(&r.expr),
            Expr::RawAddr(r) => Val {
                raw: true,
                ..self.lend(&r.expr)
            },
            Expr::Reference(r) => {
                let mut v = self.eval(&r.expr);
                v.shared = true;
                v.names.extend(self.starts(&r.expr).and_then(|v| v.at));
                v
            }
            Expr::Cast(c) => {
                let v = self.eval(&c.expr).sign(signed(&c.ty));
                let Some(deep) = self.pointer(&c.ty) else {
                    return Val {
                        raw: false,
                        ..self.cast(v, &c.ty)
                    };
                };
                // a number says nothing of what is there
                match v.raw || v.shared || v.given() || !v.names.is_empty() {
                    true => Val { raw: true, ..v },
                    false => Val {
                        raw: deep == 1,
                        ..Self::astray()
                    },
                }
            }
            Expr::Unary(u) => {
                let mut v = self.eval(&u.expr);
                if v.raw && matches!(u.op, UnOp::Deref(_)) {
                    v.holds.remove(&ALL);
                }
                match u.op {
                    UnOp::Neg(_) => v.negated(),
                    UnOp::Not(_) => not(&v),
                    _ => self.copy(v),
                }
            }
            Expr::Path(p) => self.path(e, p),
            Expr::Field(f) => self.field(f),
            Expr::Index(i) => {
                let v = self.eval(&i.expr);
                self.eval(&i.index);
                Val::blur([&v])
            }
            Expr::Binary(b) => self.binary(b),
            Expr::Assign(a) => {
                let now = self.eval(&a.right);
                if matches!(
                    body::bare(&a.left),
                    Expr::Tuple(_) | Expr::Array(_) | Expr::Struct(_) | Expr::Call(_)
                ) {
                    self.taken_apart(&a.left, &a.right, &Val::blur([&now]));
                    return Val::named(String::new());
                }
                let target = self.place(&a.left);
                self.assign(&a.left, now, &target);
                Val::named(String::new())
            }
            Expr::Try(t) => {
                // `a.checked_sub(b).ok_or(..)?` stops when b is more than a
                let v = self.given(&t.expr, true);
                self.opens(&v, t.span(), How::Error)
            }
            Expr::Macro(m) => self.mac(&m.mac),
            Expr::MethodCall(m) => {
                let mut v = self.method(m);
                let name = m.method.to_string();
                if name.ends_with("ptr") || name == "cast" {
                    v.raw = true;
                }
                if self.takes(&name) {
                    v.later.retain(|l| !l.gives);
                }
                // `info.deserialize_data::<Loan>()`
                self.may_open(&m.method.to_string(), &m.turbofish, m.method.span(), v)
            }
            Expr::Call(c) => self.call(c),
            Expr::If(i) => self.either_way(i, tail),
            Expr::Let(l) => {
                let v = self.eval(&l.expr);
                let some = self.matched(&l.pat, &v);
                self.bind(&l.pat, v);
                some
            }
            Expr::Match(m) => self.arms(m, tail),
            Expr::Block(b) => match &b.label {
                None => {
                    self.tail = tail;
                    self.block(&b.block)
                }
                Some(l) => {
                    let (at, v, body) = self.nested(Some(l), false, |me| me.block(&b.block));
                    self.facts.steps.push(Step::Labelled(at, body));
                    v
                }
            },
            Expr::Unsafe(u) => {
                self.tail = tail;
                self.block(&u.block)
            }
            Expr::Loop(l) => {
                let (at, _, body) = self.nested(l.label.as_ref(), true, |me| me.block(&l.body));
                self.facts.steps.push(Step::Loop {
                    body,
                    asked: false,
                    endless: true,
                    at,
                });
                Val::named(String::new())
            }
            Expr::While(w) => self.while_loop(w),
            Expr::ForLoop(f) => self.for_loop(f),
            Expr::Closure(c) => self.put_off(false, |me| me.closure(c, None)),
            Expr::Return(r) => self.leave(r),
            Expr::Break(b) => {
                if let Some(e) = &b.expr {
                    self.eval(e);
                }
                self.jump(b.label.as_ref(), false)
            }
            Expr::Continue(c) => self.jump(c.label.as_ref(), true),
            Expr::Tuple(t) => self.all(t.elems.iter()),
            Expr::Array(a) => self.all(a.elems.iter()),
            Expr::Struct(_) => {
                let whole = self.spelled(e).expect("a struct");
                let v = Val::blur(whole.set.iter().map(|(_, v)| v).chain(&whole.from));
                Val {
                    whole: Some(Box::new(whole)),
                    ..v
                }
            }
            Expr::Repeat(r) => self.all([&*r.expr, &*r.len].into_iter()),
            Expr::Const(c) => self.block(&c.block),
            // a `?` in here leaves the block and no more
            Expr::TryBlock(t) => {
                self.tail = true;
                // a `break` can't be followed out of one
                let around = take(&mut self.around);
                let (v, steps) = self.aside(|me| me.block(&t.block));
                self.around = around;
                self.called += 1;
                self.facts.steps.push(Step::Call(self.called, steps, false));
                Val::blur([&v])
            }
            Expr::Await(a) => self.eval(&a.base),
            // nothing says when it runs, or whether it does
            Expr::Async(a) => {
                self.tail = true;
                let (v, steps) = self.aside(|me| me.block(&a.block));
                self.called += 1;
                let steps = vec![Step::Call(self.called, steps, false)];
                self.branch(&Val::named(String::new()), vec![steps, vec![]]);
                Val::blur([&v])
            }
            Expr::Yield(y) => self.all(y.expr.iter().map(|e| &**e)),
            Expr::Range(r) => self.all(r.start.iter().chain(r.end.iter()).map(|e| &**e)),
            Expr::Infer(_) => Val::named(String::new()),
            // Rust that can't be read is not passed unread
            _ => {
                self.facts.lost = true;
                Val::named(String::new())
            }
        }
    }

    fn literal(&mut self, l: &syn::ExprLit) -> Val {
        let zero = matches!(&l.lit, syn::Lit::Int(i) if i.base10_parse::<u128>().is_ok_and(|v| v == 0));
        Val {
            fixed: Fixed::of(&l.lit),
            terms: if zero { vec![] } else { vec![number(l)] },
            ..Val::default()
        }
    }

    fn path(&mut self, e: &Expr, p: &syn::ExprPath) -> Val {
        if let Some(name) = name_of(e) {
            if let Some(v) = self.local(&name) {
                let v = self.by_now(v);
                // handed on, so it can be called from anywhere
                if let Thing::Closure(i) = v.thing {
                    let c = self.closures[i].clone();
                    return self.put_off(false, |me| me.closure(&c, None));
                }
                return v;
            }
        }
        let last = p.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        // a constant is a plain number
        let fixed = self.world.constant(e, 0);
        let shouted = last.chars().any(|c| c.is_ascii_uppercase()) && !last.chars().any(|c| c.is_ascii_lowercase());
        if fixed.is_some() || shouted {
            return Val {
                fixed,
                terms: vec![Term {
                    unread: fixed.is_none(),
                    ..Term::default()
                }],
                ..Val::default()
            };
        }
        let v = Val::named(last.clone());
        if last == "None" {
            v.when(vec![Test::never()])
        } else {
            v
        }
    }

    fn field(&mut self, f: &syn::ExprField) -> Val {
        let base = self.eval(&f.base);
        let name = match &f.member {
            Member::Named(m) => m.to_string(),
            Member::Unnamed(i) => i.index.to_string(),
        };
        self.part(base, name)
    }

    /// A copy of a whole account stays as it is now.
    /// `v as u32`: what doesn't fit is cut off, so it is not the same number any more.
    fn cast(&self, mut v: Val, to: &Type) -> Val {
        let to = type_name(to).unwrap_or_default();
        if matches!(to.as_str(), "u128" | "i128") {
            return v;
        }
        let width = |t: &str| t.trim_start_matches(['u', 'i']).parse::<u32>().ok();
        let one = v.terms.len() == 1;
        for t in &mut v.terms {
            t.same = t.same.take().map(|s| match one && !s.is_empty() {
                true => format!("{s} as {to}"),
                false => String::new(),
            });
            let from = |f: &Field| self.typed(f).and_then(width).unwrap_or(64);
            if one && width(&to).is_some_and(|w| t.pure.as_ref().is_some_and(|f| w < from(f))) {
                (t.pure, t.part) = (None, false);
            }
        }
        v
    }

    fn copy(&self, v: Val) -> Val {
        match v.thing {
            Thing::Account(..) => Val {
                copied: v.copied.or(Some(self.order)),
                ..v
            },
            _ => v,
        }
    }

    /// What is under a name in a value.
    fn part(&self, base: Val, name: String) -> Val {
        let held = self.behind(&base);
        if let Some(t) = &base.typed {
            if let Some(ty) = self.world.types.field(&t.ty, &name) {
                // a `T` is whatever the struct is given, so it can hold what the struct does
                let own = |n: &String| n.starts_with(|c: char| c.is_lowercase()) || self.world.types.known(n);
                let plain = types::names(&ty).iter().all(own);
                let mut v = self.typed_by(&format!("{}.{name}", t.name), ty, &t.given);
                if !plain && matches!(v.thing, Thing::Value) {
                    v.holds.extend(held);
                }
                v.names.extend(&base.names);
                return v;
            }
        }
        match base.thing {
            Thing::Ctx if name == "accounts" => Val::thing(Thing::Accounts),
            Thing::Ctx => Val::named(format!("ctx.{name}")),
            Thing::Accounts => self.account(&name).unwrap_or_else(|| Val::named(name)),
            Thing::Account(account, data) => {
                let field = Field { account, data, name };
                let signed = self.typed(&field).is_some_and(|t| t.starts_with('i') && t != "i");
                let term = Term {
                    signed,
                    pure: Some(field.clone()),
                    part: true,
                    same: base.copied.is_some().then(String::new),
                    fields: BTreeMap::from([(field.clone(), Pull::Up)]),
                    ..Term::default()
                };
                Val {
                    terms: vec![term],
                    reads: Reads::from([(field, base.copied.unwrap_or(self.order))]),
                    shared: base.shared,
                    ..Val::default()
                }
            }
            Thing::Value | Thing::Closure(_) => {
                // args.amount is one thing the caller picks, args.price another
                let mut v = Val::blur([&base]);
                if let ([from], [to]) = (base.terms.as_slice(), v.terms.as_mut_slice()) {
                    to.same = from.same.as_ref().map(|s| match s.as_str() {
                        "" => String::new(),
                        s => format!("{s}.{name}"),
                    });
                }
                if base.holds.contains(&ALL) {
                    if let Some(one) = self.account(&name) {
                        return one;
                    }
                }
                v.may = (held.into_iter())
                    .filter(|(_, data)| (self.world.data_fields.get(data)).is_some_and(|f| f.contains_key(&name)))
                    .map(|(account, data)| Field {
                        account,
                        data,
                        name: name.clone(),
                    })
                    .collect();
                for t in &mut v.terms {
                    t.names = t.names.iter().map(|n| format!("{n}.{name}")).collect();
                }
                v
            }
        }
    }

    fn either_way(&mut self, i: &syn::ExprIf, tail: bool) -> Val {
        self.scopes.push(HashMap::new());
        let cond = self.eval(&i.cond);
        // only one side ever runs
        if let Some(Fixed::Is(yes)) = cond.fixed {
            self.tail = tail;
            let v = if yes {
                self.block(&i.then_branch)
            } else {
                Val::default()
            };
            self.tail = false;
            self.scopes.pop();
            return match &i.else_branch {
                Some((_, e)) if !yes => self.given(e, tail),
                _ => v,
            };
        }
        let holds = cond.holds();
        let mut yes = vec![Step::Known(holds.clone())];
        let mut no = vec![Step::Known(fails(&holds))];
        if leaves(&i.then_branch) {
            no.push(Step::Check(self.note(&not(&cond), i.cond.span(), How::Always)));
        }
        if matches!(&i.else_branch, Some((_, e)) if matches!(&**e, Expr::Block(b) if leaves(&b.block))) {
            yes.push(Step::Check(self.note(&cond, i.cond.span(), How::Always)));
        }
        let (a, steps) = self.inside(&cond, |me| {
            me.tail = tail;
            me.block(&i.then_branch)
        });
        yes.extend(steps);
        self.scopes.pop();
        let other = i.else_branch.as_ref().map(|(_, e)| e);
        let (b, steps) = self.inside(&not(&cond), |me| other.map(|e| me.given(e, tail)).unwrap_or_default());
        no.extend(steps);
        self.branch(&cond, vec![yes, no]);
        let full = Self::full_of([(&holds[..], &a), (&fails(&holds)[..], &b)]);
        let v = match other.map(|e| &**e) {
            // the side that leaves gives nothing back
            Some(_) if leaves(&i.then_branch) && b.given() => b,
            Some(Expr::Block(e)) if leaves(&e.block) && a.given() => a,
            _ => Self::one_of(&cond, &[a, b]),
        };
        if other.is_none() && leaves(&i.then_branch) {
            self.since.push(not(&cond));
        }
        Val { full, ..v }
    }

    fn while_loop(&mut self, w: &syn::ExprWhile) -> Val {
        self.scopes.push(HashMap::new());
        let cond = self.eval(&w.cond);
        if cond.fixed == Some(Fixed::Is(false)) {
            self.scopes.pop();
            return Val::named(String::new());
        }
        let (at, _, body) = self.nested(w.label.as_ref(), true, |me| me.block(&w.body));
        self.scopes.pop();
        self.facts.steps.push(Step::Loop {
            body,
            asked: cond.open(),
            endless: cond.fixed == Some(Fixed::Is(true)),
            at,
        });
        Val::named(String::new())
    }

    fn for_loop(&mut self, f: &syn::ExprForLoop) -> Val {
        let times = self.times(&f.expr);
        let over = self.eval(&f.expr);
        if times == Some(0) {
            return Val::named(String::new());
        }
        self.scopes.push(HashMap::new());
        let mut each = Val::blur([&over]);
        each.later.retain(|l| !l.gives);
        self.bind(&f.pat, each);
        let (at, _, body) = self.nested(f.label.as_ref(), true, |me| {
            me.runs(&over);
            me.block(&f.body)
        });
        self.scopes.pop();
        self.facts.steps.push(Step::Loop {
            body,
            asked: times.is_none() && over.open(),
            endless: false,
            at,
        });
        // it is asked once more than it gives
        self.runs(&over);
        Val::named(String::new())
    }

    /// What a loop or a labelled block has in it, and how many are around it.
    fn nested<T>(
        &mut self,
        label: Option<&syn::Label>,
        is_loop: bool,
        f: impl FnOnce(&mut Self) -> T,
    ) -> (usize, T, Vec<Step>) {
        let at = self.around.len();
        if at >= NESTED {
            self.facts.lost = true;
        }
        self.around.push((label.map(|l| l.name.ident.to_string()), is_loop));
        let (v, steps) = self.aside(f);
        self.around.truncate(at);
        (at, v, steps)
    }

    /// `break` and `continue` end the loop closest by, or what their label names.
    fn jump(&mut self, label: Option<&syn::Lifetime>, again: bool) -> Val {
        let to = match label.map(|l| l.ident.to_string()) {
            Some(l) => self.around.iter().rposition(|(name, _)| name.as_ref() == Some(&l)),
            None => self.around.iter().rposition(|(_, is_loop)| *is_loop),
        };
        match to {
            Some(at) if at < NESTED => self.facts.steps.push(Step::Jump(at, again)),
            _ => self.facts.lost = true,
        }
        Val::named(String::new())
    }

    fn leave(&mut self, r: &syn::ExprReturn) -> Val {
        if let Some(e) = &r.expr {
            let v = self.given(e, true);
            let v = self.left(v);
            self.returned.push(v);
        }
        self.facts.steps.push(Step::Return);
        Val::named(String::new())
    }

    /// A closure's body, with what it is called with. Handed on instead, it can be called with anything.
    fn closure(&mut self, c: &syn::ExprClosure, args: Option<Vec<Val>>) -> Val {
        if self.calls.len() + self.open > DEEP {
            self.facts.lost = true;
            return Val::named(String::new());
        }
        self.scopes.push(HashMap::new());
        let mut args = args.map(Vec::into_iter);
        for p in &c.inputs {
            let v = match &mut args {
                Some(a) => a.next().unwrap_or_default(),
                None => Val::named("$".into()),
            };
            self.bind(p, v);
        }
        // a `return` in here leaves the closure
        let outer = take(&mut self.returned);
        let since = take(&mut self.since);
        let around = take(&mut self.around);
        self.open += 1;
        let (v, steps) = self.aside(|me| me.given(&c.body, true));
        self.since = since;
        self.around = around;
        self.open -= 1;
        self.called += 1;
        self.facts.steps.push(Step::Call(self.called, steps, false));
        let returned = replace(&mut self.returned, outer);
        self.scopes.pop();
        Self::back(v, returned, self.called)
    }

    /// What a function gives back: what it comes to at its end, or any of what it left with before that.
    fn back(v: Val, returned: Vec<Val>, id: usize) -> Val {
        let call = Some(id);
        // what an earlier `return` was worked out from counts too
        if v.fixed.is_some() && !returned.is_empty() {
            let v = Val::blur(returned.iter().chain([&v]));
            return Val { call, ..v };
        }
        let all = || returned.iter().chain([&v]).map(|v| (&[] as &[Test], v));
        let full = Self::full_of(all());
        // true at the end says nothing of the ways that left as true before it
        let tests = if returned.is_empty() || v.tests.is_empty() {
            v.tests.clone()
        } else {
            vec![either(all().map(|(_, v)| v.holds()).collect())]
        };
        let v = returned.iter().fold(v.clone(), |v, r| v.with_reads(r));
        Val { tests, full, call, ..v }
    }

    /// Why there would be something in one of these, each with what holds when it is the one.
    fn full_of<'v>(all: impl IntoIterator<Item = (&'v [Test], &'v Val)>) -> Option<Vec<Test>> {
        let sides = (all.into_iter())
            .map(|(when, v)| Some([aimed(when.to_vec()), v.full.clone()?].concat()))
            .collect::<Option<Vec<_>>>()?;
        Some(match sides.len() {
            1 => sides.concat(),
            _ => vec![either(sides)],
        })
    }

    fn arms(&mut self, m: &syn::ExprMatch, tail: bool) -> Val {
        let on = self.eval(&m.expr);
        if let Some(f) = on.fixed {
            // the arm it goes into, when every arm before it is known not to be the one
            let arm = m.arms.iter().find_map(|a| match f.goes(&a.pat, self.world) {
                Some(false) => None,
                goes => Some(goes.map(|_| a)),
            });
            if let Some(Some(arm)) = arm {
                self.scopes.push(HashMap::new());
                self.bind(&arm.pat, on);
                let v = self.given(&arm.body, tail);
                self.scopes.pop();
                return v;
            }
        }
        let quits = |a: &syn::Arm| matches!(&*a.body, Expr::Return(_)) || Self::fails(&a.body);
        let left = m.arms.iter().any(quits);
        let on = self.turns(on, m.arms.iter().map(|a| &a.pat));
        // which way in says nothing about the value but what it was read from
        let way = Val {
            tests: vec![Test::nothing()],
            ..Val::blur([&on])
        };
        // what is known in an arm because of the ones before it that were left by
        let mut gone: Vec<Val> = vec![];
        let (mut all, mut ways, mut whens) = (vec![], vec![], vec![]);
        // what the arms so far were for, which a later one is not
        let mut before: Vec<Vec<Test>> = vec![];
        for arm in &m.arms {
            let (v, mut steps) = self.inside(&way, |me| {
                me.scopes.push(HashMap::new());
                me.bind(&arm.pat, on.clone());
                if let Pat::Guard(g) = &arm.pat {
                    let v = me.eval(&g.guard);
                    me.facts.steps.push(Step::Known(v.holds()));
                }
                let v = me.given(&arm.body, tail);
                me.scopes.pop();
                v
            });
            let mut known: Vec<Test> = before.iter().flat_map(|t| fails(t)).collect();
            if let Pat::Lit(l) = &arm.pat {
                let this = match &l.lit {
                    syn::Lit::Bool(b) if b.value => on.holds(),
                    syn::Lit::Bool(_) => fails(&on.holds()),
                    _ => {
                        compare(
                            &on,
                            &self.eval(&Expr::Lit(syn::ExprLit {
                                attrs: vec![],
                                lit: body::again(&l.lit),
                            })),
                            Kind::Equal,
                        )
                        .tests
                    }
                };
                known.extend(this.iter().cloned());
                before.push(this);
            }
            let guarded = matches!(&arm.pat, Pat::Guard(_));
            let own = match &arm.pat {
                Pat::Guard(g) => &*g.pat,
                p => p,
            };
            // `Some(left)` holds what made it so, whatever the other arms do
            let mut here: Vec<Val> = gone.clone();
            if matches!(asks(own, self.world.macros), Asks::Full | Asks::Empty)
                || (left && asks(own, self.world.macros) == Asks::Else)
            {
                here.push(self.matched(own, &on));
            }
            whens.push([known.clone(), here.iter().flat_map(Val::holds).collect()].concat());
            steps.insert(0, Step::Known(known));
            if !quits(arm) {
                for v in &here {
                    let held = self.note(v, m.expr.span(), How::Always);
                    steps.insert(0, Step::Check(held));
                }
            }
            all.push(v);
            ways.push(steps);
            // no arm after this one is ever reached
            if !guarded && asks(own, self.world.macros) == Asks::Nothing {
                break;
            }
            if quits(arm) {
                gone.push(match guarded {
                    true => Val::blur([&on]),
                    false => not(&self.matched(own, &on)),
                });
            }
        }
        self.branch(&on, ways);
        let full = Self::full_of(whens.iter().map(Vec::as_slice).zip(&all));
        let v = Self::one_of(&on, &all);
        Val { full, ..v }
    }

    fn fails(e: &Expr) -> bool {
        match e {
            Expr::Macro(m) => matches!(macro_name(&m.mac).as_str(), "fail" | "err" | "panic"),
            Expr::Block(b) => leaves(&b.block),
            Expr::Call(c) => matches!(&*c.func, Expr::Path(p) if p.path.is_ident("Err")),
            _ => false,
        }
    }

    fn all<'e>(&mut self, each: impl Iterator<Item = &'e Expr>) -> Val {
        let vals: Vec<Val> = each.map(|e| self.eval(e)).collect();
        Val::blur(&vals)
    }

    fn binary(&mut self, b: &syn::ExprBinary) -> Val {
        let l = self.place(&b.left);
        if let BinOp::And(_) | BinOp::Or(_) = b.op {
            let all = matches!(b.op, BinOp::And(_));
            match l.fixed {
                Some(Fixed::Is(left)) if left != all => return l,
                Some(Fixed::Is(_)) => return self.eval(&b.right),
                _ => {}
            }
            // the right side runs only when the left leaves it open
            let (r, steps) = self.aside(|me| me.eval(&b.right));
            if !steps.is_empty() {
                let (yes, no) = (l.holds(), fails(&l.holds()));
                let (goes, stops) = if all { (yes, no) } else { (no, yes) };
                let mut way = vec![Step::Known(goes)];
                way.extend(steps);
                self.branch(&l, vec![way, vec![Step::Known(stops)]]);
            }
            return if all { and(&l, &r) } else { or(&l, &r) };
        }
        let r = self.eval(&b.right);
        let fixed = l.fixed.zip(r.fixed).and_then(|(l, r)| Fixed::both(&b.op, l, r));
        let v = match b.op {
            BinOp::Add(_) => sum(l, r),
            BinOp::Sub(_) => sum(l, r.negated()),
            BinOp::Mul(_) => product(l, r, false),
            BinOp::Div(_) => product(l, r, true),
            // times or over a power of two, as fixed point math does
            BinOp::Shl(_) => product(l, r, false),
            BinOp::Shr(_) => product(l, r, true),
            BinOp::Ge(_) | BinOp::Gt(_) => compare(&l, &r, Kind::AtLeast),
            BinOp::Le(_) | BinOp::Lt(_) => compare(&r, &l, Kind::AtLeast),
            BinOp::Eq(_) => compare(&l, &r, Kind::Equal),
            BinOp::Ne(_) => compare(&l, &r, Kind::Differ),
            BinOp::AddAssign(_) | BinOp::SubAssign(_) => {
                let r = if matches!(b.op, BinOp::SubAssign(_)) {
                    r.negated()
                } else {
                    r
                };
                self.assign(&b.left, sum(l.clone(), r), &l);
                Val::named(String::new())
            }
            BinOp::MulAssign(_)
            | BinOp::DivAssign(_)
            | BinOp::RemAssign(_)
            | BinOp::BitXorAssign(_)
            | BinOp::BitAndAssign(_)
            | BinOp::BitOrAssign(_)
            | BinOp::ShlAssign(_)
            | BinOp::ShrAssign(_) => {
                self.assign(&b.left, Val::blur([&l, &r]), &l);
                Val::named(String::new())
            }
            _ => Val::blur([&l, &r]),
        };
        Val { fixed, ..v }
    }

    fn mac(&mut self, m: &syn::Macro) -> Val {
        let name = macro_name(m);
        if self.world.macros.own.contains_key(&name) {
            return self.own_macro(&name, m);
        }
        let args = macro_args(m);
        let nothing = || Val::named(String::new());
        let how = if name.starts_with("assert") {
            How::Always
        } else {
            How::Error
        };
        match (name.as_str(), args.as_slice()) {
            ("get", [a, ..]) => self.in_accounts(a),
            ("set", [Expr::Assign(a), ..]) => {
                let now = self.eval(&a.right);
                let target = self.in_accounts(&a.left);
                self.assign(&a.left, now, &target);
                nothing()
            }
            ("add", [to, rest @ ..]) => {
                let by = match rest.first() {
                    Some(n) => self.eval(n),
                    None => Val {
                        terms: vec![Term::default()],
                        ..Val::default()
                    },
                };
                let target = self.in_accounts(to);
                self.assign(to, sum(target.clone(), by), &target);
                nothing()
            }
            ("bps", [amount, rate, ..]) => {
                let (a, r) = (self.eval(amount), self.eval(rate));
                share(a, r)
            }
            ("require" | "assert", [c, ..]) => {
                let v = self.eval(c);
                self.check(&v, m.span(), how);
                nothing()
            }
            ("forbid", [c, ..]) => {
                let v = not(&self.eval(c));
                self.check(&v, m.span(), how);
                nothing()
            }
            ("require_gte" | "require_gt", [a, b, ..]) => {
                let v = compare(&self.eval(a), &self.eval(b), Kind::AtLeast);
                self.check(&v, m.span(), how);
                nothing()
            }
            ("require_eq" | "assert_eq", [a, b, ..]) => {
                let v = compare(&self.eval(a), &self.eval(b), Kind::Equal);
                self.check(&v, m.span(), how);
                nothing()
            }
            ("fail" | "panic" | "unreachable" | "todo" | "unimplemented", all) => {
                let vals: Vec<Val> = all.iter().map(|a| self.eval(a)).collect();
                let stop = if name == "fail" { Step::Fail } else { Step::Panic };
                self.facts.steps.push(stop);
                Val::blur(&vals)
            }
            ("err", all) => {
                let vals: Vec<Val> = all.iter().map(|a| self.eval(a)).collect();
                Val::blur(&vals).when(vec![Test::never()])
            }
            ("or_fail", [a, ..]) => {
                let v = self.given(a, true);
                self.opens(&v, m.span(), How::Error)
            }
            ("matches", _) => match syn::parse2::<Fits>(m.tokens.clone()) {
                Ok(Fits(on, pat, guard)) => {
                    let v = self.eval(&on);
                    let fits = self.matched(&pat, &v);
                    let Some(guard) = guard else { return fits };
                    self.scopes.push(HashMap::new());
                    self.bind(&pat, v);
                    let (more, _) = self.aside(|me| me.eval(&guard));
                    self.scopes.pop();
                    and(&fits, &more)
                }
                Err(_) => {
                    self.facts.lost = true;
                    nothing()
                }
            },
            // what they are given, or a pointer to it
            ("dbg", [a]) => self.eval(a),
            ("addr_of" | "addr_of_mut" | "ptr::addr_of" | "ptr::addr_of_mut", [a]) => Val {
                raw: true,
                ..self.lend(a)
            },
            _ if ONLY_READ.contains(&name.as_str()) => {
                let vals: Vec<Val> = args.iter().map(|a| self.eval(a)).collect();
                self.written(&format!("{name}!"), Self::lent(&vals), m.span());
                Val::blur(&vals)
            }
            // from somewhere else, where it can't be read
            _ => self.own_macro(&name, m),
        }
    }

    /// What a method of Rust's own gives, for the ones a sum can be followed through.
    fn known(name: &str, recv: &Val, args: &[Val]) -> Option<Val> {
        let recv = recv.clone();
        let one = || args.first().cloned().unwrap_or_default();
        Some(match name {
            // None when the second is more than the first, unless they can go below zero
            "checked_sub" => {
                let why = match recv.signed() || one().signed() {
                    true => vec![],
                    false => aimed(compare(&recv, &one(), Kind::AtLeast).tests),
                };
                sum(recv, one().negated()).when(why)
            }
            "checked_add" => sum(recv, one()).when(vec![]),
            "checked_mul" => product(recv, one(), false).when(vec![]),
            "checked_div" => product(recv, one(), true).when(vec![]),
            "saturating_sub" => sum(recv, one().negated()),
            // these may be off by any amount
            "saturating_add" | "wrapping_add" => sum(recv, one()).some(true),
            "wrapping_sub" => sum(recv, one().negated()).some(true),
            "saturating_mul" | "wrapping_mul" | "min" | "max" => product(recv, one(), false),
            "saturating_div" | "wrapping_div" => product(recv, one(), true),
            "clone" | "to_owned" => Val {
                shared: false,
                ..recv.read()
            },
            "unwrap" | "expect" | "unwrap_or_default" | "into" => recv.opened(),
            "try_into" => recv.when(vec![]),
            n if SAME.contains(&n) => recv,
            _ => return None,
        })
    }

    /// What a method of Rust's `Option`, `Result` or `bool` gives, for the ones whose failing can be followed.
    fn may_fail(&mut self, name: &str, recv: &Val, m: &syn::ExprMethodCall) -> Option<Val> {
        if matches!(name, "then" | "then_some") && !recv.tests.is_empty() {
            let v = self.args_of(recv, name, m).pop()?;
            return Some(v.when(aimed(recv.holds())));
        }
        if recv.full.is_none() && recv.call.is_none() {
            return None;
        }
        let same = |v: Val| Val {
            full: recv.full.clone(),
            call: recv.call,
            ..v
        };
        Some(match name {
            "unwrap" | "expect" => {
                self.all(m.args.iter());
                self.opens(recv, m.method.span(), How::Always)
            }
            "is_some" | "is_ok" => self.filled(recv),
            "is_none" | "is_err" => not(&self.filled(recv)),
            "ok" | "copied" | "cloned" => recv.clone(),
            // what is in it goes into the closure, which only runs when there is something
            "map" | "and_then" | "filter" | "inspect" => {
                let why = self.why(recv);
                let (v, steps) = match m.args.first() {
                    Some(Expr::Closure(c)) if m.args.len() == 1 => {
                        self.aside(|me| me.closure(c, Some(vec![recv.clone().opened()])))
                    }
                    Some(f @ Expr::Path(_)) if m.args.len() == 1 => {
                        self.aside(|me| me.called_by(f, vec![recv.clone().opened()], f.span()))
                    }
                    _ => self.aside(|me| me.all(m.args.iter())),
                };
                self.branch(&Val::named(String::new()), vec![steps, vec![]]);
                match name {
                    "map" => same(v),
                    "and_then" => {
                        let both = [why, v.full.clone().unwrap_or_default()].concat();
                        v.when(both)
                    }
                    _ => recv.clone(),
                }
            }
            _ => return None,
        })
    }

    /// What a method is handed. A function in it is called with what the method is called on and with the rest it is
    /// handed: `loans.iter_mut().for_each(|loan| ..)`, `parts.iter().fold(loan, take)`.
    fn args_of(&mut self, recv: &Val, name: &str, m: &syn::ExprMethodCall) -> Vec<Val> {
        let calls = |me: &Self, i: usize, a: &Expr| match body::bare(a) {
            Expr::Closure(_) => true,
            Expr::Path(_) => me.is_function(a) || (i + 1 == m.args.len() && CALLS.contains(&name)),
            _ => false,
        };
        let mut args: Vec<Option<Val>> = vec![];
        for (i, a) in m.args.iter().enumerate() {
            args.push(match calls(self, i, a) {
                true => None,
                false => Some(self.eval(a)),
            });
        }
        let with: Vec<Val> = [recv].into_iter().chain(args.iter().flatten()).cloned().collect();
        let reached = with.iter().any(|v| !v.reach().is_empty());
        let one = Val::blur(with.iter().chain([&Val::named("$".into())]));
        let each = |(a, v): (&Expr, Option<Val>)| {
            if let Some(v) = v {
                return v;
            }
            let two = ["fold", "reduce", "scan", "_by"].iter().any(|n| name.contains(n));
            let read = |me: &mut Self| match body::bare(a) {
                Expr::Closure(c) => {
                    let mut v = me.closure(c, reached.then(|| vec![one.clone(); c.inputs.len()]));
                    if !reached {
                        v.unsure(false);
                        v.fixed = None;
                    }
                    v
                }
                f => me.called_by(f, vec![one.clone(); 1 + usize::from(two)], f.span()),
            };
            let takes = self.takes(name) || (NOW.contains(&name) && !self.owns(name));
            let (v, steps) = self.aside(|me| match takes {
                true => read(me),
                // one of the program's own may keep it for anything
                false => me.put_off(!me.owns(name), read),
            });
            // it may be called or not
            self.branch(&Val::named(String::new()), vec![steps, vec![]]);
            v
        };
        m.args.iter().zip(args).map(each).collect()
    }

    /// Whether the program has a method of this name.
    fn owns(&self, name: &str) -> bool {
        self.whole().any(|(_, f)| f.name == name && f.self_ty.is_some())
    }

    /// Whether a method of this name calls what it is given there and then, and gives what came of it.
    fn takes(&self, name: &str) -> bool {
        TAKES.contains(&name) && !self.owns(name)
    }

    /// Whether this is the name of one of the program's functions, or of a closure it keeps.
    fn is_function(&self, e: &Expr) -> bool {
        let path = path_of(e);
        let Some(name) = path.last() else { return false };
        if let ([name], Some(v)) = (path.as_slice(), self.local(path.first().unwrap_or(name))) {
            return !name.is_empty() && matches!(v.thing, Thing::Closure(_));
        }
        let all = self
            .whole()
            .any(|(i, f)| f.name == *name && !f.instruction && !self.kept(i));
        all || self.names.iter().any(|n| n.get(name).is_some_and(|i| !self.kept(*i)))
    }

    fn method(&mut self, m: &syn::ExprMethodCall) -> Val {
        let mut recv = self.eval(&m.receiver);
        let name = m.method.to_string();
        if !self.owns(&name) {
            // whatever it is, it may ask for the next one
            if !SAME.contains(&name.as_str()) {
                self.runs(&recv);
            }
            // from one field to the one beside it
            let along = ALONG.iter().any(|a| name.starts_with(a) || name.ends_with(a));
            if recv.raw && along && (name != "cast_mut" || !recv.shared) {
                self.all(m.args.iter());
                return match name == "cast_mut" && recv.given() {
                    true => recv,
                    false => Self::astray(),
                };
            }
            // `p.write(loan)`, `from.copy_to(p, 1)`
            if ["write", "copy", "swap", "replace"].iter().any(|w| name.starts_with(w)) {
                let to: Vec<Val> = m.args.iter().map(|a| self.aside(|me| me.eval(a)).0).collect();
                self.through(&format!(".{name}"), to.iter().chain([&recv]), m.method.span());
            }
            if let Some(v) = self.may_fail(&name, &recv, m) {
                return v;
            }
        }
        let args = self.args_of(&recv, &name, m);
        if !self.owns(&name) {
            for (v, a) in args.iter().zip(&m.args) {
                if !matches!(body::bare(a), Expr::Closure(_)) {
                    self.runs(v);
                }
            }
        }
        // `cell.borrow_mut()` and `cell.clone()` are ways into the cell, and `list.iter_mut()` into the list
        let number = !recv.reads.is_empty() || READS.contains(&name.as_str());
        let number = number || ARITHMETIC.iter().any(|a| name.starts_with(a));
        if !number || name == "clone" || args.iter().any(|v| !v.reach().is_empty()) {
            recv.names.extend(self.starts(&m.receiver).and_then(|v| v.at));
        }
        let data = match &recv.thing {
            Thing::Account(_, d) => Some(d.clone()),
            Thing::Accounts => self.table.map(|t| t.name.clone()),
            _ => None,
        };
        let field = Self::target(&recv);
        let of = data.or(field.as_ref().and_then(|f| self.typed(f)).map(str::to_string));
        let mine: Vec<(usize, bool)> = (self.whole())
            .filter(|(_, f)| f.name == name && f.self_ty.is_some())
            .map(|(i, f)| (i, f.self_ty == of))
            .collect();
        // one a macro wrote is there, and can't be read
        if mine.is_empty() && self.world.macros.made(&name) {
            let all = [vec![recv], args].concat();
            return self.somewhere(&format!(".{name}"), all, m.method.span());
        }
        let found = mine.iter().find(|m| m.1).copied();
        // an account takes no other in, but an `Option` of one does
        if found.is_none() && (matches!(recv.thing, Thing::Value) || PUTS.contains(&name.as_str())) {
            let mut put = args.clone();
            if ANSWERS.contains(&name.as_str()) && mine.is_empty() {
                put.iter_mut().for_each(|v| v.later.clear());
            }
            self.stored(Some(&m.receiver), &recv, &put.iter().collect::<Vec<_>>());
        }
        if let (Some(v), true) = (self.made_from(&name, &recv), mine.is_empty()) {
            return v;
        }
        // Rust's own on a number comes before one a trait gives it
        let on_number = field.as_ref().is_some_and(|f| self.number_field(f));
        // `*c` is what `c` lends, and is the number itself when every `&mut` is taken off
        let off = stars(&m.receiver);
        let lent = match off {
            0 => recv.clone(),
            _ => self.aside(|me| me.place(&m.receiver)).0,
        };
        let itself = off > 0 && lent.refs() > 0 && off >= lent.refs();
        let place = on_number && (itself || field.as_ref().is_some_and(|f| self.is_place(f, &m.receiver)));
        let number = place && field.as_ref().is_some_and(|f| self.rusts_on(f, &name));
        let same = number && !matches!(name.as_str(), "clone" | "to_owned" | "into" | "try_into");
        let mine = if same { vec![] } else { mine };
        let found = found.filter(|_| !same);
        // one of a trait that isn't read may be the one, on the number itself or on a `&mut` to it
        if !number && mine.is_empty() && matches!(recv.thing, Thing::Value) && self.world.macros.strange_traits() {
            let mut out: BTreeSet<Field> = lent.lent.iter().chain(&lent.may).cloned().collect();
            out.extend(field.iter().filter(|_| place).cloned());
            out.retain(|f| self.number_field(f));
            if !out.is_empty() {
                self.written(&format!(".{name}"), out, m.method.span());
            }
        }
        if let (Some(mut v), true) = (Self::known(&name, &recv, &args), found.is_none() || same) {
            if !mine.is_empty() {
                v = v.opened();
            }
            match name.as_str() {
                "clone" | "to_owned" => v = self.copy(v),
                "load_mut" | "borrow_mut" | "get_mut" => v.shared = false,
                _ => {}
            }
            // one of that name written for something else, such as a trait, may be the one after all
            if !same && (field.is_some() || recv.given() || args.iter().any(Val::given)) {
                for (i, _) in mine {
                    let (_, steps) = self.aside(|me| me.enter(i, Some(recv.clone()), args.clone()));
                    self.branch(&Val::named(String::new()), vec![steps, vec![]]);
                }
            }
            return v;
        }
        // on a number, a method that isn't Rust's own may write it, and `x.f()` hands `f` a `&mut x` unsaid
        let mut out = Self::lent(&args);
        let reads = READS.contains(&name.as_str()) || (on_number && shift::of_numbers(&name));
        if !reads {
            out.extend(recv.lent.iter().cloned());
            out.extend(field.filter(|_| on_number || name.ends_with("_assign")));
        }
        // the program's own method of that name may be on another type than this
        if found.is_none() {
            out.extend(recv.may.iter().filter(|_| !reads).cloned());
            self.written(&format!(".{name}"), out, m.method.span());
        }
        if mine.is_empty() && OVER.contains(&name.as_str()) {
            let to = if name == "clone_into" {
                args.first()
            } else {
                Some(&recv)
            };
            let now = args
                .first()
                .and_then(|v| v.whole.clone())
                .filter(|_| name == "set_inner");
            if let Some(to) = to {
                self.replaced(to, now.map(|w| *w), m.span());
            }
        }
        // any of them may be the one
        if found.is_none() && mine.len() > 1 {
            let each = mine
                .iter()
                .map(|(i, _)| self.aside(|me| me.enter(*i, Some(recv.clone()), args.clone())));
            let (vals, ways): (Vec<Val>, Vec<_>) = each.collect::<Vec<_>>().into_iter().unzip();
            self.branch(&Val::named(String::new()), ways);
            return Val::blur(&vals);
        }
        match found.or(mine.first().copied()).map(|m| m.0) {
            Some(i) => self.enter(i, Some(recv), args),
            None => {
                let mut all = vec![recv];
                all.extend(args);
                let apart = all.len() == 1 && APART.contains(&name.as_str());
                // `risk.healthy(loan)?`. Without the `?` it may as well be `list.push(loan);`
                match self.handed(&all[1..]).is_empty() {
                    true if apart => Val {
                        holds: BTreeSet::new(),
                        ..Val::blur(&all)
                    },
                    true => Val::blur(&all),
                    false => Val {
                        vouched: false,
                        ..self.outside_gives(all, true)
                    },
                }
            }
        }
    }

    /// `let w: Wrap = loan.into();` runs a `from` the program wrote, if it wrote one: any of them may be the one.
    fn made_from(&mut self, name: &str, v: &Val) -> Option<Val> {
        let from = match name {
            "into" => "from",
            "try_into" => "try_from",
            _ => return None,
        };
        if !v.given() {
            return None;
        }
        let all: Vec<usize> = (self.whole())
            .filter(|(_, f)| f.name == from && f.home.ty.is_some())
            .map(|(i, _)| i)
            .collect();
        if all.is_empty() {
            return None;
        }
        let each: Vec<_> = (all.into_iter())
            .map(|i| self.aside(|me| me.enter(i, None, vec![v.clone()])))
            .collect();
        let (mut vals, mut ways): (Vec<Val>, Vec<_>) = each.into_iter().unzip();
        ways.push(vec![]);
        vals.push(v.clone());
        self.branch(&Val::named(String::new()), ways);
        Some(Val::blur(&vals))
    }

    fn call(&mut self, c: &syn::ExprCall) -> Val {
        // in two steps, so that what is needed to find the function isn't on the stack while it is read
        let at_once = c.args.iter().any(|a| matches!(body::bare(a), Expr::Closure(_)))
            && self.is_rusts(&path_of(&c.func), &AT_ONCE);
        let each = |a: &Expr| match body::bare(a) {
            Expr::Closure(k) if at_once => {
                let (mut v, steps) = self.aside(|me| me.closure(k, None));
                v.unsure(false);
                v.fixed = None;
                // an array of none calls it for none
                self.branch(&Val::named(String::new()), vec![steps, vec![]]);
                v
            }
            _ => self.eval(a),
        };
        let args = c.args.iter().map(each).collect();
        self.called_by(&c.func, args, c.span())
    }

    /// Whether this is one of these functions of Rust's own, by its whole path, and nothing of the program's.
    fn is_rusts(&self, path: &[String], all: &[&str]) -> bool {
        let Some(first) = path.first() else { return false };
        let ours = self.local(first).is_some() || self.names.iter().any(|n| n.contains_key(first));
        let real = self.world.macros.standard(path).map(|p| p.join("::"));
        !ours && self.world.macros.rusts(path) && real.is_some_and(|p| all.contains(&p.as_str()))
    }

    fn called_by(&mut self, func: &Expr, args: Vec<Val>, at: Span) -> Val {
        match self.meant(func, args, at) {
            Meant::Done(v) => *v,
            Meant::Enter(i, me, args) => self.enter(i, me.map(|v| *v), args),
        }
    }

    /// Which function a call is of, or what it gives when there is none to read.
    fn meant(&mut self, func: &Expr, args: Vec<Val>, span: Span) -> Meant {
        let done = |v| Meant::Done(Box::new(v));
        let path = path_of(func);
        if path.is_empty() {
            if let Expr::Closure(k) = body::bare(func) {
                return done(self.closure(k, Some(args)));
            }
            // `(ops.take)(loan)`, `all[0](loan)`: a function the program keeps somewhere
            let f = self.eval(func);
            self.runs(&f);
            let who = body::written(func).unwrap_or_else(|| "this function".into());
            return done(self.somewhere(&who, args, span));
        }
        let name = path.last().cloned().unwrap_or_default();
        if let [name] = path.as_slice() {
            // a value first, then a function written in a block around this, as Rust reads a bare name
            if let Some(v) = self.local(name) {
                if let Thing::Closure(i) = v.thing {
                    let c = self.closures[i].clone();
                    return done(self.closure(&c, Some(args)));
                }
                let v = self.by_now(v);
                self.runs(&v);
                return done(self.somewhere(name, args, span));
            }
            if let Some(i) = self.names.iter().rev().find_map(|n| n.get(name)).copied() {
                return match self.kept(i) {
                    true => done(self.somewhere(name, args, span)),
                    false => Meant::Enter(i, None, args),
                };
            }
        }
        let here = self.calls.last().map(|(i, _)| self.home(*i)).unwrap_or_default();
        let of = |name: &str| -> Vec<(usize, Home)> {
            (self.whole())
                .filter(|(_, f)| f.name == name && !f.instruction)
                .map(|(i, f)| (i, f.home.clone()))
                .collect()
        };
        let (mut found, lost) = self.world.macros.meant(&path, &here, &of);
        // `Vault::take(loan)` with `take` written in a trait: which types have it isn't followed, so it may be meant
        let maybe = found.is_empty() && path.len() > 1 && args.iter().any(Val::given);
        if maybe {
            found = (of(&name).into_iter())
                .filter(|(_, h)| h.ty.is_some())
                .map(|(i, _)| i)
                .collect();
        }
        if lost && found.is_empty() {
            return done(self.somewhere(&path.join("::"), args, span));
        }
        if found.iter().any(|i| self.kept(*i)) {
            return done(self.somewhere(&path.join("::"), args, span));
        }
        let mut each = vec![];
        for i in &found {
            let i = *i;
            let method = self.whole().any(|(n, f)| n == i && f.self_ty.is_some());
            let mut args = args.clone();
            let me = (method && !args.is_empty()).then(|| args.remove(0));
            if found.len() == 1 && !maybe {
                return Meant::Enter(i, me.map(Box::new), args);
            }
            each.push(self.aside(|me_| me_.enter(i, me, args)));
        }
        // a name that could be either of two is read as both
        if !each.is_empty() {
            let (vals, mut ways): (Vec<Val>, Vec<_>) = each.into_iter().unzip();
            if maybe {
                ways.push(vec![]);
            }
            self.branch(&Val::named(String::new()), ways);
            return done(Val::blur(&vals));
        }
        if self.world.macros.made(&name) {
            return done(self.somewhere(&path.join("::"), args, span));
        }
        let mem = path.iter().rev().nth(1).is_some_and(|m| m == "mem" || m == "ptr");
        let v = self.elsewhere(func, span, &path, &name, mem, args);
        done(self.may_open(&name, &apart(func), span, v))
    }

    /// What a function that isn't the program's gives.
    fn elsewhere(
        &mut self,
        func: &Expr,
        span: Span,
        path: &[String],
        name: &str,
        mem: bool,
        mut args: Vec<Val>,
    ) -> Val {
        let rusts = self.world.macros.rusts(path);
        // it is over without being called
        if rusts && matches!(name, "drop" | "forget") && args.iter().all(|v| !v.given()) {
            return Val::named(String::new());
        }
        if rusts && MADE_UP.contains(&name) && args.iter().all(|v| !v.given()) {
            let to = quote::ToTokens::to_token_stream(func).to_string();
            if name != "transmute" || !to.contains('<') || to.contains("mut") || to.contains('*') {
                return Self::astray();
            }
        }
        if self.is_rusts(path, &LOOKS) {
            return Val::blur(&args);
        }
        // `other::identity((&mut loan.collateral, amount))` can do anything with what it is lent. `Some` can't.
        let made = path.len() == 1 && ["Some", "Ok", "Err"].contains(&name);
        let trusted = ["black_box", "identity"].contains(&name) || !Self::lent(&args).is_empty();
        if trusted && !made && !self.world.macros.rusts(path) {
            return self.anothers(path, args, span);
        }
        match (name, args.len()) {
            ("take", 1) if mem => {
                self.put(&args[0], Val::default(), span);
                args.remove(0).read()
            }
            ("replace", 2) if mem => {
                self.stored(None, &args[0], &[&args[1]]);
                self.put(&args[0], args[1].clone(), span);
                args.remove(0).read()
            }
            ("swap", 2) if mem => {
                self.stored(None, &args[0], &[&args[1]]);
                self.stored(None, &args[1], &[&args[0]]);
                self.put(&args[0], args[1].clone().read(), span);
                self.put(&args[1], args[0].clone().read(), span);
                Val::named(String::new())
            }
            ("min" | "max", 2) => {
                let r = args.remove(1);
                product(args.remove(0), r, false).loose()
            }
            ("Some" | "Ok", 1) => args.remove(0).when(vec![]),
            ("Err", _) => Val::blur(&args).when(vec![Test::never()]),
            (n, 1) if SAME.contains(&n) => {
                let mut words = HashSet::new();
                body::words(quote::ToTokens::to_token_stream(func), &mut words);
                let v = args.remove(0);
                let below = v.signed() || words.iter().any(|w| syn::parse_str(w).is_ok_and(|t| signed(&t)));
                let v = v.sign(below);
                match n {
                    "try_from" => v.when(vec![]),
                    _ => v.opened(),
                }
            }
            (over, 2) if OVER.contains(&over) || (mem && over.starts_with("write")) => {
                let (to, now) = if over == "clone_into" { (1, 0) } else { (0, 1) };
                let whole = args[now].whole.clone().filter(|_| over != "clone_from");
                if mem {
                    self.stored(None, &args[to], &[&args[now]]);
                }
                match Self::target(&args[to]) {
                    None if args[to].lent.is_empty() => self.replaced(&args[to], whole.map(|w| *w), span),
                    _ => self.put(&args[to], args[now].clone(), span),
                }
                Val::named(String::new())
            }
            ("reload", 1) => {
                self.replaced(&args[0], None, span);
                Val::named(String::new())
            }
            // `black_box(loan)` is still the loan
            ("black_box" | "identity", 1) => args.remove(0),
            _ => self.anothers(path, args, span),
        }
    }

    /// What a function nobody here can read may do with what it is handed, and what it gives.
    fn anothers(&mut self, path: &[String], args: Vec<Val>, span: Span) -> Val {
        self.written(&path.join("::"), Self::lent(&args), span);
        self.through(&path.join("::"), &args, span);
        self.mixed(&args);
        args.iter().for_each(|v| self.runs(v));
        if !self.world.macros.rusts(path) {
            args.iter().for_each(|v| more(&mut self.at_end, &v.later));
        }
        self.outside_gives(args, self.world.macros.outside(path))
    }

    /// The accounts behind a bare pointer can be written by whoever has it: `core::ptr::copy(new, loan, 1)`.
    fn through<'v>(&mut self, who: &str, all: impl IntoIterator<Item = &'v Val>, at: Span) {
        let all: BTreeSet<_> = (all.into_iter().filter(|v| v.raw))
            .flat_map(|v| self.behind(v))
            .collect();
        self.unread(who, all, at);
    }

    /// Something that can't be read is handed all of these, and may put any of them in another: `Vec::push(list, loan)`.
    /// Nothing can be put in an account but data.
    fn mixed(&mut self, all: &[Val]) {
        for (i, to) in all.iter().enumerate() {
            if matches!(to.thing, Thing::Value) {
                let others: Vec<&Val> = all
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, v)| v)
                    .collect();
                self.stored(None, to, &others);
            }
        }
    }

    /// Whether a function found by name is a `static` or a `const` that isn't a closure.
    fn kept(&self, i: usize) -> bool {
        self.funcs.get(i).map_or_else(|| self.func(i).kept, |f| f.kept)
    }

    /// A call of a function the program keeps in something: which one it is by now isn't followed.
    fn somewhere(&mut self, who: &str, args: Vec<Val>, at: Span) -> Val {
        let all: BTreeSet<_> = args.iter().flat_map(|v| self.behind(v)).collect();
        self.unread(who, all, at);
        self.written(who, Self::lent(&args), at);
        self.mixed(&args);
        args.iter().for_each(|v| self.runs(v));
        Val::blur(&args)
    }

    /// What a function that isn't in this file gives back. One from another crate that is handed a whole account may
    /// have looked at all of it, as it is at this moment.
    fn outside_gives(&mut self, args: Vec<Val>, outside: bool) -> Val {
        let whole = |v: &Val| !matches!(v.thing, Thing::Value | Thing::Closure(_));
        // `Wrap(loan)` is something with the loan in it
        if !outside {
            return Val::blur(&args);
        }
        let mut v = Val::blur(&args);
        for (account, data) in self.handed(&args) {
            for name in self.world.data_fields.get(&data).into_iter().flat_map(|f| f.keys()) {
                let field = Field {
                    account: account.clone(),
                    data: data.clone(),
                    name: name.clone(),
                };
                v.reads.insert(field, self.order);
            }
        }
        let vouched = args.iter().any(whole);
        let why = vec![v.opaque()];
        Val { vouched, ..v.when(why) }
    }

    /// Read one of the program's own functions where it is called.
    fn enter(&mut self, i: usize, me: Option<Val>, args: Vec<Val>) -> Val {
        let funcs = self.funcs;
        let inner = (i >= funcs.len()).then(|| self.func(i));
        let f = inner.as_deref().unwrap_or_else(|| &funcs[i]);
        let before: Vec<usize> = self.calls.iter().filter(|(j, _)| *j == i).map(|(_, id)| *id).collect();
        // What a function hands itself can move one param along each time, so it is read once for every param and
        // once more. From there on it goes the way it went before, and what it gives back is unknown.
        if before.len() > f.params.len() + usize::from(me.is_some()) {
            let id = before[before.len() - 1];
            self.facts.steps.push(Step::Again(id, false));
            return Val {
                call: Some(id),
                ..Val::blur(me.iter().chain(&args))
            };
        }
        if self.calls.len() > DEEP {
            self.facts.lost = true;
            return Val::blur(me.iter().chain(&args));
        }
        // round again, a value written once is not the same one
        let again = !before.is_empty();
        let outer = replace(&mut self.scopes, vec![HashMap::new()]);
        let sees = i.checked_sub(funcs.len()).map(|i| self.inner[i].1.clone());
        let names = replace(&mut self.names, sees.unwrap_or_default());
        if let Some(mut v) = me {
            // no line is that far down
            v.at = Some((usize::MAX, i));
            self.scopes[0].insert("self".into(), v);
        }
        for ((p, t), v) in f.params.iter().zip(args) {
            let v = match v.thing {
                Thing::Value => {
                    let below = v.signed() || signed(t);
                    let v = self.pointed(v, t);
                    self.param(p, t).unwrap_or(v.sign(below))
                }
                _ => v,
            };
            self.bind(p, if again { v.loose() } else { v });
        }
        self.called += 1;
        let id = self.called;
        self.calls.push((i, id));
        let before = take(&mut self.returned);
        let (under, since) = (take(&mut self.under), take(&mut self.since));
        let around = take(&mut self.around);
        self.tail = true;
        let (mut v, steps) = self.aside(|me| me.block(&f.block));
        (self.under, self.since) = (under, since);
        self.around = around;
        self.facts.steps.push(Step::Call(id, steps, false));
        let mut returned = replace(&mut self.returned, before);
        // `return x;` as the last line is `x`
        if matches!(f.block.stmts.last(), Some(Stmt::Expr(Expr::Return(_), _))) {
            v = returned.pop().unwrap_or(v);
        }
        self.calls.pop();
        self.scopes = outer;
        self.names = names;
        if let Some(t) = &f.output {
            v = self.said(v, t);
            if signed(t) {
                v = v.sign(true);
            }
        }
        Self::back(v, returned, id).some(false)
    }

    /// A param whose type is one of the program's accounts.
    fn param(&self, p: &Pat, t: &Type) -> Option<Val> {
        let mut inner = t;
        while matches!(type_name(inner).as_deref(), Some("Account" | "Box" | "AccountLoader")) {
            inner = type_args(inner).pop()?;
        }
        let data = type_name(inner).filter(|d| self.world.data_fields.contains_key(d))?;
        let mut names = vec![];
        bound(p, &mut names);
        // `n: Loan` is the function's own, and no account
        let own = matches!(t, Type::Path(_)) && type_name(t).as_ref() == Some(&data);
        Some(Val {
            copied: own.then_some(self.order),
            ..Val::thing(Thing::Account(names.pop()?.0, data))
        })
    }
}

/// More rounds than this, and it is not known what is in what.
const ROUNDS: usize = 16;

fn read<'w>(i: usize, funcs: &'w [Func], world: &'w World<'w>) -> Facts {
    let mut put_in = PutIn::new();
    for _ in 0..ROUNDS {
        let (facts, found) = read_with(put_in.clone(), i, funcs, world);
        if found == put_in {
            return facts;
        }
        put_in = found;
    }
    Facts {
        lost: true,
        ..read_with(put_in, i, funcs, world).0
    }
}

fn read_with<'w>(put_in: PutIn, i: usize, funcs: &'w [Func], world: &'w World<'w>) -> (Facts, PutIn) {
    let f = &funcs[i];
    let mut r = reader(i, funcs, world);
    r.put_in = put_in;
    if !f.instruction {
        return (r.alone(i), r.put_in);
    }
    for (p, _) in &f.params {
        let mut names = vec![];
        bound(p, &mut names);
        let fixed = matches!(p, Pat::Ident(i) if i.mutability.is_none() && i.by_ref.is_none());
        for (n, _) in names {
            let mut v = Val::named(format!("${n}"));
            v.terms[0].same = Some(if fixed { format!("${n}") } else { String::new() });
            r.scopes[0].insert(n, v);
        }
    }
    // what Anchor stops on before any of it
    let accounts = r.table.map(|t| t.accounts.as_slice()).unwrap_or_default();
    for a in accounts {
        let all = accounts.iter();
        let scope = all
            .filter_map(|a| Some((a.name.clone(), r.account(&a.name)?)))
            .collect();
        for rule in &a.rules {
            let Ok(rule) = syn::parse2::<Expr>(rule.iter().cloned().collect()) else {
                continue;
            };
            r.scopes.push(HashMap::clone(&scope));
            r.tail = false;
            let v = r.eval(&rule);
            r.check(&v, a.span, How::Error);
            r.scopes.pop();
        }
    }
    r.tail = true;
    r.block(&f.block);
    if !r.at_end.is_empty() {
        // after the instruction's own end, however it came to it
        let steps = take(&mut r.facts.steps);
        r.called += 1;
        r.facts.steps.push(Step::Call(r.called, steps, true));
        let last = Val {
            later: take(&mut r.at_end),
            ..Val::default()
        };
        r.runs(&last);
    }
    (r.facts, r.put_in)
}

fn reader<'w>(i: usize, funcs: &'w [Func], world: &'w World<'w>) -> Reader<'w> {
    let f = &funcs[i];
    let table = f
        .table
        .as_ref()
        .and_then(|name| world.tables.iter().find(|t| t.name == *name));
    Reader {
        world,
        funcs,
        table,
        scopes: vec![HashMap::from([("ctx".to_string(), Val::thing(Thing::Ctx))])],
        calls: vec![(i, 0)],
        called: 0,
        returned: vec![],
        under: vec![],
        since: vec![],
        around: vec![],
        order: 0,
        names_given: 0,
        steps: 0,
        facts: Facts::default(),
        inner: vec![],
        met: HashMap::new(),
        seen: HashSet::new(),
        names: vec![],
        closures: vec![],
        open: 0,
        tail: true,
        put_in: PutIn::new(),
        kept: HashMap::new(),
        at_end: vec![],
    }
}

/// One side of `loan.lender == bank.key()`.
#[derive(PartialEq)]
enum Side {
    /// The address of an account of the instruction.
    Of(String),
    /// A key stored in one.
    In(String, String),
}

fn side(e: &Expr) -> Option<Side> {
    // the account behind `loan`, `*loan` and `loan.load()?`
    fn who(e: &Expr) -> Option<String> {
        match body::bare(e) {
            Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => who(&u.expr),
            Expr::Reference(r) => who(&r.expr),
            Expr::Try(t) => who(&t.expr),
            Expr::MethodCall(m) if m.args.is_empty() && matches!(&*m.method.to_string(), "load" | "as_ref") => {
                who(&m.receiver)
            }
            e => name_of(e),
        }
    }
    match body::bare(e) {
        Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => side(&u.expr),
        Expr::Reference(r) => side(&r.expr),
        Expr::MethodCall(m) if m.method == "key" && m.args.is_empty() => {
            side(&m.receiver).or_else(|| who(&m.receiver).map(Side::Of))
        }
        Expr::Field(f) => match &f.member {
            Member::Named(m) => Some(Side::In(who(&f.base)?, m.to_string())),
            Member::Unnamed(_) => None,
        },
        _ => None,
    }
}

/// How to write something that isn't read so that it is. `x.checked_add(n)` on a `&mut` may be a trait's.
fn followed(who: &str) -> String {
    match who.strip_prefix('.') {
        Some(n) if FOLLOWED.contains(&n) || READS.contains(&n) && !LOOSE.contains(&n) => format!(
            "a trait from code tock hasn't read can have a `{who}` of its own, which comes first on a `&mut`: write \
             `(*x){who}(..)` for Rust's own"
        ),
        _ => format!("write `{who}` as a fn, which tock follows"),
    }
}

/// How many `*` are in front of `e`.
fn stars(e: &Expr) -> usize {
    match e {
        Expr::Paren(p) => stars(&p.expr),
        Expr::Group(g) => stars(&g.expr),
        Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => 1 + stars(&u.expr),
        _ => 0,
    }
}

/// The pairs that have to be equal for `e` to be true.
fn equals(e: &Expr, out: &mut Vec<(Side, Side)>) {
    let Expr::Binary(b) = body::bare(e) else { return };
    match b.op {
        BinOp::And(_) => {
            equals(&b.left, out);
            equals(&b.right, out);
        }
        BinOp::Eq(_) => out.extend(side(&b.left).zip(side(&b.right))),
        _ => {}
    }
}

/// Whether a word in an account's `seeds` or `address` is written in the program, so nobody picks it: a constant, or a
/// path to one. What the caller sends can have a name in capitals too.
fn constant(word: &str, table: &Table) -> bool {
    let sent = table.args.iter().any(|a| a == word) || table.accounts.iter().any(|a| a.name == word);
    !sent && (word.starts_with(char::is_uppercase) || word == "crate" || word == "self")
}

/// Which keys stored in the account are those of someone who signs, and by way of which others: `(Loan, lender)` for
/// `has_one = lender` with `lender: Signer`, and `(Loan, desk)` with `(Desk, admin)` when the desk's admin signs. Only
/// what a constraint says is equal. A key in `seeds` may be anyone's, the owner's too, and says nothing here.
fn keys(table: &Table, account: &str, world: &World) -> BTreeSet<(String, String)> {
    let find = |n: &str| table.accounts.iter().find(|x| x.name == n);
    let mut same = vec![];
    for rule in table.accounts.iter().flat_map(|a| &a.rules) {
        if let Ok(rule) = syn::parse2::<Expr>(rule.iter().cloned().collect()) {
            equals(&rule, &mut same);
        }
    }
    // an account there is only one of, whose own key signs: the program's settings, and their admin
    let fixed = |a: &Account| {
        let mut words = vec![];
        guard::free_idents(a.seeds.as_deref().unwrap_or_default(), &mut words);
        words.extend(a.address.iter().chain(&a.seeds_of).cloned());
        let named = a.address.is_empty() && a.seeds.as_ref().is_none_or(|s| s.is_empty());
        !named && !a.created && words.iter().all(|w| constant(w, table))
    };
    let mut out = BTreeSet::new();
    let mut open: Vec<&str> = vec![account];
    open.extend(table.accounts.iter().filter(|a| fixed(a)).map(|a| a.name.as_str()));
    let mut seen: HashSet<&str> = open.iter().copied().collect();
    let mut found: Vec<(&str, &str, &str, String)> = vec![];
    let mut signed: HashSet<&str> = HashSet::new();
    while let Some(name) = open.pop() {
        let Some(data) = find(name).and_then(|a| a.data.as_ref()) else {
            continue;
        };
        let stored = |k: &String| world.data_keys.get(data).is_some_and(|all| all.contains(k));
        for (l, r) in same.iter().flat_map(|(l, r)| [(l, r), (r, l)]) {
            let (Side::In(a, k), Side::Of(b)) = (l, r) else {
                continue;
            };
            let Some(b) = find(b).filter(|_| a == name && stored(k)) else {
                continue;
            };
            if b.signer {
                signed.insert(name);
                out.insert((data.clone(), k.clone()));
            } else {
                found.push((name, &b.name, data, k.clone()));
                if seen.insert(&b.name) {
                    open.push(&b.name);
                }
            }
        }
    }
    // `loan.desk` counts once the desk's own key signs, however many are between them
    while let Some(i) = found.iter().position(|(_, b, ..)| signed.contains(b)) {
        let (a, _, data, k) = found.swap_remove(i);
        signed.insert(a);
        out.insert((data.to_string(), k));
    }
    out
}

/// Whether another key signs for this move than the ones the limit is set for: a lender who seizes, an admin who
/// settles.
fn someone_else(l: &Limit, account: &str, table: &Table, world: &World) -> bool {
    let all = keys(table, account, world);
    // by its name: the owner may be kept in the loan here and in its position there
    let mut names = all.iter().map(|k| &k.1);
    !all.is_empty() && !l.anyone && names.all(|n| l.keys.iter().all(|k| k.1 != *n))
}

/// Whether a key written in the program signs, as in `#[account(address = ADMIN)] admin: Signer`.
fn fixed_key_signs(table: &Table) -> bool {
    let fixed = |a: &Account| !a.address.is_empty() && a.address.iter().all(|w| constant(w, table));
    table.accounts.iter().any(|a| a.signer && fixed(a))
}

/// Whether an account is found by the key of someone who signs: `seeds = [b"ask", owner.key().as_ref()]`.
fn found_by_a_signer(table: &Table, account: &str) -> bool {
    let mut words = vec![];
    let seeds = table.accounts.iter().find(|a| a.name == account);
    guard::free_idents(seeds.and_then(|a| a.seeds.as_deref()).unwrap_or_default(), &mut words);
    table.accounts.iter().any(|a| a.signer && words.contains(&a.name))
}

/// The fields, of any account, that an instruction puts a number in which was picked by whoever the limit is set for:
/// `market.fees = amount`, and `loan.collateral -= market.fees` in the next one.
struct Picked<'l> {
    limit: &'l Limit<'l>,
    /// By account type and name, and whether it is ever put in an account that was there before.
    fields: HashMap<(String, String), bool>,
}

impl<'l> Picked<'l> {
    fn by(limit: &'l Limit<'l>, all: &[(&Table, &Facts)], world: &World) -> Picked<'l> {
        let fields = HashMap::new();
        let mut picked = Picked { limit, fields };
        // what goes from one account to another takes one more round for each
        loop {
            let mut more = picked.fields.clone();
            for (table, facts) in all {
                for (f, _) in staged(facts, &|t| picked.gives(t, table, world)) {
                    // what other code did to a field in another instruction says nothing about who picked it
                    let known = facts.moves.iter().any(|m| m.field == *f && m.unread.is_none());
                    let there = !created(table, &f.account);
                    let theirs = there && (someone_else(limit, &f.account, table, world) || fixed_key_signs(table));
                    if known && !theirs {
                        *more.entry((f.data.clone(), f.name.clone())).or_default() |= there;
                    }
                }
            }
            if more == picked.fields {
                return picked;
            }
            picked.fields = more;
        }
    }

    /// Whether an amount is what one of these fields holds. One that is only set where its account is made is the
    /// caller's when that account is theirs: a request, and not the program's settings. In the account the limit is on
    /// it is what was agreed at the start.
    fn gives(&self, t: &Term, table: &Table, world: &World) -> bool {
        let l = self.limit;
        let Some(f) = &t.pure else { return false };
        if f.data == l.data && (f.name == l.keep || f.name == l.need) {
            return false;
        }
        let own = || {
            let named = |k: &(String, String)| l.keys.iter().any(|x| x.1 == k.1);
            keys(table, &f.account, world).iter().any(named) || found_by_a_signer(table, &f.account)
        };
        match self.fields.get(&(f.data.clone(), f.name.clone())) {
            Some(true) => true,
            Some(false) => f.data != l.data && own(),
            None => false,
        }
    }
}

/// Two fields one instruction holds together: `keep` has to stay large enough for `need`.
struct Limit<'f> {
    data: String,
    keep: String,
    need: String,
    by: &'f Func,
    line: usize,
    /// The keys that sign where it is checked.
    keys: BTreeSet<(String, String)>,
    /// It is checked somewhere that no key is shown to sign.
    anyone: bool,
    /// Every check of the two is one field against the other, so it still holds when both go down by the same.
    down: bool,
    /// And when both go up by the same.
    up: bool,
}

/// What `f` holds together: a check, on what the move leaves, that a larger `keep` helps to pass
/// and a larger `need` makes harder, in an instruction that lowers `keep` or raises a debt.
fn limits<'f>(f: &'f Func, table: &Table, facts: &Facts, world: &World, out: &mut Vec<Limit<'f>>) {
    for m in &facts.moves {
        let owed = world.owed.contains(&(m.field.data.clone(), m.field.name.clone()));
        if m.unread.is_some() || created(table, &m.field.account) || !(m.lowers || owed) {
            continue;
        }
        for c in &facts.checks {
            for t in c.tests.iter().filter(|t| t.kind == Kind::AtLeast && !t.aimed) {
                let side = |f: &Field| -> Option<(Pull, BTreeSet<usize>)> {
                    let mut pulls = vec![];
                    let mut terms = BTreeSet::new();
                    for (i, term) in t.terms.iter().enumerate() {
                        if let Some(p) = term.fields.get(f) {
                            pulls.push(if term.minus { p.turned() } else { *p });
                            terms.insert(i);
                        }
                    }
                    let first = *pulls.first()?;
                    pulls.iter().all(|p| *p == first).then_some((first, terms))
                };
                let want = if m.lowers { Pull::Up } else { Pull::Down };
                let Some((_, mine)) = side(&m.field).filter(|s| s.0 == want) else {
                    continue;
                };
                let others: BTreeSet<&Field> = t.terms.iter().flat_map(|x| x.fields.keys()).collect();
                for o in others {
                    let same = o.account == m.field.account && o.data == m.field.data && *o != m.field;
                    let Some((_, theirs)) = side(o).filter(|s| same && s.0 == want.turned()) else {
                        continue;
                    };
                    // y * in / (x + in) uses both in one number: a price, not a limit
                    if !mine.is_disjoint(&theirs) {
                        continue;
                    }
                    // paying a price out of a balance is no limit on the balance
                    if m.by.reads.contains_key(o) {
                        continue;
                    }
                    let counts = !names(&m.by.terms).is_disjoint(&names(&t.terms))
                        || m.by.reads.keys().any(|f| *f != m.field && side(f).is_some());
                    if c.order < m.order && !counts {
                        continue;
                    }
                    let (keep, need) = if m.lowers { (&m.field, o) } else { (o, &m.field) };
                    // `debt <= collateral`, and a part of the collateral falls by less than all of it
                    let of = |f: &Field, up: bool| {
                        let mut all = t.terms.iter().filter(|x| x.fields.contains_key(f));
                        let one = all
                            .next()
                            .filter(|x| (if up { x.pure.as_ref() == Some(f) } else { x.part }) && !x.signed);
                        one.is_some_and(|x| x.fields.len() == 1) && all.next().is_none()
                    };
                    let (down, up) = (of(keep, false) && of(need, true), of(keep, true) && of(need, true));
                    let keys = keys(table, &m.field.account, world);
                    let known =
                        (out.iter_mut()).find(|l| l.data == keep.data && l.keep == keep.name && l.need == need.name);
                    if let Some(l) = known {
                        (l.down, l.up) = (l.down && down, l.up && up);
                        l.anyone |= keys.is_empty();
                        l.keys.extend(keys);
                    } else {
                        out.push(Limit {
                            data: keep.data.clone(),
                            keep: keep.name.clone(),
                            need: need.name.clone(),
                            by: f,
                            line: c.line,
                            down,
                            up,
                            anyone: keys.is_empty(),
                            keys,
                        });
                    }
                }
            }
        }
    }
}

fn created(table: &Table, account: &str) -> bool {
    table.accounts.iter().any(|a| a.name == account && a.created)
}

fn names(terms: &[Term]) -> BTreeSet<&String> {
    terms
        .iter()
        .flat_map(|t| t.names.iter().filter(|n| !n.is_empty()))
        .collect()
}

fn is_err(e: &Expr) -> bool {
    match body::bare(e) {
        Expr::Macro(m) => macro_name(&m.mac) == "err",
        Expr::Call(c) => matches!(&*c.func, Expr::Path(p) if p.path.is_ident("Err")),
        _ => false,
    }
}

/// The steps around one of the moves, from the outside in, each with its place in the list it is in.
fn way<'s>(steps: &'s [Step], to: usize, found: &mut Vec<(usize, &'s Step)>) -> bool {
    for (i, s) in steps.iter().enumerate() {
        found.push((i, s));
        let here = match s {
            Step::Move(m) => *m == to,
            Step::Branch { ways, .. } => ways.iter().any(|w| way(w, to, found)),
            Step::Loop { body, .. } | Step::Labelled(_, body) | Step::Call(_, body, _) => way(body, to, found),
            _ => false,
        };
        if here {
            return true;
        }
        found.pop();
    }
    false
}

/// Whether any of these calls itself.
fn loops_back(steps: &[Step]) -> bool {
    steps.iter().any(|s| match s {
        Step::Again(..) => true,
        Step::Branch { ways, .. } => ways.iter().any(|w| loops_back(w)),
        Step::Loop { body, .. } | Step::Labelled(_, body) | Step::Call(_, body, _) => loops_back(body),
        _ => false,
    })
}

/// For each move, the one that makes up for it: of the other field, the same way, by the same amount. One makes up for
/// one, and only when both are made each time round, neither under an `if` the other isn't in.
fn pairs(l: &Limit, facts: &Facts) -> HashMap<usize, usize> {
    let mut out = HashMap::new();
    let mut used = HashSet::new();
    let of = |m: &Move, name: &String| {
        m.field.data == l.data && m.field.name == *name && m.unread.is_none() && !m.over && !m.either && !m.late
    };
    let by = |m: &Move| -> Option<Vec<(bool, String)>> {
        let one = |t: &Term| Some((t.minus, t.same.clone().filter(|s| !s.is_empty())?));
        let mut all: Vec<_> = m.by.terms.iter().map(one).collect::<Option<_>>()?;
        all.sort();
        (!all.is_empty()).then_some(all)
    };
    let mut ways: HashMap<usize, Vec<(usize, &Step)>> = HashMap::new();
    let all = |lowers: bool| {
        if lowers {
            (&l.keep, &l.need, l.down)
        } else {
            (&l.need, &l.keep, l.up)
        }
    };
    for (i, m) in facts.moves.iter().enumerate() {
        let (mine, other, holds) = all(m.lowers);
        let Some(amount) = by(m).filter(|_| holds && of(m, mine)) else {
            continue;
        };
        for (j, x) in facts.moves.iter().enumerate() {
            let fits = of(x, other) && x.lowers == m.lowers && x.field.account == m.field.account;
            if !fits || used.contains(&j) || by(x).as_ref() != Some(&amount) {
                continue;
            }
            for k in [i, j] {
                ways.entry(k).or_insert_with(|| {
                    let mut found = vec![];
                    way(&facts.steps, k, &mut found);
                    found
                });
            }
            let (a, b) = (&ways[&i], &ways[&j]);
            let shared = a.iter().zip(b).take_while(|(a, b)| std::ptr::eq(a.1, b.1)).count();
            let plain = |w: &[(usize, &Step)]| {
                (w.iter()).all(|s| matches!(s.1, Step::Move(_) | Step::Call(..) | Step::Labelled(..)))
            };
            // under two sides of one `if`, they are never both made
            let apart = shared > 0 && matches!(a[shared - 1].1, Step::Branch { .. });
            let round = a[..shared].iter().any(|s| matches!(s.1, Step::Loop { .. }));
            let same_list = !apart || one_list(a[shared - 1].1, a[shared].1, b[shared].1);
            if plain(&a[shared..]) && plain(&b[shared..]) && same_list && !(round && (m.old || x.old)) {
                used.insert(j);
                out.insert(i, j);
                break;
            }
        }
    }
    if !out.is_empty() && loops_back(&facts.steps) {
        out.clear();
    }
    out
}

/// Whether two steps are on one side of a branch.
fn one_list(branch: &Step, a: &Step, b: &Step) -> bool {
    let Step::Branch { ways, .. } = branch else {
        return false;
    };
    let has = |w: &[Step], s: &Step| w.iter().any(|x| std::ptr::eq(x, s));
    ways.iter().any(|w| has(w, a) && has(w, b))
}

/// The fields that hold a number the caller picked, and from which move on: `loan.staged = amount`. One that is worked
/// out from another of them does too, and one that is given a number `from` another instruction.
fn staged<'x>(facts: &'x Facts, from: &dyn Fn(&Term) -> bool) -> Vec<(&'x Field, usize)> {
    let mut out: Vec<(&Field, usize)> = vec![];
    loop {
        let before = out.len();
        for m in &facts.moves {
            let picked = m.unread.is_some() || m.by.terms.iter().any(|t| t.said() || holds_one(t, m, &out) || from(t));
            if picked && !out.iter().any(|(f, _)| *f == &m.field) {
                out.push((&m.field, m.order));
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// Whether what moves is worked out from one of these other fields, after the caller's number went into it.
fn holds_one(t: &Term, m: &Move, staged: &[(&Field, usize)]) -> bool {
    (staged.iter()).any(|(f, from)| *f != &m.field && *from < m.order && t.fields.contains_key(*f))
}

/// Whether a check was worked out with the move already in it: `debt <= collateral - amount`.
fn counts(m: &Move, t: &Test) -> bool {
    !names(&m.by.terms).is_disjoint(&names(&t.terms))
        || (m.by.reads.keys()).any(|f| *f != m.field && t.reads.contains_key(f))
}

/// Whether a check covers a move, by when it is made.
#[derive(Clone, Copy, Default)]
struct Covers {
    /// Made after the move.
    after: bool,
    /// Made before it.
    before: bool,
    /// Nothing is needed, so no move that lowers what is kept matters.
    free: bool,
}

/// Where a move stands on one way through: made or not, covered by a check since, covered by one before,
/// or free. A [`Set`] of these has one bit for each of the thirty-two.
const MADE: u8 = 1;
const COVERED: u8 = 2;
const AHEAD: u8 = 4;
const FREE: u8 = 8;
/// Made again with nothing to cover the time before, so one that makes up for it once is not enough.
const TWICE: u8 = 16;
type Set = u32;

fn states(set: Set) -> impl Iterator<Item = u8> {
    (0..32).filter(move |s| set & 1 << s != 0)
}

fn each(set: Set, f: impl Fn(u8) -> u8) -> Set {
    states(set).fold(0, |all, s| all | 1 << f(s))
}

/// Made, and nothing covers it.
fn open(state: u8) -> bool {
    state & MADE != 0 && state & (COVERED | FREE) == 0
}

/// Where the ways through some steps end: at their end, at a `return`, and at a `break` or a `continue` of each loop
/// or labelled block around them.
#[derive(Clone, Copy, Default)]
struct Ends {
    on: Set,
    back: Set,
    out: [Set; NESTED],
    next: [Set; NESTED],
}

impl Ends {
    /// The ways that left before the end, as well.
    fn left(&mut self, other: &Ends) {
        self.back |= other.back;
        for (mine, more) in [(&mut self.out, &other.out), (&mut self.next, &other.next)] {
            mine.iter_mut().zip(more).for_each(|(a, b)| *a |= b);
        }
    }

    fn all(&self) -> Set {
        self.out
            .iter()
            .chain(&self.next)
            .fold(self.on | self.back, |a, b| a | b)
    }
}

/// One move, followed through its instruction with one limit in mind.
struct Follow<'a> {
    limit: &'a Limit<'a>,
    facts: &'a Facts,
    i: usize,
    /// Where a branch or a loop ends, from where it was entered: nested ones are asked again and again.
    done: RefCell<HashMap<(*const Step, Set), Ends>>,
    /// For each call being followed: what it is entered with, where it ends as far as is known, and whether it
    /// calls itself.
    again: RefCell<HashMap<usize, (Set, Set, bool)>>,
    /// How many steps it took so far.
    far: Cell<usize>,
    /// It is in a call nobody passes the error of on, where an error is one more way back.
    dropped: Cell<bool>,
    /// The move that makes up for this one, and whether it comes first.
    pair: Option<(usize, bool)>,
}

impl Follow<'_> {
    /// Every way through that ends well checks what the move leaves.
    fn held(&self) -> bool {
        let e = self.run(&self.facts.steps, 1);
        self.far.get() <= FAR && !states(e.all()).any(open)
    }

    /// Where a call ends. One that calls itself is followed until nothing new comes out: at first the call inside
    /// ends nowhere, then where the way through without it ends, and so on.
    fn call(&self, id: usize, inside: &[Step], from: Set) -> Set {
        self.again.borrow_mut().insert(id, (from, 0, false));
        loop {
            let (from, out, _) = self.again.borrow()[&id];
            let w = self.run(inside, from);
            let mut calls = self.again.borrow_mut();
            let now = calls.get_mut(&id).expect("the call being followed");
            now.1 |= w.all();
            let (to, end, itself) = *now;
            if itself {
                // what was worked out on the way holds only for what was known then
                self.done.borrow_mut().clear();
            }
            if !itself || (to, end) == (from, out) {
                calls.remove(&id);
                return end;
            }
        }
    }

    /// What another move does to where this one stands.
    fn other(&self, j: usize, from: Set) -> Set {
        let (l, m, x) = (self.limit, &self.facts.moves[self.i], &self.facts.moves[j]);
        if x.field.data != l.data || x.field.account != m.field.account {
            return from;
        }
        // no debt left, no limit
        let none = x.field.name == l.need && x.by.terms.is_empty() && !x.either && !x.over && x.unread.is_none();
        if none {
            let free = if m.lowers { FREE } else { 0 };
            return each(from, |s| s | free);
        }
        // what was true before it isn't any more, unless a check had both in it
        let any = x.unread.is_some() || x.over;
        let worse = match m.lowers {
            true => x.field.name == l.need && (any || !x.lowers),
            false => x.field.name == l.keep && (any || x.lowers),
        };
        if worse {
            let mut tests = self.facts.checks.iter().flat_map(|c| &c.tests);
            let ahead = if tests.any(|t| counts(m, t) && counts(x, t)) {
                0
            } else {
                AHEAD
            };
            return each(from, |s| {
                let was = if s & MADE != 0 && s & FREE != 0 { COVERED } else { 0 };
                (s | was) & !(FREE | ahead)
            });
        }
        match self.pair {
            Some((pair, true)) if pair == j => each(from, |s| s | AHEAD),
            Some((pair, false)) if pair == j => {
                each(from, |s| s | if s & MADE != 0 && s & TWICE == 0 { COVERED } else { 0 })
            }
            _ => from,
        }
    }

    /// `known`: true because of a branch, so its other side has to stand on its own, and which way it points matters.
    fn covers(&self, tests: &[Test], known: bool) -> Covers {
        let mut all = Covers::default();
        for t in tests {
            let c = self.one(t, known);
            all.after |= c.after;
            all.before |= c.before;
            all.free |= c.free;
        }
        all
    }

    fn one(&self, t: &Test, known: bool) -> Covers {
        if t.kind == Kind::Either {
            let sides: Vec<Covers> = t.sides.iter().map(|s| self.covers(s, known)).collect();
            return Covers {
                after: sides.iter().all(|c| c.after || c.free),
                before: sides.iter().all(|c| c.before || c.free),
                free: sides.iter().all(|c| c.free),
            };
        }
        let (l, m) = (self.limit, &self.facts.moves[self.i]);
        // of the very account that moved: another one that is healthy says nothing about it
        let read = |name: &str| {
            (t.reads.iter())
                .filter(|(f, _)| f.data == l.data && f.account == m.field.account && f.name == name)
                .map(|r| *r.1)
                .max()
        };
        let (Some(need), keep) = (read(&l.need), read(&l.keep)) else {
            return Covers::default();
        };
        let is_need = |f: &Field| f.data == l.data && f.account == m.field.account && f.name == l.need;
        // nothing is needed: true before `keep` goes down is true after
        let none = match t.terms.as_slice() {
            [x] => {
                x.pure.as_ref().is_some_and(is_need) && (t.kind == Kind::Equal || (t.kind == Kind::AtLeast && x.minus))
            }
            _ => false,
        };
        if none {
            return Covers {
                after: need >= m.order,
                before: false,
                free: m.lowers,
            };
        }
        let Some(keep) = keep else { return Covers::default() };
        if (known || t.aimed) && !(self.points(t, &l.keep, Pull::Up) && self.points(t, &l.need, Pull::Down)) {
            return Covers::default();
        }
        let counts = counts(m, t);
        Covers {
            after: counts || if m.lowers { keep } else { need } >= m.order,
            before: counts,
            free: false,
        }
    }

    /// A larger `name` helps the test to hold, or for `Down` makes it harder.
    fn points(&self, t: &Test, name: &str, want: Pull) -> bool {
        let account = &self.facts.moves[self.i].field.account;
        t.kind == Kind::AtLeast
            && t.terms.iter().all(|x| {
                (x.fields.iter())
                    .filter(|(f, _)| f.data == self.limit.data && f.account == *account && f.name == name)
                    .all(|(_, p)| (if x.minus { p.turned() } else { *p }) == want)
            })
    }

    fn fork(&self, step: &Step, from: Set) -> Ends {
        let key = (step as *const Step, from);
        if let Some(e) = self.done.borrow().get(&key) {
            return *e;
        }
        let mut e = Ends::default();
        match step {
            Step::Branch { ways, asked, on } => {
                let l = self.limit;
                let ours = on
                    .keys()
                    .any(|f| f.data == l.data && (f.name == l.keep || f.name == l.need));
                for s in states(from) {
                    let ends: Vec<Ends> = ways.iter().map(|w| self.run(w, 1 << s)).collect();
                    let mut on = ends.iter().fold(0, |all, w| all | w.on);
                    let mut all = Ends::default();
                    ends.iter().for_each(|w| all.left(w));
                    // the program's own state picks the way, and one of them checks: that is its business
                    let good = |s: u8| {
                        if s & MADE != 0 {
                            !open(s)
                        } else {
                            s & (AHEAD | FREE) != 0
                        }
                    };
                    let checks = |w: &Ends| w.on != 0 && states(w.on).all(good);
                    if !asked && !ours {
                        if !good(s) && ends.iter().any(checks) {
                            on &= !(1 << s);
                        }
                        if open(s) {
                            all.back &= !(1 << s);
                        }
                    }
                    e.on |= on;
                    e.left(&all);
                }
            }
            Step::Loop {
                body,
                asked,
                endless,
                at,
            } => {
                let (mut seen, mut ran, mut out) = (from, 0, 0);
                loop {
                    let mut w = self.run(body, seen);
                    let round = w.on | take(&mut w.next[*at]);
                    ran |= round;
                    out |= take(&mut w.out[*at]);
                    e.left(&w);
                    if seen | round == seen {
                        break;
                    }
                    seen |= round;
                }
                e.on = match (endless, asked) {
                    (true, _) => out,
                    (_, true) => from | ran | out,
                    _ => ran | out,
                };
            }
            Step::Labelled(at, body) => {
                let mut w = self.run(body, from);
                w.on |= take(&mut w.out[*at]);
                e = w;
            }
            _ => {}
        }
        self.done.borrow_mut().insert(key, e);
        e
    }

    fn run(&self, steps: &[Step], from: Set) -> Ends {
        let mut e = Ends {
            on: from,
            ..Ends::default()
        };
        for s in steps {
            self.far.set(self.far.get() + 1);
            if e.on == 0 || self.far.get() > FAR {
                break;
            }
            match s {
                Step::Move(i) if *i == self.i => {
                    e.on = each(e.on, |s| {
                        let fine = s & AHEAD != 0 && !open(s);
                        let twice = if open(s) { TWICE } else { s & TWICE };
                        MADE | s & FREE | twice | if fine { COVERED } else { 0 }
                    });
                }
                Step::Move(j) => e.on = self.other(*j, e.on),
                Step::Check(i) => {
                    let c = &self.facts.checks[*i];
                    if self.dropped.get() && c.how == How::Error {
                        e.back |= e.on;
                    }
                    e.on = mark(e.on, self.covers(&c.tests, false));
                }
                Step::Known(tests) => e.on = mark(e.on, self.covers(tests, true)),
                Step::Branch { .. } | Step::Loop { .. } | Step::Labelled(..) => {
                    let w = self.fork(s, e.on);
                    e.left(&w);
                    e.on = w.on;
                }
                Step::Call(id, inside, passed) => {
                    let around = self.dropped.get();
                    self.dropped.set(around || !passed);
                    e.on = self.call(*id, inside, e.on);
                    self.dropped.set(around);
                }
                Step::Again(id, passed) => {
                    if let Some((from, end, itself)) = self.again.borrow_mut().get_mut(id) {
                        *from |= e.on;
                        *itself = true;
                        // it may have come back with an error from before any check in it
                        let early = if *passed { 0 } else { e.on | each(*end, |s| s & MADE) };
                        e.on = *end | early;
                    }
                }
                Step::Return => {
                    e.back |= e.on;
                    e.on = 0;
                }
                Step::Jump(to, again) => {
                    let all = if *again { &mut e.next } else { &mut e.out };
                    all[*to] |= e.on;
                    e.on = 0;
                }
                Step::Fail => {
                    if self.dropped.get() {
                        e.back |= e.on;
                    }
                    e.on = 0;
                }
                Step::Panic => e.on = 0,
            }
        }
        e
    }
}

fn mark(set: Set, c: Covers) -> Set {
    each(set, |s| {
        let made = c.after && s & MADE != 0;
        let (after, twice) = if made { (COVERED, TWICE) } else { (0, 0) };
        s & !twice | after | if c.before { AHEAD } else { 0 } | if c.free { FREE } else { 0 }
    })
}

/// SHI013 over every instruction.
pub fn check(funcs: &[Func], world: &World) -> Vec<Diag> {
    let all = || -> Vec<(&Func, &Table, Facts)> {
        (funcs.iter().enumerate())
            .filter(|(_, f)| f.instruction)
            .filter_map(|(i, f)| {
                let table = world.tables.iter().find(|t| Some(&t.name) == f.table.as_ref())?;
                Some((f, table, self::read(i, funcs, world)))
            })
            .collect()
    };
    let lent = || world.lent.all.borrow().len();
    let mut read = all();
    // what holds a `&mut` was read before it was known to what
    let mut had = 0;
    while world.lent.asked.get() && lent() > had {
        had = lent();
        read = all();
    }
    let mut found = vec![];
    let mut out = vec![];
    for (name, at) in &world.macros.taken {
        let (line, col, width) = body::place(*at, *at);
        out.push(
            Diag::error(
                format!("`{name}!` already means something here, and tock reads it as a check or a stop."),
                line,
                col,
                width,
                "a macro of the same name can do anything else",
            )
            .with_code("SHI013")
            .with_help("give this macro another name"),
        );
    }
    for (f, table, facts) in &read {
        if facts.lost {
            let (line, col, width) = body::place(f.block.span(), f.block.brace_token.span.open());
            out.push(
                Diag::error(
                    format!(
                        "`{}` is too much to follow, so no check on what it moves can be trusted.",
                        f.name
                    ),
                    line,
                    col,
                    width,
                    "calls inside calls, further than tock reads",
                )
                .with_code("SHI013")
                .with_help("split it into smaller instructions, or call fewer helpers from inside each other"),
            );
            continue;
        }
        limits(f, table, facts, world, &mut found);
    }
    // what Rust can run by itself: `drop`, an operator, `next`. No instruction shows where, so it stands on its own
    let nothing = Table {
        name: String::new(),
        args: vec![],
        accounts: vec![],
    };
    let given = |f: &Func| (f.given.as_ref()).is_some_and(|g| !world.macros.own_trait(&g.path));
    let mut alone: Vec<(&Func, Facts)> = vec![];
    if !found.is_empty() {
        alone = (funcs.iter().enumerate())
            .filter(|(_, f)| given(f))
            .map(|(i, f)| (f, self::read(i, funcs, world)))
            .collect();
        let calls: HashSet<&str> = funcs
            .iter()
            .filter(|f| !f.instruction)
            .map(|f| f.name.as_str())
            .collect();
        for at in world.macros.includes() {
            let (line, col, width) = body::place(at, at);
            out.push(
                Diag::error(
                    "`include!` puts the code of another file here, and tock can't read what it does to an account.",
                    line,
                    col,
                    width,
                    "that code has every name around it",
                )
                .with_code("SHI013")
                .with_help("write the code here"),
            );
        }
        for u in world.unread {
            let (line, col, width) = body::place(u.at, u.at);
            let d = Diag::error(u.says.clone(), line, col, width, u.why);
            out.push(d.with_code("SHI013").with_help(u.help));
        }
        for h in world.macros.hidden(&calls) {
            let (line, col, width) = body::place(h.at, h.at);
            let what = h.path.join("::");
            out.push(
                Diag::error(
                    format!("a macro writes this `impl {what}`, and tock can't read what it does to an account."),
                    line,
                    col,
                    width,
                    "Rust can run it where no call is written",
                )
                .with_code("SHI013")
                .with_help("write the `impl` out, without the macro"),
            );
        }
    }
    let mut all: Vec<(&Func, &Table, &Facts, bool)> = read.iter().map(|(f, t, x)| (*f, *t, x, false)).collect();
    all.extend(alone.iter().map(|(f, x)| (*f, &nothing, x, true)));
    let mut n = 0;
    while n < all.len() {
        let inside: &Facts = all[n].2;
        all.extend(inside.apart.iter().map(|(f, x)| (&**f, &nothing, x, true)));
        n += 1;
    }
    let written: Vec<(&Table, &Facts)> = all.iter().map(|(_, t, x, _)| (*t, *x)).collect();
    let picked: Vec<Picked> = found.iter().map(|l| Picked::by(l, &written, world)).collect();
    let mut places = HashSet::new();
    for (f, table, facts, alone) in all {
        let start = f.block.span().start();
        // one written inside a function is met by every instruction that calls it
        if alone && !places.insert((start.line, start.column)) {
            continue;
        }
        let first = out.len();
        if alone && facts.lost {
            let (line, col, width) = body::place(f.block.span(), f.block.brace_token.span.open());
            out.push(
                Diag::error(
                    format!(
                        "`{}` is too much to follow, and Rust can run it where no call is written.",
                        f.name
                    ),
                    line,
                    col,
                    width,
                    "calls inside calls, further than tock reads",
                )
                .with_code("SHI013")
                .with_help("split it into smaller functions"),
            );
        }
        let (mut said, mut handed) = (HashSet::new(), HashSet::new());
        let here = staged(facts, &|_| false);
        for (l, picked) in found.iter().zip(&picked) {
            if facts.lost {
                continue;
            }
            // both sides move together: a payment out of a held amount, a repayment from collateral
            let pair = pairs(l, facts);
            for (i, m) in facts.moves.iter().enumerate() {
                let (name, other) = if m.lowers {
                    (&l.keep, &l.need)
                } else {
                    (&l.need, &l.keep)
                };
                if m.field.data != l.data || m.field.name != *name || created(table, &m.field.account) {
                    continue;
                }
                // the caller's number, or a field one was put in: here, or in another instruction of the same signer
                let kept = |t: &Term| picked.gives(t, table, world);
                if !m.chosen() && !m.by.terms.iter().any(|t| holds_one(t, m, &here) || kept(t)) {
                    continue;
                }
                let follow = Follow {
                    limit: l,
                    facts,
                    i,
                    done: RefCell::default(),
                    again: RefCell::default(),
                    far: Cell::default(),
                    dropped: Cell::default(),
                    pair: pair.get(&i).map(|j| (*j, *j < i)),
                };
                // two moves of one account by the same unread code are one thing to say
                if m.unread.is_some() && !handed.insert((&m.field.account, &l.keep, &l.need)) {
                    continue;
                }
                let fine = someone_else(l, &m.field.account, table, world) || follow.held();
                if fine || !said.insert(m.field.clone()) {
                    continue;
                }
                let reads = |t: &Test, name: &str| t.reads.keys().any(|f| f.data == l.data && f.name == name);
                let looks = |c: &Check| c.tests.iter().any(|t| reads(t, &l.keep) && reads(t, &l.need));
                let how = if facts.checks.iter().any(looks) {
                    "can finish without checking what that leaves"
                } else {
                    "never checks it"
                };
                let (line, col, width) = m.at;
                let account = shown(&m.field.account);
                // the check it is held to may be its own, under an `if` or after a `return Ok(())`
                let own = !alone && f.name == l.by.name;
                let who_checks = match own {
                    true => format!("not every way through reaches the check on line {}", l.line),
                    false => format!("`{}` makes that check (line {})", l.by.name, l.line),
                };
                if m.over {
                    out.push(
                        Diag::error(
                            format!(
                                "`{}` writes all of `{account}` at once and {how}: `{account}.{}` against `{account}.{}`.",
                                f.name, l.keep, l.need,
                            ),
                            line,
                            col,
                            width,
                            format!("what these become isn't written out here, and {who_checks}"),
                        )
                        .with_code("SHI013")
                        .with_help(format!(
                            "check `{account}.{}` against `{account}.{}` after it, or set the fields one by one",
                            l.keep, l.need
                        )),
                    );
                    continue;
                }
                if let Some(who) = &m.unread {
                    out.push(
                        Diag::error(
                            format!(
                                "`{}` lets `{who}` reach `{account}` and {how}: `{account}.{}` against `{account}.{}`.",
                                f.name, l.keep, l.need,
                            ),
                            line,
                            col,
                            width,
                            format!("tock can't read what `{who}` does, and {who_checks}"),
                        )
                        .with_code("SHI013")
                        .with_help(format!(
                            "{}, or check `{account}.{}` against `{account}.{}` after it",
                            followed(who),
                            l.keep,
                            l.need
                        )),
                    );
                    continue;
                }
                out.push(
                    Diag::error(
                        format!(
                            "`{}` {} `{}` and {how} against `{account}.{other}`.",
                            f.name,
                            if m.lowers { "lowers" } else { "raises" },
                            m.field.shown(),
                        ),
                        line,
                        col,
                        width,
                        match own {
                            true => who_checks,
                            false => format!("{who_checks}, and this is a way around it"),
                        },
                    )
                    .with_code("SHI013")
                    .with_help(match own {
                        true => format!(
                            "check `{}` against `{account}.{other}` every time it changes: \
                             outside the `if`, and before any `return Ok(..)`",
                            m.field.shown(),
                        ),
                        false => format!(
                            "after `{}` changes, check it against `{account}.{other}` the way `{}` does. \
                             put the check in a fn that both call, so the next instruction can't forget it",
                            m.field.shown(),
                            l.by.name
                        ),
                    }),
                );
            }
        }
        if let (true, Some(g)) = (alone, &f.given) {
            let (name, what) = (&f.name, g.path.join("::"));
            for d in &mut out[first..] {
                d.help = Some(format!(
                    "Rust can run the `{name}` of an `impl {what}` where no call of it is written, so an instruction \
                     can't be seen to check after it. do this in a fn, and call that fn where the check is",
                ));
            }
        }
    }
    out
}
