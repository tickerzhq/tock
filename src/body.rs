//! The bodies of a program's functions as syntax trees, for the checks that follow a value
//! through a body: SHI012 ([`crate::shift`]) and SHI013 ([`crate::limits`]).

use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use syn::spanned::Spanned;
use syn::{Block, Expr, FnArg, Item, Macro, Pat, Signature, Stmt, Type, UseTree};

/// One function with a body: an instruction, a helper, or a method.
pub struct Func {
    pub name: String,
    /// The `accounts` an instruction runs with.
    pub table: Option<String>,
    /// `Loan` for a method of `impl Loan`.
    pub self_ty: Option<String>,
    /// The `impl` it is written in, and the `mod`: `small::read` and `large::read` are two functions.
    pub home: Home,
    /// Every param but `ctx` of an instruction and `self` of a method.
    pub params: Vec<(Pat, Type)>,
    /// What its types are given, and where it is a method, what its own type is: `T` in `fn first<T>`, and `[T]` in
    /// `impl<T> Byte<T>`.
    pub generics: Vec<String>,
    /// What each of them has to be: `Iterator<Item = u8>` in `fn pack<I: Iterator<Item = u8>>`.
    pub bounds: Vec<(String, syn::TypeParamBound)>,
    pub on: Vec<String>,
    pub output: Option<Type>,
    pub block: Block,
    pub instruction: bool,
    /// A `static` or a `const` that isn't a closure: `block` is what it is set to, and a call of it runs whatever
    /// function that holds.
    pub kept: bool,
    /// The `impl .. for ..` it is written in.
    pub given: Option<Rc<Given>>,
}

/// `impl Drop for Guard<'_>`: a trait, and what gets it. Unless the trait is the program's own, a function in it can
/// run where no call of it is written.
pub struct Given {
    pub path: Vec<String>,
    pub to: Type,
    /// It is for a type that is picked somewhere else: `impl<T> Drop for Guard<T>`.
    pub any: bool,
}

impl std::fmt::Debug for Given {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "impl {} for {}",
            self.path.join("::"),
            quote::ToTokens::to_token_stream(&self.to)
        )
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Home {
    pub ty: Option<String>,
    /// Outermost first.
    pub module: Vec<String>,
}

/// Which of the functions written in `homes` a call means, as Rust reads its path from `here`: `read`, `Self::read`,
/// `super::small::read`. A path that names none of them is some other crate's. A bare name that isn't in this
/// module was brought in by a `use`, so it can be any of them.
pub fn called(path: &[String], here: &Home, homes: &[&Home]) -> Vec<usize> {
    let of = &path[..path.len().saturating_sub(1)];
    let up = of
        .iter()
        .take_while(|s| matches!(s.as_str(), "self" | "super" | "crate"))
        .count();
    let supers = of[..up].iter().filter(|s| *s == "super").count();
    let mut at = here.module.clone();
    at.truncate(at.len().saturating_sub(supers));
    if of.first().is_some_and(|s| s == "crate") {
        at.clear();
    }
    let named: Vec<&String> = match of.get(up).map(|s| s.as_str()) {
        Some("Self") => here.ty.iter().collect(),
        _ => of[up..].iter().collect(),
    };
    let full = |h: &Home| h.module.iter().chain(&h.ty).cloned().collect::<Vec<_>>();
    let all = |keep: &dyn Fn(&Home) -> bool| (0..homes.len()).filter(|i| keep(homes[*i])).collect::<Vec<_>>();
    let exact: Vec<String> = at.iter().chain(named.iter().copied()).cloned().collect();
    let found = all(&|h| full(h) == exact);
    if !found.is_empty() {
        found
    } else if named.is_empty() {
        all(&|h| h.ty.is_none())
    } else {
        all(&|h| full(h).iter().rev().take(named.len()).eq(named.iter().rev().copied()))
    }
}

/// The names in the path a call is made by, or none.
pub fn path_of(e: &Expr) -> Vec<String> {
    match bare(e) {
        Expr::Path(p) => names_in(&p.path),
        _ => vec![],
    }
}

/// The names in a path. `core::primitive::u8::MAX` is `u8::MAX`, written out.
pub fn names_in(p: &syn::Path) -> Vec<String> {
    let mut all: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
    if matches!(all.as_slice(), [of, on, _, ..] if (of == "core" || of == "std") && on == "primitive") {
        all.drain(..2);
    }
    all
}

/// The types and numbers something is given, by the names it has for them. A lifetime is neither.
pub fn generics(to: &syn::Generics) -> Vec<String> {
    let name = |p: &syn::GenericParam| match p {
        syn::GenericParam::Type(t) => Some(t.ident.to_string()),
        syn::GenericParam::Const(c) => Some(c.ident.to_string()),
        syn::GenericParam::Lifetime(_) => None,
    };
    to.params.iter().filter_map(name).collect()
}

/// What each type something is given has to be, whether it is said beside its name or after `where`.
pub fn bounds(of: &syn::Generics) -> Vec<(String, syn::TypeParamBound)> {
    let beside = of.type_params().map(|t| (t.ident.to_string(), &t.bounds));
    let after = (of.where_clause.iter().flat_map(|w| &w.predicates)).filter_map(|p| match p {
        syn::WherePredicate::Type(p) => match &p.bounded_ty {
            Type::Path(t) => Some((t.path.get_ident()?.to_string(), &p.bounds)),
            _ => None,
        },
        _ => None,
    });
    let each = beside.chain(after);
    let one = |name: &str, b: &syn::TypeParamBound| {
        Some((name.to_string(), syn::parse2(quote::ToTokens::to_token_stream(b)).ok()?))
    };
    each.flat_map(|(name, all)| all.iter().filter_map(move |b| one(&name, b)))
        .collect()
}

/// What a path's last name is given, each as it is written: `u8` in `Byte<u8>`.
pub fn args_of(path: &syn::Path) -> Vec<String> {
    let Some(syn::PathArguments::AngleBracketed(a)) = path.segments.last().map(|s| &s.arguments) else {
        return vec![];
    };
    let each = a
        .args
        .iter()
        .filter(|a| !matches!(a, syn::GenericArgument::Lifetime(_)));
    each.map(|a| quote::ToTokens::to_token_stream(a).to_string()).collect()
}

impl Func {
    /// The type a method is written for, `Byte<u8>` in `impl Byte<u8>`, with what the call says its own names are. One
    /// that isn't said is `_`.
    pub fn mine(&self, given: &HashMap<String, TokenStream>) -> Option<Type> {
        let of: TokenStream = self.home.ty.as_ref()?.parse().ok()?;
        let read = |t: &TokenStream| t.clone().into_iter().collect::<Vec<_>>();
        let names: Vec<(&str, Vec<TokenTree>)> = (self.generics.iter())
            .map(|g| (g.as_str(), read(given.get(g).unwrap_or(&quote::quote!(_)))))
            .collect();
        let names = names.iter().map(|(n, t)| (*n, t.as_slice())).collect();
        let on = self
            .on
            .iter()
            .map(|a| a.parse().map(|a| crate::types::filled(&read(&a), &names)));
        let on: Vec<TokenStream> = on.map(|a| Some(a.ok()?.into_iter().collect())).collect::<Option<_>>()?;
        syn::parse2(match on.is_empty() {
            true => of,
            false => quote::quote!(#of<#(#on),*>),
        })
        .ok()
    }

    pub fn new(sig: Signature, block: Block, home: Home) -> Func {
        Func {
            name: sig.ident.to_string(),
            table: None,
            self_ty: home
                .ty
                .clone()
                .filter(|_| matches!(sig.inputs.first(), Some(FnArg::Receiver(_)))),
            home,
            generics: generics(&sig.generics),
            bounds: bounds(&sig.generics),
            on: vec![],
            params: sig
                .inputs
                .into_iter()
                .filter_map(|a| match a {
                    FnArg::Typed(t) => Some((*t.pat, *t.ty)),
                    FnArg::Receiver(_) => None,
                })
                .collect(),
            output: match sig.output {
                syn::ReturnType::Type(_, t) => Some(*t),
                syn::ReturnType::Default => None,
            },
            block,
            instruction: false,
            kept: false,
            given: None,
        }
    }

    /// `static TAKE: fn(u64) = |n| ..;` is a function by another name. Any other `static` or `const` may hold one.
    fn kept(name: &Ident, ty: &Type, init: Expr, home: Home) -> Func {
        let (takes, gives) = match ty {
            Type::FnPtr(f) => (
                f.inputs.iter().map(|a| again(&a.ty)).collect(),
                match &f.output {
                    syn::ReturnType::Type(_, t) => Some(again(&**t)),
                    syn::ReturnType::Default => None,
                },
            ),
            _ => (vec![], None),
        };
        let mut f = Func {
            name: name.to_string(),
            table: None,
            self_ty: None,
            home,
            generics: vec![],
            bounds: vec![],
            on: vec![],
            params: vec![],
            output: gives,
            block: Block {
                brace_token: Default::default(),
                stmts: vec![],
            },
            instruction: false,
            kept: true,
            given: None,
        };
        match held(init) {
            Expr::Closure(c) => {
                let mut takes = takes.into_iter();
                for p in c.inputs {
                    let ty = takes.next();
                    f.params.push(match p {
                        Pat::Type(t) => (*t.pat, *t.ty),
                        p => (p, ty.unwrap_or_else(|| syn::parse_str("_").expect("a type"))),
                    });
                }
                if let syn::ReturnType::Type(_, t) = c.output {
                    f.output = Some(*t);
                }
                f.kept = false;
                match *c.body {
                    Expr::Block(b) if b.label.is_none() => f.block = b.block,
                    e => f.block.stmts.push(Stmt::Expr(e, None)),
                }
            }
            e => f.block.stmts.push(Stmt::Expr(e, None)),
        }
        f
    }
}

/// What a `static` is set to, without what is written around it: `(|n| n / 2) as fn(u64) -> u64`.
fn held(e: Expr) -> Expr {
    match e {
        Expr::Paren(p) => held(*p.expr),
        Expr::Group(g) => held(*g.expr),
        Expr::Cast(c) => held(*c.expr),
        e => e,
    }
}

/// The name of a function, a `static` or a `const`: what a call can be made by.
pub fn call_name(item: &Item) -> Option<String> {
    match item {
        Item::Fn(f) => Some(f.sig.ident.to_string()),
        Item::Static(s) => Some(s.ident.to_string()),
        Item::Const(c) => Some(c.ident.to_string()),
        _ => None,
    }
}

/// Every function a Rust item holds: itself, the methods of an `impl`, what a `mod` has inside, and what a `static`
/// or a `const` is set to.
pub fn functions(item: Item, module: &[String], out: &mut Vec<Func>) {
    let home = |ty| Home {
        ty,
        module: module.to_vec(),
    };
    match item {
        Item::Fn(f) => out.push(Func::new(f.sig, *f.block, home(None))),
        Item::Static(s) => out.push(Func::kept(&s.ident, &s.ty, *s.expr, home(None))),
        Item::Const(c) => out.push(Func::kept(&c.ident, &c.ty, *c.expr, home(None))),
        Item::Impl(i) => {
            let name = type_name(&i.self_ty);
            let (takes, on) = match &*i.self_ty {
                Type::Path(p) => (generics(&i.generics), args_of(&p.path)),
                _ => (generics(&i.generics), vec![]),
            };
            let any = i.generics.type_params().next().is_some();
            let given = i.trait_.map(|(path, _)| {
                Rc::new(Given {
                    path: path.segments.iter().map(|s| s.ident.to_string()).collect(),
                    to: *i.self_ty,
                    any,
                })
            });
            for m in i.items {
                match m {
                    syn::ImplItem::Fn(m) => {
                        let mut f = Func::new(m.sig, m.block, home(name.clone()));
                        f.generics.append(&mut takes.clone());
                        out.push(Func {
                            given: given.clone(),
                            on: on.clone(),
                            ..f
                        })
                    }
                    syn::ImplItem::Const(c) => out.push(Func::kept(&c.ident, &c.ty, c.expr, home(name.clone()))),
                    _ => {}
                }
            }
        }
        // what a type gets when it doesn't write its own
        Item::Trait(t) => {
            let me = t.ident.to_string();
            for m in t.items {
                match m {
                    syn::TraitItem::Fn(syn::TraitItemFn {
                        sig,
                        default: Some(block),
                        ..
                    }) => out.push(Func::new(sig, block, home(Some(me.clone())))),
                    syn::TraitItem::Const(syn::TraitItemConst {
                        ident,
                        ty,
                        default: Some((_, init)),
                        ..
                    }) => out.push(Func::kept(&ident, &ty, init, home(Some(me.clone())))),
                    _ => {}
                }
            }
        }
        Item::Mod(m) => {
            let inside = [module, &[m.ident.to_string()]].concat();
            for i in m.content.map(|c| c.1).unwrap_or_default() {
                functions(i, &inside, out);
            }
        }
        _ => {}
    }
}

/// The last name of a path type, references aside: `u64`, `Loan`, `Account`.
pub fn type_name(t: &Type) -> Option<String> {
    match t {
        Type::Reference(r) => type_name(&r.elem),
        Type::Paren(p) => type_name(&p.elem),
        Type::Group(g) => type_name(&g.elem),
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

/// Every type written between the `<` and `>` of `t`'s last name.
pub fn type_args(t: &Type) -> Vec<&Type> {
    match t {
        Type::Reference(r) => type_args(&r.elem),
        Type::Path(p) => match p.path.segments.last().map(|s| &s.arguments) {
            Some(syn::PathArguments::AngleBracketed(a)) => a
                .args
                .iter()
                .filter_map(|x| match x {
                    syn::GenericArgument::Type(t) => Some(t),
                    _ => None,
                })
                .collect(),
            _ => vec![],
        },
        _ => vec![],
    }
}

/// `t` once more: `syn` is built without `Clone`.
pub fn again<T: syn::parse::Parse + quote::ToTokens>(t: &T) -> T {
    syn::parse2(t.to_token_stream()).expect("it was parsed before")
}

/// The expressions in a macro call: its arguments, split where tock's and Anchor's macros split
/// them (`,`, `;`, `=>`, `in`). `set!(a.b = c)` is one assignment. What isn't an expression is left out.
pub fn macro_args(m: &Macro) -> Vec<Expr> {
    macro_parts(m).0
}

/// [`macro_args`], and the arguments that aren't expressions.
pub fn macro_parts(m: &Macro) -> (Vec<Expr>, Vec<TokenStream>) {
    let mut parts: Vec<Vec<TokenTree>> = vec![vec![]];
    let mut toks = m.tokens.clone().into_iter().peekable();
    while let Some(t) = toks.next() {
        let cut = match &t {
            TokenTree::Punct(p) if matches!(p.as_char(), ',' | ';') => true,
            TokenTree::Punct(p) if p.as_char() == '=' => {
                let arrow = p.spacing() == proc_macro2::Spacing::Joint
                    && matches!(toks.peek(), Some(TokenTree::Punct(q)) if q.as_char() == '>');
                if arrow {
                    toks.next();
                }
                arrow
            }
            TokenTree::Ident(i) => i == "in",
            _ => false,
        };
        if cut {
            parts.push(vec![]);
        } else {
            parts.last_mut().unwrap().push(t);
        }
    }
    let (mut args, mut rest) = (vec![], vec![]);
    for p in parts.into_iter().filter(|p| !p.is_empty()) {
        let tokens: TokenStream = p.into_iter().collect();
        match syn::parse2::<Expr>(tokens.clone()) {
            Ok(e) => args.push(e),
            Err(_) => rest.push(tokens),
        }
    }
    (args, rest)
}

/// The name of the macro called: `require` for `require!(..)`.
///
/// One that comes from another crate keeps its path, so `other::require!(..)` is not taken for the one tock knows.
pub fn macro_name(m: &Macro) -> String {
    let path: Vec<String> = m.path.segments.iter().map(|s| s.ident.to_string()).collect();
    match path.as_slice() {
        [first, .., last] if ["std", "core", "alloc", "anchor_lang", "crate", "self"].contains(&first.as_str()) => {
            last.clone()
        }
        _ => path.join("::"),
    }
}

/// The macros tock reads a meaning into. A program that writes one of its own by the same name would have its
/// checks read as something they are not.
pub const KNOWN: [&str; 28] = [
    "add",
    "assert",
    "assert_eq",
    "assert_ne",
    "bps",
    "cfg",
    "cfg_select",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "err",
    "fail",
    "forbid",
    "get",
    "matches",
    "or_fail",
    "panic",
    "require",
    "require_eq",
    "require_gt",
    "require_gte",
    "require_keys_eq",
    "require_keys_neq",
    "require_neq",
    "set",
    "todo",
    "unimplemented",
    "unreachable",
];

/// Crates whose functions never check a program's own limits.
const STANDARD: [&str; 6] = ["std", "core", "alloc", "solana_program", "anchor_lang", "anchor_spl"];

/// The macros a program writes, wherever it writes them: each name, with every word in its rules.
#[derive(Default)]
pub struct Macros {
    pub own: HashMap<String, HashSet<String>>,
    /// Where one takes a name tock knows.
    pub taken: Vec<(String, Span)>,
    /// Where `include!` puts the code of another file, called by its name, given another by a `use`, or handed to a
    /// macro that calls what it is given.
    pub included: Vec<Span>,
    /// The program's own `enum`s. Nothing else with a capital can stand in front of `::` in a `use`, but a crate can.
    enums: HashSet<String>,
    /// Every name that is a value, so in a pattern it is compared with and takes nothing: a `const`, a `static`, a
    /// `struct` with no fields, a variant.
    values: HashSet<String>,
    /// How often each name is declared with a `const` or a `static`, in a body or as a parameter too.
    declared: HashMap<String, usize>,
    /// Names a `use` brings in from one of the crates in [`STANDARD`], and from any other. `*` is all of one's names.
    standard: HashSet<String>,
    outside: HashSet<String>,
    /// Each other name a `use` gives something, the path it stands for, and the module it is written in:
    /// `use hint::black_box as fine`. `*` is all that is there.
    again: Vec<(String, Vec<String>, Vec<String>)>,
    /// Every name a `use` gives, with its path and module.
    gives: Vec<(Ident, Vec<String>, Vec<String>)>,
    /// A macro picks what a `use` brings in, or its name: `use $what as $name`.
    picked: bool,
    /// The modules that are in a file of their own: `mod helper;`.
    unread: HashSet<String>,
    /// A macro of another crate is called by its path, and may write anything, a `use` too.
    others: bool,
    /// The module `find` is in.
    at: Vec<String>,
    /// The modules the program writes, and the traits.
    modules: HashSet<String>,
    traits: HashSet<String>,
    /// The names of the functions a macro writes, or may write.
    made: HashSet<String>,
    /// For each macro, what its rules and its calls are.
    said: HashMap<String, Vec<TokenStream>>,
}

/// Traits every file has without a `use`, and the ones behind an operator, which a `use core::ops::*` brings in.
const GIVEN: [&str; 58] = [
    "Accounts",
    "AccountsClose",
    "AccountsExit",
    "AccountDeserialize",
    "AccountSerialize",
    "Add",
    "AddAssign",
    "AsMut",
    "AsRef",
    "BitAnd",
    "BitAndAssign",
    "BitOr",
    "BitOrAssign",
    "BitXor",
    "BitXorAssign",
    "Clone",
    "Debug",
    "Default",
    "Deref",
    "DerefMut",
    "Display",
    "Div",
    "DivAssign",
    "DoubleEndedIterator",
    "Drop",
    "Eq",
    "ExactSizeIterator",
    "Extend",
    "Fn",
    "FnMut",
    "FnOnce",
    "From",
    "FromIterator",
    "Hash",
    "Index",
    "IndexMut",
    "Into",
    "IntoIterator",
    "Iterator",
    "Mul",
    "MulAssign",
    "Neg",
    "Not",
    "Ord",
    "PartialEq",
    "PartialOrd",
    "Product",
    "Rem",
    "RemAssign",
    "Shl",
    "ShlAssign",
    "Shr",
    "ShrAssign",
    "Sub",
    "SubAssign",
    "Sum",
    "ToOwned",
    "ToString",
];

/// An `impl .. for ..` written in a macro, where it isn't read.
pub struct Hidden {
    pub at: Span,
    pub path: Vec<String>,
}

impl Macros {
    /// Every `macro_rules! name { .. }` and `use` in here, at any depth: one can be written in a function, or by another
    /// macro.
    pub fn find(&mut self, tokens: &[TokenTree]) {
        for (i, t) in tokens.iter().enumerate() {
            if let TokenTree::Group(g) = t {
                let inner: Vec<_> = g.stream().into_iter().collect();
                let module = match (
                    i.checked_sub(2).map(|i| &tokens[i]),
                    i.checked_sub(1).map(|i| &tokens[i]),
                ) {
                    (Some(TokenTree::Ident(k)), Some(TokenTree::Ident(name))) if k == "mod" => Some(name.to_string()),
                    _ => None,
                };
                let deep = self.at.len();
                self.at.extend(module);
                self.find(&inner);
                self.at.truncate(deep);
            }
            let is = |t: Option<&TokenTree>, c: char| matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c);
            let after = tokens.get(i + 1);
            let put = |after| is(after, '!') || matches!(after, Some(TokenTree::Ident(a)) if a == "as");
            if matches!(t, TokenTree::Ident(k) if k == "include" || k == "r#include") && put(after) {
                self.included.push(t.span());
            }
            match (t, after) {
                (TokenTree::Ident(k), Some(TokenTree::Ident(name))) if k == "enum" => {
                    self.enums.insert(name.to_string());
                    if let Some(TokenTree::Group(g)) = tokens[i..].iter().find(|t| matches!(t, TokenTree::Group(_))) {
                        let names = g.stream().into_iter().filter(|t| matches!(t, TokenTree::Ident(_)));
                        self.values.extend(names.map(|t| t.to_string()));
                    }
                }
                (TokenTree::Ident(k), Some(TokenTree::Ident(name)))
                    if k == "const" || k == "static" || k == "struct" =>
                {
                    self.values.insert(name.to_string());
                    *self.declared.entry(name.to_string()).or_default() += usize::from(k != "struct");
                }
                // `const $name` in a macro: any word a macro is given can be the name
                (TokenTree::Ident(k), Some(TokenTree::Punct(p)))
                    if p.as_char() == '$'
                        && ["const", "static", "struct", "enum", "use", "as"]
                            .iter()
                            .any(|w| k == w) =>
                {
                    self.values.insert("$".into());
                }
                _ => {}
            }
            match (t, after) {
                (TokenTree::Ident(k), Some(TokenTree::Ident(name))) if k == "mod" => {
                    self.modules.insert(name.to_string());
                    if is(tokens.get(i + 2), ';') {
                        self.unread.insert(name.to_string());
                    }
                }
                (TokenTree::Ident(k), Some(TokenTree::Ident(name))) if k == "trait" => {
                    self.traits.insert(name.to_string());
                }
                (TokenTree::Ident(name), Some(TokenTree::Punct(p))) if p.as_char() == '!' && name != "macro_rules" => {
                    if let Some(TokenTree::Group(g)) = tokens.get(i + 2) {
                        // `other::bring!()`
                        let from = i
                            .checked_sub(3)
                            .filter(|_| is(tokens.get(i - 1), ':'))
                            .map(|i| tokens[i].to_string());
                        let ours = |f: &str| STANDARD.contains(&f) || ["crate", "self", "super", "tock"].contains(&f);
                        self.others |= from.is_some_and(|f| !ours(&f));
                        self.says(name, g.stream());
                    }
                }
                (TokenTree::Ident(k), _) if k == "use" => {
                    let end = (tokens[i..].iter())
                        .position(|t| is(Some(t), ';'))
                        .map_or(tokens.len(), |n| i + n + 1);
                    if let Ok(u) = syn::parse2::<syn::ItemUse>(tokens[i..end].iter().cloned().collect()) {
                        self.brought(&u.tree);
                        self.renames(&u.tree, vec![]);
                    } else if tokens[i..end].iter().any(|t| is(Some(t), '$')) {
                        self.picked = true;
                    }
                }
                // `#[macro_use]` brings in every macro of a crate or a file, by its name alone
                (TokenTree::Punct(p), Some(TokenTree::Group(g))) if p.as_char() == '#' => {
                    let read = |t: &TokenTree| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace);
                    let of = tokens[i + 1..].iter().find(|t| read(t) || is(Some(t), ';'));
                    self.others |= g.stream().to_string().contains("macro_use") && !of.is_some_and(read);
                }
                // `extern crate self as me`
                (TokenTree::Ident(k), Some(TokenTree::Ident(c))) if k == "extern" && c == "crate" => {
                    let word = |i: usize| tokens.get(i).map(|t| t.to_string()).unwrap_or_default();
                    match (word(i + 2).as_str(), word(i + 3).as_str(), word(i + 4).as_str()) {
                        (_, "as", "$") | ("$", ..) => self.picked = true,
                        ("self", "as", name) => self.again.push((name.into(), vec!["crate".into()], vec![])),
                        (of, "as", name) => self.again.push((name.into(), vec![of.into()], vec![])),
                        _ => {}
                    }
                }
                _ => {}
            }
            if !matches!(t, TokenTree::Ident(k) if k == "macro_rules") || !is(tokens.get(i + 1), '!') {
                continue;
            }
            if let (Some(TokenTree::Ident(name)), Some(TokenTree::Group(rules))) =
                (tokens.get(i + 2), tokens.get(i + 3))
            {
                self.name(name);
                words(rules.stream(), self.own.entry(name.to_string()).or_default());
                self.says(name, rules.stream());
            }
        }
    }

    fn says(&mut self, name: &Ident, tokens: TokenStream) {
        self.writes(tokens.clone());
        self.said.entry(name.to_string()).or_default().push(tokens);
    }

    /// The functions in what a macro is, or is given.
    fn writes(&mut self, tokens: TokenStream) {
        let mut after = false;
        for t in tokens {
            match &t {
                TokenTree::Group(g) => self.writes(g.stream()),
                TokenTree::Ident(name) if after => {
                    self.made.insert(name.to_string());
                }
                // `fn $name`: any name it is given
                TokenTree::Punct(p) if after && p.as_char() == '$' => {
                    self.made.insert("$".into());
                }
                _ => {}
            }
            after = matches!(&t, TokenTree::Ident(k) if k == "fn");
        }
    }

    /// Whether a macro of the program's may have written a function of this name.
    pub fn made(&self, name: &str) -> bool {
        let given = || {
            (self.said.iter().filter(|(n, _)| self.own.contains_key(*n)))
                .flat_map(|(_, all)| all)
                .any(|t| {
                    let mut all = HashSet::new();
                    words(t.clone(), &mut all);
                    all.contains(name)
                })
        };
        self.made.contains(name) || (self.made.contains("$") && given())
    }

    /// Whether `path` names a trait the program wrote, and can't be one of Rust's or another crate's.
    pub fn own_trait(&self, path: &[String]) -> bool {
        let (Some(first), Some(last)) = (path.first(), path.last()) else {
            return false;
        };
        let here = ["crate", "self", "super"].contains(&first.as_str()) || self.modules.contains(first);
        self.traits.contains(last)
            && (path.len() == 1 || here)
            && !GIVEN.contains(&last.as_str())
            && !self.standard.contains(last)
            && !self.outside.contains(last)
    }

    /// Where the code of another file is put in the program's.
    pub fn includes(&self) -> Vec<Span> {
        // `$call!("other.rs")`: what it calls is what it is given
        fn calls(t: TokenStream) -> bool {
            let all: Vec<TokenTree> = t.into_iter().collect();
            let is = |t: &TokenTree, c: char| matches!(t, TokenTree::Punct(p) if p.as_char() == c);
            (all.windows(3)).any(|w| is(&w[0], '$') && matches!(w[1], TokenTree::Ident(_)) && is(&w[2], '!'))
                || (all.into_iter()).any(|t| matches!(t, TokenTree::Group(g) if calls(g.stream())))
        }
        fn named(t: TokenStream, out: &mut Vec<Span>) {
            for t in t {
                match t {
                    TokenTree::Group(g) => named(g.stream(), out),
                    TokenTree::Ident(i) if i == "include" || i == "r#include" => out.push(i.span()),
                    _ => {}
                }
            }
        }
        let mut out = self.included.clone();
        for (_, all) in self.said.iter().filter(|(n, _)| self.own.contains_key(*n)) {
            if all.iter().any(|t| calls(t.clone())) {
                all.iter().for_each(|t| named(t.clone(), &mut out));
            }
        }
        let place = |s: &Span| (s.start().line, s.start().column);
        out.sort_by_key(place);
        out.dedup_by_key(|s| place(s));
        out
    }

    /// Each `impl .. for ..` in a macro that may change something. `calls`: the names of the program's functions.
    pub fn hidden(&self, calls: &HashSet<&str>) -> Vec<Hidden> {
        let mut out = vec![];
        for (name, all) in &self.said {
            // what one of the program's own macros is given can come out anywhere in it
            let own = self.own.contains_key(name);
            let changes = |t: &TokenStream| changes(t.clone(), &|n| calls.contains(n) || self.made(n));
            let any = own && all.iter().any(changes);
            for t in all {
                impls(t.clone(), &mut |at, path, body| {
                    if !self.own_trait(&path) && (any || changes(&body)) {
                        out.push(Hidden { at, path });
                    }
                });
            }
        }
        out
    }

    fn name(&mut self, name: &Ident) {
        if KNOWN.contains(&name.to_string().as_str()) {
            self.taken.push((name.to_string(), name.span()));
        }
    }

    fn renames(&mut self, tree: &UseTree, mut up: Vec<String>) {
        let name = match tree {
            UseTree::Path(p) => {
                up.push(p.ident.to_string());
                return self.renames(&p.tree, up);
            }
            UseTree::Group(g) => return g.items.iter().for_each(|t| self.renames(t, up.clone())),
            UseTree::Name(n) => {
                // `use std::array::{self}` gives `array`
                if n.ident != "self" {
                    up.push(n.ident.to_string());
                }
                if let Some(last) = up.last() {
                    self.gives.push((Ident::new(last, n.ident.span()), up, self.at.clone()));
                }
                return;
            }
            UseTree::Glob(_) => "*".to_string(),
            UseTree::Rename(r) => {
                // `use crate::{self as me}`
                if r.ident != "self" || up.is_empty() {
                    up.push(r.ident.to_string());
                }
                self.gives.push((r.rename.clone(), up.clone(), self.at.clone()));
                r.rename.to_string()
            }
        };
        self.again.push((name, up, self.at.clone()));
    }

    /// Whether a path a `use` is of starts at something of the program's own, or at another name for that.
    fn own_use(&self, path: &[String], module: &[String], given: &HashSet<String>) -> bool {
        let first = path.first();
        let again = |(new, to, module): &(String, Vec<String>, Vec<String>)| {
            Some(new) == first && self.placed(to, module).is_some()
        };
        self.placed(path, module).is_some() || first.is_some_and(|f| given.contains(f)) || self.again.iter().any(again)
    }

    /// Every name a `use` gives to something else than what the program declares by it: `use wide::Amount as Small`, or
    /// `use other::Small`, next to a `Small` in some module.
    pub fn doubles(&self, given: &HashSet<String>) -> Vec<Ident> {
        let double = |(name, path, module): &&(Ident, Vec<String>, Vec<String>)| {
            given.contains(&name.to_string())
                && (path.last().is_some_and(|last| name != last) || !self.own_use(path, module, given))
        };
        self.gives
            .iter()
            .filter(double)
            .map(|(name, ..)| name.clone())
            .collect()
    }

    /// Whether a trait that isn't read may be in reach, whose methods every number has: one of another crate, or of a
    /// module in a file of its own.
    pub fn strange_traits(&self) -> bool {
        let strange = |path: &[String], module: &[String]| {
            let from = path.iter().find(|p| !["crate", "self", "super"].contains(&p.as_str()));
            let above = path.iter().filter(|p| *p == "super").count() > module.len();
            from.is_some_and(|f| {
                // the last name of all is no crate
                let item = path.last() == Some(f) && f.starts_with(char::is_uppercase);
                let own = self.modules.contains(f) || self.enums.contains(f) || item;
                let own = own || STANDARD.contains(&f.as_str()) || f == "tock";
                !own || above || path.iter().any(|p| self.unread.contains(p))
            })
        };
        // a module that is brought in brings in no trait by itself
        let module = |n: &Ident| self.modules.contains(&n.to_string());
        self.others
            || self.picked
            || (self.gives.iter()).any(|(name, path, at)| !module(name) && strange(path, at))
            || (self.again.iter()).any(|(name, path, at)| name == "*" && strange(path, at))
    }

    /// Whether a `use` brings this name in from one of Rust's own crates, or Anchor's.
    pub fn from_standard(&self, name: &str) -> bool {
        self.standard.contains(name)
    }

    /// Whether this name in a pattern may be a value to compare with: `match on { off => .. }` with a `const off`. If
    /// not, it takes whatever comes.
    pub fn value(&self, name: &str) -> bool {
        let given = || {
            self.values.contains("$")
                && self.said.values().flatten().any(|t| {
                    let mut all = HashSet::new();
                    words(t.clone(), &mut all);
                    all.contains(name)
                })
        };
        name.starts_with(char::is_uppercase)
            || self.values.contains(name)
            || self.gives.iter().any(|(n, ..)| n == name)
            || given()
    }

    /// Whether this path is sure to be the one constant of its name that the program writes.
    pub fn one_constant(&self, path: &[String]) -> bool {
        let Some((name, from)) = path.split_last() else {
            return false;
        };
        let own = |m: &String| ["crate", "self", "super"].contains(&m.as_str()) || self.modules.contains(m);
        self.declared.get(name) == Some(&1)
            && from.iter().all(own)
            && !self.values.contains("$")
            && self
                .gives
                .iter()
                .all(|(n, path, _)| n != name || path.iter().rev().skip(1).all(own))
    }

    /// Every name a `use` gives, and the path it stands for.
    pub fn given(&self) -> impl Iterator<Item = (String, &[String])> {
        self.gives.iter().map(|(n, path, _)| (n.to_string(), path.as_slice()))
    }

    /// Whether a path that starts with `first` stays in the program.
    pub fn is_own(&self, first: &str) -> bool {
        ["crate", "self", "super"].contains(&first) || self.modules.contains(first)
    }

    /// What each macro is and is called with.
    pub fn words(&self) -> impl Iterator<Item = TokenStream> + '_ {
        self.said.values().flatten().cloned()
    }

    /// Where a `use` gives the name of an attribute tock writes to a macro of another crate.
    pub fn attributes(&self) -> impl Iterator<Item = &Ident> {
        (self.gives.iter()).filter_map(|(n, path, _)| crate::attrs::taken(&n.to_string(), path).then_some(n))
    }

    /// Whether a `use` brings this name in from another crate.
    pub fn foreign(&self, name: &str) -> bool {
        (self.gives.iter()).any(|(n, path, module)| n == name && !self.own_use(path, module, &HashSet::new()))
    }

    /// Where in Rust's own library a path leads, if it is sure to: `array::from_fn` for `std::array::from_fn`, and for
    /// `from_fn` after a `use` of that. A name that leads there from one module and elsewhere from another isn't.
    pub fn standard(&self, path: &[String]) -> Option<Vec<String>> {
        let library = |p: &[String]| matches!(p.first().map(String::as_str), Some("std" | "core" | "alloc"));
        if library(path) {
            return Some(path[1..].to_vec());
        }
        let (first, rest) = path.split_first()?;
        let mut leads = self.gives.iter().filter(|(n, ..)| n == first).map(|(_, to, _)| to);
        let to = leads.next().filter(|to| library(to))?;
        leads
            .all(|other| other[1..] == to[1..] && library(other))
            .then(|| [&to[1..], rest].concat())
    }

    /// A path from the top of the program, if it starts at something of the program's own.
    fn placed(&self, path: &[String], module: &[String]) -> Option<Vec<String>> {
        let mut at = module.to_vec();
        let mut rest = path;
        while let Some(first) = rest.first() {
            match first.as_str() {
                "crate" => at.clear(),
                "self" => {}
                "super" => drop(at.pop()),
                _ => break,
            }
            rest = &rest[1..];
        }
        let own = rest.len() < path.len() || rest.first().is_some_and(|f| self.modules.contains(f));
        own.then(|| at.iter().chain(rest).cloned().collect())
    }

    /// Which functions a call means, however its path was renamed on the way, and whether it may mean one that can't be
    /// told. `of` gives the functions of a name, and where each is written.
    pub fn meant<T: Copy + PartialEq>(
        &self,
        path: &[String],
        here: &Home,
        of: &dyn Fn(&str) -> Vec<(T, Home)>,
    ) -> (Vec<T>, bool) {
        let mut found: Vec<T> = vec![];
        let mut lost = false;
        let mut seen = HashSet::new();
        let mut next = vec![path.to_vec()];
        while let Some(p) = next.pop() {
            if seen.len() > 64 {
                return (found, true);
            }
            if !seen.insert(p.clone()) {
                continue;
            }
            let Some(last) = p.last() else { continue };
            let all = of(last);
            let homes: Vec<&Home> = all.iter().map(|(_, h)| h).collect();
            let mut add = |t: T| {
                if !found.contains(&t) {
                    found.push(t);
                }
            };
            let these = called(&p, here, &homes);
            these.iter().for_each(|i| add(all[*i].0));
            let before = next.len();
            for (i, name) in p.iter().enumerate() {
                for (_, to, module) in self.again.iter().filter(|(new, ..)| new == name) {
                    let whole = match self.placed(to, module) {
                        Some(top) => std::iter::once("crate".to_string()).chain(top).collect(),
                        None => to.clone(),
                    };
                    next.push(whole.into_iter().chain(p[i + 1..].iter().cloned()).collect());
                }
            }
            // `all::cut`, where `all` gives on what is in another module
            let (Some(top), false) = (self.placed(&p, &here.module), p.len() == 1) else {
                continue;
            };
            let exact = these
                .iter()
                .any(|i| homes[*i].module.iter().chain(&homes[*i].ty).eq(&top[..top.len() - 1]));
            if exact || next.len() > before {
                continue;
            }
            let gives_on = |(new, to, module): &&(String, Vec<String>, Vec<String>)| {
                new == "*" && self.placed(to, module).is_some()
            };
            if self.again.iter().any(|u| gives_on(&u)) {
                all.iter().filter(|(_, h)| h.ty.is_none()).for_each(|(t, _)| add(*t));
            }
        }
        // a name that a macro picked can be any of them
        if found.is_empty() && self.picked && !path.first().is_some_and(|f| STANDARD.contains(&f.as_str())) {
            let known = |n: &String| self.standard.contains(n) || self.outside.contains(n);
            lost = !path.first().is_some_and(known);
        }
        (found, lost)
    }

    /// `use other::require;` brings in a macro of that name, and any other name from another crate. What the program's
    /// own modules hold is found above.
    fn brought(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                let from = p.ident.to_string();
                match from.as_str() {
                    "crate" | "self" | "super" => {}
                    _ => self.leaf(&p.tree, &p.ident, STANDARD.contains(&from.as_str())),
                }
            }
            UseTree::Group(g) => g.items.iter().for_each(|t| self.brought(t)),
            UseTree::Name(n) => self.leaf(tree, &n.ident, STANDARD.contains(&n.ident.to_string().as_str())),
            UseTree::Rename(r) => self.leaf(tree, &r.ident, STANDARD.contains(&r.ident.to_string().as_str())),
            _ => {}
        }
    }

    fn leaf(&mut self, tree: &UseTree, up: &Ident, standard: bool) {
        let name = match tree {
            UseTree::Path(p) => return self.leaf(&p.tree, &p.ident, standard),
            UseTree::Group(g) => return g.items.iter().for_each(|t| self.leaf(t, up, standard)),
            // `use core::hint::{self}`
            UseTree::Name(n) if n.ident == "self" => up,
            UseTree::Name(n) => &n.ident,
            UseTree::Rename(r) => &r.rename,
            _ if standard => {
                self.standard.insert("*".into());
                return;
            }
            _ => {
                self.outside.insert("*".into());
                return;
            }
        };
        if standard {
            self.standard.insert(name.to_string());
        } else {
            self.outside.insert(name.to_string());
            self.name(name);
        }
    }

    /// Whether a function no one here wrote is from a crate that may know what a limit is. Rust's own library, Solana's
    /// and Anchor's don't, so an account handed to them is an account nobody checked.
    pub fn outside(&self, path: &[String]) -> bool {
        let (Some(first), Some(last)) = (path.first(), path.last()) else {
            return false;
        };
        let known = |n: &String| STANDARD.contains(&n.as_str()) || self.standard.contains(n);
        let ours = ["crate", "self", "super"].contains(&first.as_str()) || self.modules.contains(first);
        // `other::identity` is not the `identity` that was brought in from `core`
        if known(first) || (path.len() == 1 || ours) && known(last) {
            return false;
        }
        if self.outside.contains(first) {
            return true;
        }
        // it came in with everything else in some crate, and can't be told from what `use core::hint::*` brings
        let glob = self.outside.contains("*") && !self.standard.contains("*");
        let lower = first.starts_with(|c: char| c.is_lowercase());
        match path.len() > 1 && lower {
            true if ours => self.outside.contains(last) || !self.standard.contains("*"),
            true => true,
            false => glob,
        }
    }

    /// Whether it is sure to be Rust's own: a name that could also have come in with everything in another crate isn't.
    pub fn rusts(&self, path: &[String]) -> bool {
        let either =
            |n: &String| self.outside.contains("*") && !self.standard.contains(n) && !STANDARD.contains(&n.as_str());
        !self.outside(path) && !path.first().is_some_and(either)
    }

    /// Every word a call of `name` can come to: its rules', and those of each macro they call.
    pub fn reach(&self, name: &str) -> Option<HashSet<&str>> {
        let mut all = HashSet::new();
        let mut next = vec![name];
        self.own.get(name)?;
        while let Some(n) = next.pop() {
            for w in self.own.get(n).into_iter().flatten() {
                if all.insert(w.as_str()) {
                    next.push(w);
                }
            }
        }
        Some(all)
    }
}

/// Every `impl Trait for Type { .. }` in some tokens: where, the trait, and what is in the braces.
fn impls(tokens: TokenStream, found: &mut dyn FnMut(Span, Vec<String>, TokenStream)) {
    let all: Vec<TokenTree> = tokens.into_iter().collect();
    let word = |t: &TokenTree, w: &str| matches!(t, TokenTree::Ident(i) if i == w);
    for (i, t) in all.iter().enumerate() {
        if let TokenTree::Group(g) = t {
            impls(g.stream(), found);
        }
        if !word(t, "impl") {
            continue;
        }
        let end = all[i..]
            .iter()
            .position(|t| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace));
        let head = &all[i + 1..end.map_or(all.len(), |n| i + n)];
        // `for<'a>` is part of a type
        let at = (0..head.len()).find(|n| {
            word(&head[*n], "for") && !matches!(head.get(n + 1), Some(TokenTree::Punct(p)) if p.as_char() == '<')
        });
        let Some(at) = at else { continue };
        let mut deep = 0i32;
        let mut path = vec![];
        for (n, t) in head[..at].iter().enumerate() {
            match t {
                TokenTree::Punct(p) if p.as_char() == '<' => deep += 1,
                TokenTree::Punct(p) if p.as_char() == '>' => {
                    deep -= 1;
                    // the `impl<T>` ends here, and what it is for hasn't begun
                    if path.is_empty() {
                        deep = 0;
                    }
                }
                TokenTree::Punct(p) if p.as_char() == '$' && deep == 0 => path.push("$".into()),
                TokenTree::Ident(w) if deep == 0 && !(n > 0 && path.last().is_some_and(|p| p == "$")) => {
                    path.push(w.to_string());
                }
                _ => {}
            }
        }
        let body = match end.map(|n| &all[i + n]) {
            Some(TokenTree::Group(g)) => g.stream(),
            _ => TokenStream::new(),
        };
        found(t.span(), path, body);
    }
}

/// Whether some tokens set something, borrow it to be written, or call what may.
fn changes(tokens: TokenStream, calls: &dyn Fn(&str) -> bool) -> bool {
    let all: Vec<TokenTree> = tokens.into_iter().collect();
    let punct = |i: Option<usize>, any: &str| matches!(i.and_then(|i| all.get(i)), Some(TokenTree::Punct(p)) if any.contains(p.as_char()));
    // `let x = 1;`, `type Output = u64;`, `#[doc = ".."]`
    let mut names = false;
    let mut fresh = true;
    for (i, t) in all.iter().enumerate() {
        let before = i.checked_sub(1);
        match t {
            TokenTree::Group(g) => {
                if !punct(before, "#") && changes(g.stream(), calls) {
                    return true;
                }
                fresh = g.delimiter() == Delimiter::Brace || punct(before, "#");
                continue;
            }
            TokenTree::Punct(p) if p.as_char() == ';' => {
                (fresh, names) = (true, false);
                continue;
            }
            TokenTree::Punct(p) if p.as_char() == '=' => {
                let shift = punct(before, "<>") && punct(i.checked_sub(2), "<>");
                let compares = (punct(before, "=<>!") && !shift) || punct(Some(i + 1), "=>");
                if !names && !compares {
                    return true;
                }
                names = false;
            }
            TokenTree::Ident(w) => {
                let w = w.to_string();
                if fresh && ["let", "type", "const", "static"].contains(&w.as_str()) {
                    names = true;
                }
                let named = matches!(before.and_then(|i| all.get(i)), Some(TokenTree::Ident(k)) if k == "fn");
                let called = !named && matches!(all.get(i + 1), Some(TokenTree::Group(_)));
                let lends = w == "mut"
                    && punct(before, "&")
                    && matches!(all.get(i + 1), Some(TokenTree::Ident(n)) if n == "self")
                    && punct(Some(i + 2), ".");
                let known = ["swap", "replace", "take", "write", "set_inner"].contains(&w.as_str()) || calls(&w);
                if lends || (w == "mut" && punct(Some(i + 1), "*")) || w.ends_with("_mut") || (called && known) {
                    return true;
                }
            }
            _ => {}
        }
        fresh = false;
    }
    false
}

/// Every word in some tokens.
pub fn words(tokens: TokenStream, out: &mut HashSet<String>) {
    for t in tokens {
        match t {
            TokenTree::Group(g) => words(g.stream(), out),
            TokenTree::Ident(i) => {
                out.insert(i.to_string());
            }
            _ => {}
        }
    }
}

/// Every name a pattern binds, and whether it is `mut`.
pub fn bound(p: &Pat, out: &mut Vec<(String, bool)>) {
    match p {
        Pat::Ident(i) => {
            out.push((i.ident.to_string(), i.mutability.is_some()));
            if let Some((_, sub)) = &i.subpat {
                bound(sub, out);
            }
        }
        Pat::Guard(g) => bound(&g.pat, out),
        Pat::Or(o) => o.cases.iter().for_each(|c| bound(c, out)),
        Pat::Paren(x) => bound(&x.pat, out),
        Pat::Reference(r) => bound(&r.pat, out),
        Pat::Slice(s) => s.elems.iter().for_each(|e| bound(e, out)),
        Pat::Struct(s) => s.fields.iter().for_each(|f| bound(&f.pat, out)),
        Pat::Tuple(t) => t.elems.iter().for_each(|e| bound(e, out)),
        Pat::TupleStruct(t) => t.elems.iter().for_each(|e| bound(e, out)),
        Pat::Type(t) => bound(&t.pat, out),
        _ => {}
    }
}

/// Whether a block never runs to its end: it returns, fails or answers an error.
pub fn leaves(b: &Block) -> bool {
    let last = b.stmts.len().saturating_sub(1);
    b.stmts.iter().enumerate().any(|(i, s)| match s {
        Stmt::Macro(m) => stops(&m.mac) || (i == last && macro_name(&m.mac) == "err"),
        Stmt::Expr(e, semi) => match e {
            Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) => true,
            Expr::Macro(m) => stops(&m.mac) || (i == last && macro_name(&m.mac) == "err"),
            Expr::Call(c) => semi.is_none() && matches!(&*c.func, Expr::Path(p) if p.path.is_ident("Err")),
            _ => false,
        },
        _ => false,
    })
}

/// Whether an expression never gives a value, because it always goes somewhere else first: `{ return 0; }`. Unlike
/// [`leaves`], an `Err(..)` is a value here.
pub fn never(e: &Expr) -> bool {
    let block = |b: &Block| {
        b.stmts.iter().any(|s| match s {
            Stmt::Expr(e, _) => never(e),
            Stmt::Macro(m) => stops(&m.mac),
            _ => false,
        })
    };
    match e {
        Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) => true,
        Expr::Paren(p) => never(&p.expr),
        Expr::Group(g) => never(&g.expr),
        Expr::Macro(m) => stops(&m.mac),
        Expr::Block(b) => b.label.is_none() && block(&b.block),
        Expr::Unsafe(u) => block(&u.block),
        Expr::If(i) => block(&i.then_branch) && i.else_branch.as_ref().is_some_and(|(_, other)| never(other)),
        Expr::Match(m) => !m.arms.is_empty() && m.arms.iter().all(|a| never(&a.body)),
        _ => false,
    }
}

/// Whether a macro of this name stops the program.
fn stops(m: &Macro) -> bool {
    matches!(
        macro_name(m).as_str(),
        "fail" | "panic" | "unreachable" | "todo" | "unimplemented"
    )
}

/// `e` without the parentheses, `&` and `*` around it.
pub fn bare(e: &Expr) -> &Expr {
    match e {
        Expr::Paren(p) => bare(&p.expr),
        Expr::Group(g) => bare(&g.expr),
        Expr::Reference(r) => bare(&r.expr),
        Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => bare(&u.expr),
        _ => e,
    }
}

/// The name `e` is, when it is one name.
pub fn name_of(e: &Expr) -> Option<String> {
    match bare(e) {
        Expr::Path(p) if p.qself.is_none() => p.path.get_ident().map(|i| i.to_string()),
        _ => None,
    }
}

/// Where something is written: its line, its column and how far to underline. Something over more
/// than one line is underlined at `or`.
pub fn place(node: Span, or: Span) -> (usize, usize, usize) {
    let (from, to) = (node.start(), node.end());
    if from.line == to.line && to.column > from.column {
        return (from.line, from.column, to.column - from.column);
    }
    let (from, to) = (or.start(), or.end());
    (from.line, from.column, to.column.saturating_sub(from.column).max(1))
}

/// What the author wrote, when it is short enough to repeat in a message.
pub fn written(node: &impl Spanned) -> Option<String> {
    let s = node.span().source_text()?;
    (!s.contains('\n') && s.chars().count() <= 48).then_some(s)
}

/// The block in `{ }`, parsed.
pub fn block(g: &proc_macro2::Group) -> Option<Block> {
    debug_assert!(g.delimiter() == Delimiter::Brace);
    syn::parse2(TokenStream::from(TokenTree::Group(g.clone()))).ok()
}
