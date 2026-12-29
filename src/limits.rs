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
    self, again, bound, called, functions, leaves, macro_args, macro_name, name_of, path_of, type_args, type_name,
    Func, Home, Macros,
};
use crate::diag::Diag;
use crate::guard::{Account, Table};
use proc_macro2::Span;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::mem::{replace, take};
use std::rc::Rc;
use syn::spanned::Spanned;
use syn::{BinOp, Block, Expr, Item, Member, Pat, Stmt, Type, UnOp};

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
}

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
        format!("{}.{}", self.account, self.name)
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
    fn goes(self, p: &Pat) -> Option<bool> {
        match p {
            Pat::Wild(_) => Some(true),
            Pat::Ident(i) if i.subpat.is_none() && i.ident.to_string().chars().all(|c| !c.is_uppercase()) => Some(true),
            Pat::Lit(l) => Fixed::of(&l.lit).map(|f| f == self),
            Pat::Paren(x) => self.goes(&x.pat),
            Pat::Or(o) => {
                let each: Vec<Option<bool>> = o.cases.iter().map(|c| self.goes(c)).collect();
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
}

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
        for v in all {
            for t in &v.terms {
                term.names.extend(t.names.iter().cloned());
            }
            merge(&mut reads, &v.reads);
            lent.extend(v.lent.iter().cloned());
        }
        term.fields = reads.keys().map(|f| (f.clone(), Pull::Either)).collect();
        Val {
            terms: vec![term],
            reads,
            lent,
            ..Val::default()
        }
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
        self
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
        }
    }

    /// The caller has a say in it, or nothing here says who does: something unknown is in it, and no field of the program's.
    fn open(&self) -> bool {
        let any = |f: fn(&String) -> bool| self.terms.iter().any(|t| t.names.iter().any(f));
        any(|n| n.starts_with('$')) || (self.reads.is_empty() && any(|n| n.is_empty()))
    }
}

/// More terms or conditions than this in one value, and only what it was read from is kept.
const LONG: usize = 256;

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
        lent: BTreeSet::new(),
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
        terms: v.terms.into_iter().map(|t| Term { pure: None, ..t }).collect(),
        tests: vec![],
        lent: BTreeSet::new(),
        ..v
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
}

impl Move {
    /// The caller says how much, or it is all there is. Interest and fees the program works out are not.
    fn chosen(&self) -> bool {
        let all = |t: &Term| t.pure.as_ref() == Some(&self.field);
        let param = |t: &Term| t.names.iter().any(|n| n.starts_with('$'));
        self.unread.is_some()
            || self.by.terms.is_empty()
            || self.by.terms.iter().any(|t| param(t) || (self.lowers && all(t)))
    }
}

/// A condition the instruction stops on.
#[derive(Clone, Debug)]
struct Check {
    order: usize,
    tests: Vec<Test>,
    line: usize,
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
    },
    /// A function's own steps, with a number to know this call by: a `return` in it ends it and no more.
    Call(usize, Vec<Step>),
    /// The call of this number, made again from inside itself.
    Again(usize),
    Return,
    Break,
    /// The whole transaction fails.
    Fail,
}

/// What one instruction does.
#[derive(Default)]
struct Facts {
    moves: Vec<Move>,
    checks: Vec<Check>,
    steps: Vec<Step>,
    /// Accounts handed whole to code this can't read.
    unseen: HashSet<String>,
    /// Too much to read.
    lost: bool,
}

/// How many calls deep a helper is followed, how many expressions one instruction may take, and how many steps
/// one move may be followed through. No program gets near them. One that does is refused, not let through unread.
const DEEP: usize = 64;
const MANY: usize = 100_000;
const FAR: usize = 10_000_000;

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
    order: usize,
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
}

/// name -> which function, for each block around it, the innermost last.
type Names = Vec<HashMap<String, usize>>;

/// Methods and calls that give back what they are given.
const SAME: [&str; 22] = [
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
];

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

    fn bind(&mut self, p: &Pat, v: Val) {
        match p {
            Pat::Ident(i) if i.subpat.is_none() => {
                let v = if i.mutability.is_some() { v.loose() } else { v };
                self.scopes.last_mut().unwrap().insert(i.ident.to_string(), v);
            }
            Pat::Type(t) => self.bind(&t.pat, v),
            Pat::Paren(x) => self.bind(&x.pat, v),
            Pat::Reference(r) => self.bind(&r.pat, v),
            _ => {
                let mut names = vec![];
                bound(p, &mut names);
                let part = Val::blur([&v]);
                let scope = self.scopes.last_mut().unwrap();
                scope.extend(names.into_iter().map(|(n, _)| (n, part.clone())));
            }
        }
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
            let bare = matches!(item, Item::Fn(_));
            let mut found = vec![];
            if let (Item::Fn(f), Some(i)) = (item, self.met.get(&(at.line, at.column))) {
                names.insert(f.sig.ident.to_string(), *i);
                continue;
            }
            if !bare && !self.seen.insert((at.line, at.column)) {
                continue;
            }
            functions(again(item), &here.module, &mut found);
            for f in found {
                let i = self.funcs.len() + self.inner.len();
                if bare {
                    self.met.insert((at.line, at.column), i);
                    names.insert(f.name.clone(), i);
                }
                self.inner.push((Rc::new(f), vec![]));
                new.push(i - self.funcs.len());
            }
        }
        self.names.push(names);
        for i in new {
            self.inner[i].1 = self.names.clone();
        }
    }

    fn block(&mut self, b: &Block) -> Val {
        self.meet(b);
        self.scopes.push(HashMap::new());
        let mut last = Val::named(String::new());
        for s in &b.stmts {
            last = match s {
                Stmt::Local(l) => {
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
                                let held = self.note(&Val::blur([&v]), i.expr.span());
                                let (_, otherwise) = self.aside(|me| me.eval(other));
                                self.branch(&v, vec![vec![Step::Check(held)], otherwise]);
                            }
                            v
                        }
                        None => Val::named(String::new()),
                    };
                    self.bind(&l.pat, v);
                    Val::named(String::new())
                }
                Stmt::Expr(e, semi) => {
                    let v = self.eval(e);
                    if semi.is_some() {
                        Val::named(String::new())
                    } else {
                        self.ends(e);
                        v
                    }
                }
                Stmt::Macro(m) => {
                    let v = self.mac(&m.mac);
                    if m.semi_token.is_none() && macro_name(&m.mac) == "err" {
                        self.facts.steps.push(Step::Fail);
                    }
                    v
                }
                Stmt::Item(_) => Val::named(String::new()),
            };
        }
        self.scopes.pop();
        self.names.pop();
        last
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

    fn check(&mut self, v: &Val, at: Span) {
        let held = self.note(v, at);
        self.facts.steps.push(Step::Check(held));
    }

    /// Write down a condition the instruction stops on, for the caller to place among the steps.
    fn note(&mut self, v: &Val, at: Span) -> usize {
        let order = self.next();
        self.facts.checks.push(Check {
            order,
            tests: v.holds(),
            line: at.start().line,
        });
        self.facts.checks.len() - 1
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

    /// `Err(..)` or `err!(..)` as what a block comes to.
    fn ends(&mut self, e: &Expr) {
        if is_err(e) {
            self.facts.steps.push(Step::Fail);
        }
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
        if !now.terms.is_empty() {
            let me = |t: &Term| !t.minus && t.pure.as_ref() == Some(&field);
            match by.terms.iter().position(me) {
                Some(me) => {
                    by.terms.remove(me);
                    let Some(down) = by.terms.first().map(|t| t.minus) else {
                        return;
                    };
                    either = by.terms.iter().any(|t| t.minus != down);
                }
                None => either = true,
            }
        }
        by.reads = (by.terms.iter())
            .flat_map(|t| t.fields.keys().map(|f| (f.clone(), self.order)))
            .collect();
        let lowers = by.terms.first().is_none_or(|t| t.minus);
        if either {
            self.moved(field.clone(), !lowers, by.clone(), at);
        }
        self.moved(field, lowers, by, at);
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
            None => self.written("this reference", to.lent.clone(), at),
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
        let mut all = self.handed(&vals);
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

    /// Read `f` where it only runs when `on` says so.
    fn inside<T>(&mut self, on: &Val, f: impl FnOnce(&mut Self) -> T) -> (T, Vec<Step>) {
        self.under.push(on.clone());
        let all = self.aside(f);
        self.under.pop();
        all
    }

    /// One of these, whichever `on` picks.
    fn one_of(on: &Val, all: &[Val]) -> Val {
        if all.iter().any(|v| v.fixed.is_some()) {
            return Val::blur(all.iter().chain([on]));
        }
        Val::blur(all)
    }

    fn assign(&mut self, left: &Expr, now: Val, target: &Val) {
        if let Some(f) = Self::target(target) {
            self.write(f, now, body::place(left.span(), left.span()));
            return;
        }
        // `*r = x`, with `r` one of several fields or part of something that holds one
        if !target.lent.is_empty() && !matches!(left, Expr::Path(_)) {
            let who = body::written(left).unwrap_or_else(|| "this reference".into());
            return self.written(&who, target.lent.clone(), left.span());
        }
        if let Some(name) = name_of(left) {
            let now = self.picked(now);
            if let Some(v) = self.scopes.iter_mut().rev().find_map(|s| s.get_mut(&name)) {
                // in a branch the old value may be the one that counts, so what it was read from stays
                *v = now.with_reads(&v.clone()).loose();
            }
        }
    }

    /// `&mut e`.
    fn lend(&mut self, e: &Expr) -> Val {
        let mut v = self.place(e);
        v.lent.extend(Self::target(&v));
        v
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
        let v = self.worth(e);
        let v = match e {
            // a number read through a reference is a copy
            Expr::Unary(_) | Expr::Cast(_) | Expr::Binary(_) => v.read(),
            _ => v,
        };
        match e {
            Expr::Lit(_) | Expr::Paren(_) | Expr::Group(_) | Expr::Unary(_) | Expr::Path(_) => v,
            Expr::Binary(_) | Expr::Call(_) | Expr::If(_) | Expr::Match(_) => v,
            Expr::Reference(r) if r.mutability.is_none() => v,
            Expr::Block(b) if b.label.is_none() => v,
            _ => v.loose(),
        }
    }

    fn worth(&mut self, e: &Expr) -> Val {
        self.steps += 1;
        if self.steps > MANY {
            self.facts.lost = true;
            return Val::named(String::new());
        }
        match e {
            Expr::Lit(l) => {
                let zero = matches!(&l.lit, syn::Lit::Int(i) if i.base10_parse::<u128>().is_ok_and(|v| v == 0));
                Val {
                    fixed: Fixed::of(&l.lit),
                    terms: if zero { vec![] } else { vec![Term::default()] },
                    ..Val::default()
                }
            }
            Expr::Paren(p) => self.eval(&p.expr),
            Expr::Group(g) => self.eval(&g.expr),
            Expr::Reference(r) if r.mutability.is_some() => self.lend(&r.expr),
            Expr::RawAddr(r) => self.lend(&r.expr),
            Expr::Reference(r) => self.eval(&r.expr),
            Expr::Cast(c) => self.eval(&c.expr),
            Expr::Unary(u) => {
                let v = self.eval(&u.expr);
                match u.op {
                    UnOp::Neg(_) => v.negated(),
                    UnOp::Not(_) => not(&v),
                    _ => v,
                }
            }
            Expr::Path(p) => {
                if let Some(name) = name_of(e) {
                    if let Some(v) = self.local(&name) {
                        let v = v.clone();
                        // handed on, so it can be called from anywhere
                        if let Thing::Closure(i) = v.thing {
                            let c = self.closures[i].clone();
                            return self.closure(&c, None);
                        }
                        return v;
                    }
                }
                let last = p.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
                // a constant is a plain number
                if last.chars().any(|c| c.is_ascii_uppercase()) && !last.chars().any(|c| c.is_ascii_lowercase()) {
                    return Val {
                        terms: vec![Term::default()],
                        ..Val::default()
                    };
                }
                Val::named(last)
            }
            Expr::Field(f) => {
                let base = self.eval(&f.base);
                let name = match &f.member {
                    Member::Named(m) => m.to_string(),
                    Member::Unnamed(i) => i.index.to_string(),
                };
                match base.thing {
                    Thing::Ctx if name == "accounts" => Val::thing(Thing::Accounts),
                    Thing::Ctx => Val::named(format!("ctx.{name}")),
                    Thing::Accounts => self.account(&name).unwrap_or_else(|| Val::named(name)),
                    Thing::Account(account, data) => {
                        let field = Field { account, data, name };
                        let term = Term {
                            pure: Some(field.clone()),
                            fields: BTreeMap::from([(field.clone(), Pull::Up)]),
                            ..Term::default()
                        };
                        Val {
                            terms: vec![term],
                            reads: Reads::from([(field, self.order)]),
                            ..Val::default()
                        }
                    }
                    Thing::Value | Thing::Closure(_) => {
                        // args.amount is one thing the caller picks, args.price another
                        let mut v = Val::blur([&base]);
                        for t in &mut v.terms {
                            t.names = t.names.iter().map(|n| format!("{n}.{name}")).collect();
                        }
                        v
                    }
                }
            }
            Expr::Index(i) => {
                let v = self.eval(&i.expr);
                self.eval(&i.index);
                Val::blur([&v])
            }
            Expr::Binary(b) => self.binary(b),
            Expr::Assign(a) => {
                let now = self.eval(&a.right);
                let target = self.place(&a.left);
                self.assign(&a.left, now, &target);
                Val::named(String::new())
            }
            Expr::Try(t) => {
                let v = self.eval(&t.expr);
                // `a.checked_sub(b).ok_or(..)?` stops when b is more than a
                if v.reads.len() > 1 {
                    let seen = Val {
                        reads: v.reads.clone(),
                        ..Val::default()
                    };
                    self.check(&seen, t.span());
                }
                self.ends(&t.expr);
                v
            }
            Expr::Macro(m) => self.mac(&m.mac),
            Expr::MethodCall(m) => self.method(m),
            Expr::Call(c) => self.call(c),
            Expr::If(i) => {
                self.scopes.push(HashMap::new());
                let cond = self.eval(&i.cond);
                // only one side ever runs
                if let Some(Fixed::Is(yes)) = cond.fixed {
                    let v = if yes {
                        self.block(&i.then_branch)
                    } else {
                        Val::default()
                    };
                    self.scopes.pop();
                    return match &i.else_branch {
                        Some((_, e)) if !yes => self.eval(e),
                        _ => v,
                    };
                }
                let holds = cond.holds();
                let mut yes = vec![Step::Known(holds.clone())];
                let mut no = vec![Step::Known(fails(&holds))];
                if leaves(&i.then_branch) {
                    no.push(Step::Check(self.note(&not(&cond), i.cond.span())));
                }
                if matches!(&i.else_branch, Some((_, e)) if matches!(&**e, Expr::Block(b) if leaves(&b.block))) {
                    yes.push(Step::Check(self.note(&cond, i.cond.span())));
                }
                let (a, steps) = self.inside(&cond, |me| me.block(&i.then_branch));
                yes.extend(steps);
                self.scopes.pop();
                let other = i.else_branch.as_ref().map(|(_, e)| e);
                let (b, steps) = self.inside(&cond, |me| other.map(|e| me.eval(e)).unwrap_or_default());
                no.extend(steps);
                self.branch(&cond, vec![yes, no]);
                Self::one_of(&cond, &[a, b])
            }
            Expr::Let(l) => {
                let v = self.eval(&l.expr);
                self.bind(&l.pat, v.clone());
                Val::blur([&v])
            }
            Expr::Match(m) => self.arms(m),
            Expr::Block(b) => self.block(&b.block),
            Expr::Unsafe(u) => self.block(&u.block),
            Expr::Loop(l) => {
                let (_, body) = self.aside(|me| me.block(&l.body));
                self.facts.steps.push(Step::Loop {
                    body,
                    asked: false,
                    endless: true,
                });
                Val::named(String::new())
            }
            Expr::While(w) => {
                self.scopes.push(HashMap::new());
                let cond = self.eval(&w.cond);
                if cond.fixed == Some(Fixed::Is(false)) {
                    self.scopes.pop();
                    return Val::named(String::new());
                }
                let (_, body) = self.aside(|me| me.block(&w.body));
                self.scopes.pop();
                self.facts.steps.push(Step::Loop {
                    body,
                    asked: cond.open(),
                    endless: cond.fixed == Some(Fixed::Is(true)),
                });
                Val::named(String::new())
            }
            Expr::ForLoop(f) => {
                let times = self.times(&f.expr);
                let over = self.eval(&f.expr);
                if times == Some(0) {
                    return Val::named(String::new());
                }
                self.scopes.push(HashMap::new());
                self.bind(&f.pat, Val::blur([&over]));
                let (_, body) = self.aside(|me| me.block(&f.body));
                self.scopes.pop();
                self.facts.steps.push(Step::Loop {
                    body,
                    asked: times.is_none() && over.open(),
                    endless: false,
                });
                Val::named(String::new())
            }
            Expr::Closure(c) => self.closure(c, None),
            Expr::Return(r) => {
                if let Some(e) = &r.expr {
                    let v = self.eval(e);
                    self.ends(e);
                    let v = self.picked(v);
                    self.returned.push(v);
                }
                self.facts.steps.push(Step::Return);
                Val::named(String::new())
            }
            Expr::Break(b) => {
                if let Some(e) = &b.expr {
                    self.eval(e);
                }
                self.facts.steps.push(Step::Break);
                Val::named(String::new())
            }
            Expr::Continue(_) => {
                self.facts.steps.push(Step::Break);
                Val::named(String::new())
            }
            Expr::Tuple(t) => self.all(t.elems.iter()),
            Expr::Array(a) => self.all(a.elems.iter()),
            Expr::Struct(s) => self.all(s.fields.iter().map(|f| &f.expr).chain(s.rest.as_deref())),
            Expr::Repeat(r) => self.all([&*r.expr, &*r.len].into_iter()),
            Expr::Const(c) => self.block(&c.block),
            Expr::TryBlock(t) => self.block(&t.block),
            Expr::Await(a) => self.eval(&a.base),
            // nothing says when it runs, or whether it does
            Expr::Async(a) => {
                let (v, steps) = self.aside(|me| me.block(&a.block));
                self.branch(&Val::named(String::new()), vec![steps, vec![]]);
                v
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
        self.open += 1;
        let (v, steps) = self.aside(|me| me.eval(&c.body));
        self.open -= 1;
        self.called += 1;
        self.facts.steps.push(Step::Call(self.called, steps));
        self.returned = outer;
        self.scopes.pop();
        v
    }

    fn arms(&mut self, m: &syn::ExprMatch) -> Val {
        let on = self.eval(&m.expr);
        if let Some(f) = on.fixed {
            // the arm it goes into, when every arm before it is known not to be the one
            let arm = m.arms.iter().find_map(|a| match f.goes(&a.pat) {
                Some(false) => None,
                goes => Some(goes.map(|_| a)),
            });
            if let Some(Some(arm)) = arm {
                self.scopes.push(HashMap::new());
                self.bind(&arm.pat, on);
                let v = self.eval(&arm.body);
                self.ends(&arm.body);
                self.scopes.pop();
                return v;
            }
        }
        let quits = |a: &syn::Arm| matches!(&*a.body, Expr::Return(_)) || Self::fails(&a.body);
        let held = (m.arms.iter().any(quits)).then(|| self.note(&Val::blur([&on]), m.expr.span()));
        let (mut all, mut ways) = (vec![], vec![]);
        // what the arms so far were for, which a later one is not
        let mut before: Vec<Vec<Test>> = vec![];
        for arm in &m.arms {
            let (v, mut steps) = self.inside(&on, |me| {
                me.scopes.push(HashMap::new());
                me.bind(&arm.pat, on.clone());
                if let Pat::Guard(g) = &arm.pat {
                    let v = me.eval(&g.guard);
                    me.facts.steps.push(Step::Known(v.holds()));
                }
                let v = me.eval(&arm.body);
                me.ends(&arm.body);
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
            steps.insert(0, Step::Known(known));
            if let (Some(c), false) = (held, quits(arm)) {
                steps.insert(0, Step::Check(c));
            }
            all.push(v);
            ways.push(steps);
        }
        self.branch(&on, ways);
        Self::one_of(&on, &all)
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
                product(a, r, false)
            }
            ("require" | "assert", [c, ..]) => {
                let v = self.eval(c);
                self.check(&v, m.span());
                nothing()
            }
            ("forbid", [c, ..]) => {
                let v = not(&self.eval(c));
                self.check(&v, m.span());
                nothing()
            }
            ("require_gte" | "require_gt", [a, b, ..]) => {
                let v = compare(&self.eval(a), &self.eval(b), Kind::AtLeast);
                self.check(&v, m.span());
                nothing()
            }
            ("require_eq" | "assert_eq", [a, b, ..]) => {
                let v = compare(&self.eval(a), &self.eval(b), Kind::Equal);
                self.check(&v, m.span());
                nothing()
            }
            ("fail" | "panic" | "unreachable" | "todo" | "unimplemented", all) => {
                let vals: Vec<Val> = all.iter().map(|a| self.eval(a)).collect();
                self.facts.steps.push(Step::Fail);
                Val::blur(&vals)
            }
            ("or_fail", [a, ..]) => {
                let v = self.eval(a);
                self.check(&v, m.span());
                v
            }
            _ => {
                let vals: Vec<Val> = args.iter().map(|a| self.eval(a)).collect();
                self.written(&format!("{name}!"), Self::lent(&vals), m.span());
                Val::blur(&vals)
            }
        }
    }

    /// What a method of Rust's own gives, for the ones a sum can be followed through.
    fn known(name: &str, recv: &Val, args: &[Val]) -> Option<Val> {
        let recv = recv.clone();
        let one = || args.first().cloned().unwrap_or_default();
        Some(match name {
            "checked_add" | "saturating_add" | "wrapping_add" => sum(recv, one()),
            "checked_sub" | "saturating_sub" | "wrapping_sub" => sum(recv, one().negated()),
            "checked_mul" | "saturating_mul" | "wrapping_mul" | "min" | "max" => product(recv, one(), false),
            "checked_div" | "saturating_div" | "wrapping_div" => product(recv, one(), true),
            "clone" | "to_owned" => recv.read(),
            n if SAME.contains(&n) => recv,
            _ => return None,
        })
    }

    fn method(&mut self, m: &syn::ExprMethodCall) -> Val {
        let recv = self.eval(&m.receiver);
        let args: Vec<Val> = m.args.iter().map(|a| self.eval(a)).collect();
        let name = m.method.to_string();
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
        let found = mine.iter().find(|m| m.1);
        // a method Rust has on every number, unless this is one the program wrote for this very type
        let number = field.as_ref().is_some_and(|f| self.number_field(f));
        if let (Some(v), true) = (Self::known(&name, &recv, &args), found.is_none() || number) {
            // one of that name written for something else, such as a trait, may be the one after all
            let given = |v: &Val| v.thing != Thing::Value || !v.lent.is_empty();
            if !number && (given(&recv) || args.iter().any(given)) {
                for (i, _) in mine {
                    let (_, steps) = self.aside(|me| me.enter(i, Some(recv.clone()), args.clone()));
                    self.branch(&Val::named(String::new()), vec![steps, vec![]]);
                }
            }
            return v;
        }
        // on a number, a method that isn't Rust's own may write it, and `x.f()` hands `f` a `&mut x` unsaid
        let mut out = Self::lent(&args);
        if !READS.contains(&name.as_str()) {
            out.extend(recv.lent.iter().cloned());
            out.extend(field.filter(|_| number || name.ends_with("_assign")));
        }
        // the program's own method of that name may be on another type than this
        if found.is_none() {
            self.written(&format!(".{name}"), out, m.method.span());
        }
        match found.or(mine.first()).map(|m| m.0) {
            Some(i) => self.enter(i, Some(recv), args),
            None => {
                self.unseen(&args);
                let mut all = vec![recv];
                all.extend(args);
                Val::blur(&all)
            }
        }
    }

    fn call(&mut self, c: &syn::ExprCall) -> Val {
        let mut args: Vec<Val> = c.args.iter().map(|a| self.eval(a)).collect();
        let path = path_of(&c.func);
        let name = path.last().cloned().unwrap_or_default();
        if let [name] = path.as_slice() {
            // a value first, then a function written in a block around this, as Rust reads a bare name
            if let Some(v) = self.local(name) {
                if let Thing::Closure(i) = v.thing {
                    let c = self.closures[i].clone();
                    return self.closure(&c, Some(args));
                }
                // a function kept in a variable: which one it is by now isn't followed
                let all = self.handed(&args);
                self.unread(name, all, c.span());
                self.written(name, Self::lent(&args), c.span());
                return Val::blur(&args);
            }
            if let Some(i) = self.names.iter().rev().find_map(|n| n.get(name)) {
                return self.enter(*i, None, args);
            }
        }
        let here = self.calls.last().map(|(i, _)| self.home(*i)).unwrap_or_default();
        let (at, homes): (Vec<(usize, bool)>, Vec<Home>) = (self.whole())
            .filter(|(_, f)| f.name == name && !f.instruction)
            .map(|(i, f)| ((i, f.self_ty.is_some()), f.home.clone()))
            .unzip();
        // a name that could be either of two is read as one that isn't here
        if let [i] = called(&path, &here, &homes.iter().collect::<Vec<_>>())[..] {
            let (i, method) = at[i];
            let me = (method && !args.is_empty()).then(|| args.remove(0));
            return self.enter(i, me, args);
        }
        let mem = path.iter().rev().nth(1).is_some_and(|m| m == "mem");
        match (name.as_str(), args.len()) {
            ("take", 1) if mem => {
                self.put(&args[0], Val::default(), c.span());
                args.remove(0).read()
            }
            ("replace", 2) if mem => {
                self.put(&args[0], args[1].clone(), c.span());
                args.remove(0).read()
            }
            ("swap", 2) if mem => {
                self.put(&args[0], args[1].clone().read(), c.span());
                self.put(&args[1], args[0].clone().read(), c.span());
                Val::named(String::new())
            }
            ("min" | "max", 2) => {
                let r = args.remove(1);
                product(args.remove(0), r, false).loose()
            }
            (n, 1) if SAME.contains(&n) => args.remove(0),
            _ => {
                self.unseen(&args);
                self.written(&path.join("::"), Self::lent(&args), c.span());
                Val::blur(&args)
            }
        }
    }

    /// Accounts passed whole to a function that isn't in this file: it may check anything.
    fn unseen(&mut self, args: &[Val]) {
        for a in args {
            match &a.thing {
                Thing::Account(_, data) => {
                    self.facts.unseen.insert(data.clone());
                }
                Thing::Ctx | Thing::Accounts => {
                    self.facts.unseen.extend(self.world.data_fields.keys().cloned());
                }
                Thing::Value | Thing::Closure(_) => {}
            }
        }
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
            self.facts.steps.push(Step::Again(before[before.len() - 1]));
            return Val::blur(me.iter().chain(&args));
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
        if let Some(v) = me {
            self.scopes[0].insert("self".into(), v);
        }
        for ((p, t), v) in f.params.iter().zip(args) {
            let v = match v.thing {
                Thing::Value => self.param(p, t).unwrap_or(v),
                _ => v,
            };
            self.bind(p, if again { v.loose() } else { v });
        }
        self.called += 1;
        let id = self.called;
        self.calls.push((i, id));
        let before = take(&mut self.returned);
        let under = take(&mut self.under);
        let (mut v, steps) = self.aside(|me| me.block(&f.block));
        self.under = under;
        self.facts.steps.push(Step::Call(id, steps));
        let mut returned = replace(&mut self.returned, before);
        // `return x;` as the last line is `x`
        if matches!(f.block.stmts.last(), Some(Stmt::Expr(Expr::Return(_), _))) {
            v = returned.pop().unwrap_or(v);
        }
        self.calls.pop();
        self.scopes = outer;
        self.names = names;
        // what an earlier `return` was worked out from counts too
        if v.fixed.is_some() && !returned.is_empty() {
            return Val::blur(returned.iter().chain([&v]));
        }
        returned.iter().fold(v, |v, r| v.with_reads(r))
    }

    /// A param whose type is one of the program's accounts.
    fn param(&self, p: &Pat, t: &Type) -> Option<Val> {
        let mut t = t;
        while matches!(type_name(t).as_deref(), Some("Account" | "Box" | "AccountLoader")) {
            t = type_args(t).pop()?;
        }
        let data = type_name(t).filter(|d| self.world.data_fields.contains_key(d))?;
        let mut names = vec![];
        bound(p, &mut names);
        Some(Val::thing(Thing::Account(names.pop()?.0, data)))
    }
}

fn read<'w>(i: usize, funcs: &'w [Func], world: &'w World<'w>) -> Facts {
    let f = &funcs[i];
    let table = f
        .table
        .as_ref()
        .and_then(|name| world.tables.iter().find(|t| t.name == *name));
    let mut r = Reader {
        world,
        funcs,
        table,
        scopes: vec![HashMap::from([("ctx".to_string(), Val::thing(Thing::Ctx))])],
        calls: vec![(i, 0)],
        called: 0,
        returned: vec![],
        under: vec![],
        order: 0,
        steps: 0,
        facts: Facts::default(),
        inner: vec![],
        met: HashMap::new(),
        seen: HashSet::new(),
        names: vec![],
        closures: vec![],
        open: 0,
    };
    for (p, _) in &f.params {
        let mut names = vec![];
        bound(p, &mut names);
        for (n, _) in names {
            let v = Val::named(format!("${n}"));
            r.scopes[0].insert(n, v);
        }
    }
    r.block(&f.block);
    r.facts
}

/// Whose signature lets someone into `a` here, as (account, field): `(Loan, owner)` for `has_one = owner`
/// with `owner` signing.
fn keys(table: &Table, a: &Account, world: &World) -> BTreeSet<(String, String)> {
    let Some(data) = &a.data else { return BTreeSet::new() };
    let account = |n: &str| table.accounts.iter().find(|x| x.name == n);
    let signs = |n: &str| account(n).is_some_and(|x| x.signer);
    let stored = world.data_keys.get(data).into_iter().flatten();
    let named: Vec<&String> = stored.filter(|k| a.binds.contains(k)).collect();
    let mut here: Vec<&String> = named.iter().filter(|k| signs(k)).copied().collect();
    if here.is_empty() && a.binds.iter().any(|b| signs(b)) {
        // constraint = loan.owner == user.key(), or seeds with `user` in them
        here = named.into_iter().filter(|k| account(k).is_none()).collect();
        if here.is_empty() {
            here = a.binds.iter().filter(|b| signs(b)).collect();
        }
    }
    here.into_iter().map(|k| (data.clone(), k.clone())).collect()
}

/// Whether another key signs for this instruction than the one the limit is set for: a lender who
/// seizes, an admin who settles.
fn someone_else(l: &Limit, table: &Table, world: &World) -> bool {
    let all: BTreeSet<_> = table.accounts.iter().flat_map(|a| keys(table, a, world)).collect();
    !all.is_empty() && !l.keys.is_empty() && all.is_disjoint(&l.keys)
}

/// Two fields one instruction holds together: `keep` has to stay large enough for `need`.
struct Limit<'f> {
    data: String,
    keep: String,
    need: String,
    by: &'f Func,
    line: usize,
    keys: BTreeSet<(String, String)>,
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
            for t in c.tests.iter().filter(|t| t.kind == Kind::AtLeast) {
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
                    let known = out
                        .iter()
                        .any(|l| l.data == keep.data && l.keep == keep.name && l.need == need.name);
                    if !known {
                        out.push(Limit {
                            data: keep.data.clone(),
                            keep: keep.name.clone(),
                            need: need.name.clone(),
                            by: f,
                            line: c.line,
                            keys: table
                                .accounts
                                .iter()
                                .filter(|a| a.name == m.field.account)
                                .flat_map(|a| keys(table, a, world))
                                .collect(),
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

/// Whether the account itself says nothing is needed before a move that lowers `keep`: `constraint = loan.debt == 0`.
fn bound_empty(l: &Limit, table: &Table) -> bool {
    let named = |a: &Account, f: &String| a.binds.contains(f);
    (table.accounts.iter()).any(|a| a.data.as_ref() == Some(&l.data) && named(a, &l.need) && !named(a, &l.keep))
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
/// or free. A [`Set`] of these has one bit for each of the sixteen.
const MADE: u8 = 1;
const COVERED: u8 = 2;
const AHEAD: u8 = 4;
const FREE: u8 = 8;
type Set = u16;

fn states(set: Set) -> impl Iterator<Item = u8> {
    (0..16).filter(move |s| set & 1 << s != 0)
}

fn each(set: Set, f: impl Fn(u8) -> u8) -> Set {
    states(set).fold(0, |all, s| all | 1 << f(s))
}

/// Made, and nothing covers it.
fn open(state: u8) -> bool {
    state & MADE != 0 && state & (COVERED | FREE) == 0
}

/// Where the ways through some steps end: at their end, at a `return`, at a `break`.
#[derive(Clone, Copy, Default)]
struct Ends {
    on: Set,
    back: Set,
    out: Set,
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
}

impl Follow<'_> {
    /// Every way through that ends well checks what the move leaves.
    fn held(&self) -> bool {
        let e = self.run(&self.facts.steps, 1);
        self.far.get() <= FAR && !states(e.on | e.back | e.out).any(open)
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
            now.1 |= w.on | w.back | w.out;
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
        let read = |name: &str| {
            (t.reads.iter())
                .filter(|(f, _)| f.data == l.data && f.name == name)
                .map(|r| *r.1)
                .max()
        };
        let (Some(need), keep) = (read(&l.need), read(&l.keep)) else {
            return Covers::default();
        };
        let is_need = |f: &Field| f.data == l.data && f.name == l.need;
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
        if known && !(self.points(t, &l.keep, Pull::Up) && self.points(t, &l.need, Pull::Down)) {
            return Covers::default();
        }
        // worked out with the move already in it: `debt <= collateral - amount`
        let counts = !names(&m.by.terms).is_disjoint(&names(&t.terms))
            || (m.by.reads.keys()).any(|f| *f != m.field && t.reads.contains_key(f));
        Covers {
            after: counts || if m.lowers { keep } else { need } >= m.order,
            before: counts,
            free: false,
        }
    }

    /// A larger `name` helps the test to hold, or for `Down` makes it harder.
    fn points(&self, t: &Test, name: &str, want: Pull) -> bool {
        t.kind == Kind::AtLeast
            && t.terms.iter().all(|x| {
                (x.fields.iter())
                    .filter(|(f, _)| f.data == self.limit.data && f.name == name)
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
                    let mut back = ends.iter().fold(0, |all, w| all | w.back);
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
                            back &= !(1 << s);
                        }
                    }
                    e.on |= on;
                    e.back |= back;
                    e.out |= ends.iter().fold(0, |all, w| all | w.out);
                }
            }
            Step::Loop { body, asked, endless } => {
                let (from, mut seen, mut ran, mut out) = (from, from, 0, 0);
                loop {
                    let w = self.run(body, seen);
                    ran |= w.on;
                    out |= w.out;
                    e.back |= w.back;
                    if seen | w.on == seen {
                        break;
                    }
                    seen |= w.on;
                }
                e.on = match (endless, asked) {
                    (true, _) => out,
                    (_, true) => from | ran | out,
                    _ => ran | out,
                };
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
                        MADE | s & FREE | if fine { COVERED } else { 0 }
                    });
                }
                Step::Move(_) => {}
                Step::Check(i) => e.on = mark(e.on, self.covers(&self.facts.checks[*i].tests, false)),
                Step::Known(tests) => e.on = mark(e.on, self.covers(tests, true)),
                Step::Branch { .. } | Step::Loop { .. } => {
                    let w = self.fork(s, e.on);
                    e = Ends {
                        on: w.on,
                        back: e.back | w.back,
                        out: e.out | w.out,
                    };
                }
                Step::Call(id, inside) => e.on = self.call(*id, inside, e.on),
                Step::Again(id) => {
                    if let Some((from, end, itself)) = self.again.borrow_mut().get_mut(id) {
                        *from |= e.on;
                        *itself = true;
                        e.on = *end;
                    }
                }
                Step::Return => {
                    e.back |= e.on;
                    e.on = 0;
                }
                Step::Break => {
                    e.out |= e.on;
                    e.on = 0;
                }
                Step::Fail => e.on = 0,
            }
        }
        e
    }
}

fn mark(set: Set, c: Covers) -> Set {
    each(set, |s| {
        let after = if c.after && s & MADE != 0 { COVERED } else { 0 };
        s | after | if c.before { AHEAD } else { 0 } | if c.free { FREE } else { 0 }
    })
}

/// SHI013 over every instruction.
pub fn check(funcs: &[Func], world: &World) -> Vec<Diag> {
    let read: Vec<(&Func, &Table, Facts)> = funcs
        .iter()
        .enumerate()
        .filter(|(_, f)| f.instruction)
        .filter_map(|(i, f)| {
            let table = world.tables.iter().find(|t| Some(&t.name) == f.table.as_ref())?;
            Some((f, table, self::read(i, funcs, world)))
        })
        .collect();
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
    for (f, table, facts) in &read {
        let (mut said, mut handed) = (HashSet::new(), HashSet::new());
        for l in &found {
            if facts.lost || f.name == l.by.name || facts.unseen.contains(&l.data) {
                continue;
            }
            for (i, m) in facts.moves.iter().enumerate() {
                let (name, other) = if m.lowers {
                    (&l.keep, &l.need)
                } else {
                    (&l.need, &l.keep)
                };
                if m.field.data != l.data || m.field.name != *name || !m.chosen() || created(table, &m.field.account) {
                    continue;
                }
                // both sides move together: a payment out of a held amount, a repayment from collateral
                let along = facts
                    .moves
                    .iter()
                    .any(|x| x.lowers == m.lowers && x.field.account == m.field.account && x.field.name == *other)
                    && m.unread.is_none();
                let follow = Follow {
                    limit: l,
                    facts,
                    i,
                    done: RefCell::default(),
                    again: RefCell::default(),
                    far: Cell::default(),
                };
                // two moves of one account by the same unread code are one thing to say
                if m.unread.is_some() && !handed.insert((&m.field.account, &l.keep, &l.need)) {
                    continue;
                }
                let fine =
                    along || someone_else(l, table, world) || (m.lowers && bound_empty(l, table)) || follow.held();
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
                let account = &m.field.account;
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
                            format!("tock can't read what `{who}` does, and `{}` makes that check (line {})", l.by.name, l.line),
                        )
                        .with_code("SHI013")
                        .with_help(format!(
                            "write `{who}` as a fn, which tock follows, or check `{account}.{}` against `{account}.{}` after it",
                            l.keep, l.need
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
                        format!(
                            "`{}` makes that check (line {}), and this is a way around it",
                            l.by.name, l.line
                        ),
                    )
                    .with_code("SHI013")
                    .with_help(format!(
                        "after `{}` changes, check it against `{account}.{other}` the way `{}` does. \
                         put the check in a fn that both call, so the next instruction can't forget it",
                        m.field.shown(),
                        l.by.name
                    )),
                );
            }
        }
    }
    out
}
