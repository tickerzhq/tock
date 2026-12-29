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

use crate::body::{
    self, bound, called, leaves, macro_args, macro_name, name_of, path_of, type_args, type_name, Func, Home,
};
use crate::diag::Diag;
use crate::guard::{Account, Table};
use proc_macro2::Span;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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

/// `terms >= 0`, `terms == 0` or `terms != 0`.
#[derive(Clone, Debug)]
struct Test {
    kind: Kind,
    terms: Vec<Term>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    AtLeast,
    Equal,
    Differ,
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
}

#[derive(Clone, Debug, Default)]
struct Val {
    thing: Thing,
    /// A number as a sum. Empty is zero.
    terms: Vec<Term>,
    /// What a condition says, each part of which holds when it is true.
    tests: Vec<Test>,
    /// Every field it was worked out from, however.
    reads: BTreeSet<Field>,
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
        let mut reads = BTreeSet::new();
        for v in all {
            for t in &v.terms {
                term.names.extend(t.names.iter().cloned());
            }
            reads.extend(v.reads.iter().cloned());
        }
        term.fields = reads.iter().map(|f| (f.clone(), Pull::Either)).collect();
        Val {
            terms: vec![term],
            reads,
            ..Val::default()
        }
    }

    fn negated(mut self) -> Val {
        self.terms = negate(self.terms);
        self
    }

    fn with_reads(mut self, other: &Val) -> Val {
        self.reads.extend(other.reads.iter().cloned());
        self
    }
}

fn negate(mut terms: Vec<Term>) -> Vec<Term> {
    terms.iter_mut().for_each(|t| t.minus = !t.minus);
    terms
}

fn sum(l: Val, r: Val) -> Val {
    let mut out = Val {
        thing: Thing::Value,
        terms: l.terms,
        tests: vec![],
        reads: l.reads,
    };
    out.terms.extend(r.terms);
    out.reads.extend(r.reads);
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
        reads: l.reads.union(&r.reads).cloned().collect(),
        ..Val::default()
    }
}

/// `big >= small`, or the two compared some other way.
fn compare(big: &Val, small: &Val, kind: Kind) -> Val {
    let mut terms = big.terms.clone();
    terms.extend(negate(small.terms.clone()));
    Val {
        tests: vec![Test { kind, terms }],
        ..Val::blur([big, small])
    }
}

/// The condition that holds when `v` doesn't.
fn not(v: &Val) -> Val {
    let tests = match v.tests.as_slice() {
        [t] => vec![Test {
            kind: match t.kind {
                Kind::AtLeast => Kind::AtLeast,
                Kind::Equal => Kind::Differ,
                Kind::Differ => Kind::Equal,
            },
            terms: if t.kind == Kind::AtLeast {
                negate(t.terms.clone())
            } else {
                t.terms.clone()
            },
        }],
        _ => vec![],
    };
    Val { tests, ..v.clone() }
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
}

impl Move {
    /// The caller says how much, or it is all there is. Interest and fees the program works out are not.
    fn chosen(&self) -> bool {
        let all = |t: &Term| t.pure.as_ref() == Some(&self.field);
        let param = |t: &Term| t.names.iter().any(|n| n.starts_with('$'));
        self.by.terms.is_empty() || self.by.terms.iter().any(|t| param(t) || (self.lowers && all(t)))
    }
}

/// A condition the instruction stops on.
#[derive(Clone, Debug)]
struct Check {
    order: usize,
    tests: Vec<Test>,
    reads: BTreeSet<Field>,
    line: usize,
}

/// What one instruction does.
#[derive(Default)]
struct Facts {
    moves: Vec<Move>,
    checks: Vec<Check>,
    /// Accounts handed whole to code this can't read.
    unseen: HashSet<String>,
    /// Too much to read.
    lost: bool,
}

/// How many calls deep a helper is followed, and how many expressions one instruction may take.
const DEEP: usize = 6;
const MANY: usize = 100_000;

struct Reader<'w> {
    world: &'w World<'w>,
    funcs: &'w [Func],
    table: Option<&'w Table>,
    scopes: Vec<HashMap<String, Val>>,
    /// The functions being read, the instruction first.
    calls: Vec<usize>,
    /// What the function being read has given back with `return` so far.
    returned: Vec<Val>,
    order: usize,
    steps: usize,
    facts: Facts,
}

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

    fn block(&mut self, b: &Block) -> Val {
        self.scopes.push(HashMap::new());
        let mut last = Val::named(String::new());
        for s in &b.stmts {
            last = match s {
                Stmt::Local(l) => {
                    let v = match &l.init {
                        Some(i) => {
                            let v = self.eval(&i.expr);
                            if let Some((_, other)) = &i.diverge {
                                self.eval(other);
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
                        v
                    }
                }
                Stmt::Macro(m) => self.mac(&m.mac),
                Stmt::Item(_) => Val::named(String::new()),
            };
        }
        self.scopes.pop();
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
        let order = self.next();
        self.facts.checks.push(Check {
            order,
            tests: v.tests.clone(),
            reads: v.reads.clone(),
            line: at.start().line,
        });
    }

    /// The field an expression is, if it is one.
    fn target(v: &Val) -> Option<Field> {
        match v.terms.as_slice() {
            [t] if !t.minus => t.pure.clone(),
            _ => None,
        }
    }

    /// `field` becomes `now`: up, down, or something else this doesn't follow.
    fn write(&mut self, field: Field, now: Val, at: (usize, usize, usize)) {
        let mut by = now.clone();
        if !now.terms.is_empty() {
            let Some(me) = by
                .terms
                .iter()
                .position(|t| !t.minus && t.pure.as_ref() == Some(&field))
            else {
                return;
            };
            by.terms.remove(me);
            let down = by.terms.first().map(|t| t.minus);
            if down.is_none() || by.terms.iter().any(|t| Some(t.minus) != down) {
                return;
            }
        }
        by.reads = by.terms.iter().flat_map(|t| t.fields.keys().cloned()).collect();
        let lowers = by.terms.first().is_none_or(|t| t.minus);
        self.moved(field, lowers, by, at);
    }

    fn moved(&mut self, field: Field, lowers: bool, by: Val, at: (usize, usize, usize)) {
        let order = self.next();
        self.facts.moves.push(Move {
            order,
            field,
            lowers,
            by,
            at,
        });
    }

    fn assign(&mut self, left: &Expr, now: Val, target: &Val) {
        if let Some(f) = Self::target(target) {
            self.write(f, now, body::place(left.span(), left.span()));
            return;
        }
        if let Some(name) = name_of(left) {
            if let Some(v) = self.scopes.iter_mut().rev().find_map(|s| s.get_mut(&name)) {
                // in a branch the old value may be the one that counts, so what it was read from stays
                *v = now.with_reads(&v.clone());
            }
        }
    }

    fn eval(&mut self, e: &Expr) -> Val {
        self.steps += 1;
        if self.steps > MANY {
            self.facts.lost = true;
            return Val::named(String::new());
        }
        match e {
            Expr::Lit(l) => {
                let zero = matches!(&l.lit, syn::Lit::Int(i) if i.base10_parse::<u128>().is_ok_and(|v| v == 0));
                Val {
                    terms: if zero { vec![] } else { vec![Term::default()] },
                    ..Val::default()
                }
            }
            Expr::Paren(p) => self.eval(&p.expr),
            Expr::Group(g) => self.eval(&g.expr),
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
                        return v.clone();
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
                            reads: BTreeSet::from([field]),
                            ..Val::default()
                        }
                    }
                    Thing::Value => {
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
                let target = self.eval(&a.left);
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
                v
            }
            Expr::Macro(m) => self.mac(&m.mac),
            Expr::MethodCall(m) => self.method(m),
            Expr::Call(c) => self.call(c),
            Expr::If(i) => {
                self.scopes.push(HashMap::new());
                let cond = self.eval(&i.cond);
                if leaves(&i.then_branch) {
                    self.check(&not(&cond), i.cond.span());
                }
                if matches!(&i.else_branch, Some((_, e)) if matches!(&**e, Expr::Block(b) if leaves(&b.block))) {
                    self.check(&cond, i.cond.span());
                }
                let a = self.block(&i.then_branch);
                self.scopes.pop();
                let b = i.else_branch.as_ref().map(|(_, e)| self.eval(e)).unwrap_or_default();
                Val::blur([&a, &b])
            }
            Expr::Let(l) => {
                let v = self.eval(&l.expr);
                self.bind(&l.pat, v.clone());
                Val::blur([&v])
            }
            Expr::Match(m) => {
                let on = self.eval(&m.expr);
                let mut all = vec![];
                for arm in &m.arms {
                    self.scopes.push(HashMap::new());
                    self.bind(&arm.pat, on.clone());
                    if let Pat::Guard(g) = &arm.pat {
                        self.eval(&g.guard);
                    }
                    if matches!(&*arm.body, Expr::Return(_)) || self.fails(&arm.body) {
                        self.check(&Val::blur([&on]), m.expr.span());
                    }
                    all.push(self.eval(&arm.body));
                    self.scopes.pop();
                }
                Val::blur(&all)
            }
            Expr::Block(b) => self.block(&b.block),
            Expr::Unsafe(u) => self.block(&u.block),
            Expr::Loop(l) => self.block(&l.body),
            Expr::While(w) => {
                self.scopes.push(HashMap::new());
                self.eval(&w.cond);
                self.block(&w.body);
                self.scopes.pop();
                Val::named(String::new())
            }
            Expr::ForLoop(f) => {
                let over = self.eval(&f.expr);
                self.scopes.push(HashMap::new());
                self.bind(&f.pat, Val::blur([&over]));
                self.block(&f.body);
                self.scopes.pop();
                Val::named(String::new())
            }
            Expr::Closure(c) => {
                self.scopes.push(HashMap::new());
                for p in &c.inputs {
                    self.bind(p, Val::named(String::new()));
                }
                // a `return` in here leaves the closure
                let outer = std::mem::take(&mut self.returned);
                let v = self.eval(&c.body);
                self.returned = outer;
                self.scopes.pop();
                v
            }
            Expr::Return(r) => {
                if let Some(v) = &r.expr {
                    let v = self.eval(v);
                    self.returned.push(v);
                }
                Val::named(String::new())
            }
            Expr::Tuple(t) => self.all(t.elems.iter()),
            Expr::Array(a) => self.all(a.elems.iter()),
            Expr::Struct(s) => self.all(s.fields.iter().map(|f| &f.expr)),
            Expr::Range(r) => self.all(r.start.iter().chain(r.end.iter()).map(|e| &**e)),
            _ => Val::named(String::new()),
        }
    }

    fn fails(&self, e: &Expr) -> bool {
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
        let l = self.eval(&b.left);
        let r = self.eval(&b.right);
        match b.op {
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
            BinOp::And(_) => {
                let tests = l.tests.iter().chain(&r.tests).cloned().collect();
                Val {
                    tests,
                    ..Val::blur([&l, &r])
                }
            }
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
        }
    }

    fn mac(&mut self, m: &syn::Macro) -> Val {
        let name = macro_name(m);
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
            ("or_fail", [a, ..]) => {
                let v = self.eval(a);
                self.check(&v, m.span());
                v
            }
            _ => {
                let vals: Vec<Val> = args.iter().map(|a| self.eval(a)).collect();
                Val::blur(&vals)
            }
        }
    }

    fn method(&mut self, m: &syn::ExprMethodCall) -> Val {
        let recv = self.eval(&m.receiver);
        let args: Vec<Val> = m.args.iter().map(|a| self.eval(a)).collect();
        let name = m.method.to_string();
        let one = || args.first().cloned().unwrap_or_default();
        match name.as_str() {
            "checked_add" | "saturating_add" | "wrapping_add" => return sum(recv, one()),
            "checked_sub" | "saturating_sub" | "wrapping_sub" => return sum(recv, one().negated()),
            "checked_mul" | "saturating_mul" | "wrapping_mul" | "min" | "max" => return product(recv, one(), false),
            "checked_div" | "saturating_div" | "wrapping_div" => return product(recv, one(), true),
            n if SAME.contains(&n) => return recv,
            _ => {}
        }
        let data = match &recv.thing {
            Thing::Account(_, d) => Some(d.clone()),
            Thing::Accounts => self.table.map(|t| t.name.clone()),
            _ => None,
        };
        let mine = |f: &&Func| f.name == name && f.self_ty.is_some();
        let found = self
            .funcs
            .iter()
            .position(|f| mine(&f) && f.self_ty == data)
            .or_else(|| self.funcs.iter().position(|f| mine(&f)));
        match found {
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
        let here = self
            .calls
            .last()
            .map(|i| self.funcs[*i].home.clone())
            .unwrap_or_default();
        let (at, homes): (Vec<usize>, Vec<&Home>) = (self.funcs.iter().enumerate())
            .filter(|(_, f)| f.name == name && !f.instruction)
            .map(|(i, f)| (i, &f.home))
            .unzip();
        // a name that could be either of two is read as one that isn't here
        if let [i] = called(&path, &here, &homes)[..] {
            let i = at[i];
            let me = (self.funcs[i].self_ty.is_some() && !args.is_empty()).then(|| args.remove(0));
            return self.enter(i, me, args);
        }
        match (name.as_str(), args.len()) {
            ("min" | "max", 2) => {
                let r = args.remove(1);
                product(args.remove(0), r, false)
            }
            (n, 1) if SAME.contains(&n) => args.remove(0),
            _ => {
                self.unseen(&args);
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
                Thing::Value => {}
            }
        }
    }

    /// Read one of the program's own functions where it is called.
    fn enter(&mut self, i: usize, me: Option<Val>, args: Vec<Val>) -> Val {
        if self.calls.contains(&i) || self.calls.len() > DEEP {
            self.facts.lost = true;
            return Val::blur(me.iter().chain(&args));
        }
        let f = &self.funcs[i];
        let outer = std::mem::replace(&mut self.scopes, vec![HashMap::new()]);
        if let Some(v) = me {
            self.scopes[0].insert("self".into(), v);
        }
        for ((p, t), v) in f.params.iter().zip(args) {
            let v = match v.thing {
                Thing::Value => self.param(p, t).unwrap_or(v),
                _ => v,
            };
            self.bind(p, v);
        }
        self.calls.push(i);
        let before = std::mem::take(&mut self.returned);
        let mut v = self.block(&f.block);
        let mut returned = std::mem::replace(&mut self.returned, before);
        // `return x;` as the last line is `x`
        if matches!(f.block.stmts.last(), Some(Stmt::Expr(Expr::Return(_), _))) {
            v = returned.pop().unwrap_or(v);
        }
        self.calls.pop();
        self.scopes = outer;
        // what an earlier `return` was worked out from counts too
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
        calls: vec![i],
        returned: vec![],
        order: 0,
        steps: 0,
        facts: Facts::default(),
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
        if created(table, &m.field.account) || !(m.lowers || owed) {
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
                    if m.by.reads.contains(o) {
                        continue;
                    }
                    let names = |ts: &[Term]| -> BTreeSet<String> {
                        ts.iter()
                            .flat_map(|x| x.names.iter().filter(|n| !n.is_empty()).cloned())
                            .collect()
                    };
                    let counts = !names(&m.by.terms).is_disjoint(&names(&t.terms))
                        || m.by.reads.iter().any(|f| *f != m.field && side(f).is_some());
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

/// Whether the instruction checks the two fields in any way, or that nothing is needed.
fn held(l: &Limit, table: &Table, facts: &Facts) -> bool {
    let is = |f: &Field, name: &str| f.data == l.data && f.name == name;
    let checked = facts.checks.iter().any(|c| {
        let both = c.reads.iter().any(|f| is(f, &l.keep)) && c.reads.iter().any(|f| is(f, &l.need));
        let none = c.tests.iter().any(|t| match t.terms.as_slice() {
            [x] => {
                let need = x.pure.as_ref().is_some_and(|f| is(f, &l.need));
                need && (t.kind == Kind::Equal || (t.kind == Kind::AtLeast && x.minus))
            }
            _ => false,
        });
        both || none
    });
    // constraint = loan.debt == 0
    let bound = table
        .accounts
        .iter()
        .any(|a| a.data.as_ref() == Some(&l.data) && a.binds.contains(&l.need));
    checked || bound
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
        .filter(|(_, _, facts)| !facts.lost)
        .collect();
    let mut found = vec![];
    for (f, table, facts) in &read {
        limits(f, table, facts, world, &mut found);
    }
    let mut out = vec![];
    for (f, table, facts) in &read {
        let mut said = HashSet::new();
        for l in &found {
            if f.name == l.by.name || facts.unseen.contains(&l.data) || held(l, table, facts) {
                continue;
            }
            for m in &facts.moves {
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
                    .any(|x| x.lowers == m.lowers && x.field.account == m.field.account && x.field.name == *other);
                if along || someone_else(l, table, world) || !said.insert(m.field.clone()) {
                    continue;
                }
                let (line, col, width) = m.at;
                let account = &m.field.account;
                out.push(
                    Diag::error(
                        format!(
                            "`{}` {} `{}` and never checks it against `{account}.{other}`.",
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
