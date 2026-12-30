//! The programs one file can be. Rust takes out what sits under a `#[cfg(..)]` that is off, so a check under one may
//! not be in the program that runs. The checks that read bodies read each program Rust can build, with what is off
//! taken out.
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::BTreeSet;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{Item, Stmt};

/// More settings than this is more programs than tock reads: each one doubles them.
pub const MOST: usize = 8;

/// A line and a column.
pub type At = (usize, usize);

/// One way to build a program: which of its settings are on.
pub struct World {
    on: Vec<(String, bool)>,
}

/// The settings a program's `#[cfg]`s ask about, apart from those that are the same in every program on Solana.
pub fn settings(tokens: &[TokenTree]) -> Vec<String> {
    let mut all = vec![];
    let mut add = |c: &[TokenTree]| {
        leaves(c, &mut |leaf| {
            if known(&leaf).is_none() && !all.contains(&leaf) {
                all.push(leaf);
            }
        });
    };
    each(tokens, &mut |attr, _| conditions(attr, &mut add));
    asked(tokens, &mut |c| {
        add(c);
        None
    });
    all
}

/// Every way to set `settings`, all on first.
pub fn every(settings: &[String]) -> Vec<World> {
    (0..1usize << settings.len())
        .map(|off| World {
            on: (settings.iter().enumerate())
                .map(|(i, s)| (s.clone(), off >> i & 1 == 0))
                .collect(),
        })
        .collect()
}

/// Where the first `#[cfg]` is.
pub fn first(tokens: &[TokenTree]) -> Option<At> {
    places(tokens).into_iter().next()
}

/// Whether these attributes hold a `#[cfg]`.
pub fn has(attrs: &[TokenTree]) -> bool {
    !places(attrs).is_empty()
}

impl World {
    /// `` `feature = "strict"` is off``, for each setting there is.
    pub fn said(&self) -> String {
        let one = |(s, on): &(String, bool)| format!("`{s}` is {}", if *on { "on" } else { "off" });
        self.on.iter().map(one).collect::<Vec<_>>().join(" and ")
    }

    /// Whether what these attributes sit on is in this program.
    pub fn keeps(&self, attrs: &[TokenTree]) -> bool {
        let mut on = true;
        for a in leading(attrs) {
            on &= self.stays(&a);
        }
        on
    }

    /// `cfg(p)` when p is on, `cfg_attr(p, cfg(q))` when p is off or q is on, and any other attribute.
    fn stays(&self, attr: &[TokenTree]) -> bool {
        match word(attr).as_deref() {
            Some("cfg") => self.is(&args(attr).concat()),
            Some("cfg_attr") => {
                let list = args(attr);
                let Some((when, then)) = list.split_first() else {
                    return true;
                };
                !self.is(when) || then.iter().all(|a| self.stays(a))
            }
            _ => true,
        }
    }

    /// The attributes a `cfg_attr` gives in this program, or may give when it asks for a setting that takes no code away.
    pub fn given(&self, attr: &[TokenTree]) -> Vec<Vec<TokenTree>> {
        match args(attr).split_first() {
            Some((when, then)) if self.may(when).0 => then.to_vec(),
            _ => vec![],
        }
    }

    /// Whether a condition can be on, and whether it can be off.
    fn may(&self, condition: &[TokenTree]) -> (bool, bool) {
        let each: Vec<_> = args(condition).iter().map(|c| self.may(c)).collect();
        match word(condition).as_deref() {
            Some("all") if condition.len() > 1 => (each.iter().all(|c| c.0), each.iter().any(|c| c.1)),
            Some("any") if condition.len() > 1 => (each.iter().any(|c| c.0), each.iter().all(|c| c.1)),
            Some("not") if condition.len() > 1 => (each.iter().all(|c| c.1), each.iter().any(|c| c.0)),
            _ => {
                let leaf = text(condition);
                let set = known(&leaf).or_else(|| self.on.iter().find(|(s, _)| *s == leaf).map(|(_, on)| *on));
                (set != Some(false), set != Some(true))
            }
        }
    }

    fn is(&self, condition: &[TokenTree]) -> bool {
        let inside = || args(condition);
        match word(condition).as_deref() {
            Some("all") if condition.len() > 1 => inside().iter().all(|c| self.is(c)),
            Some("any") if condition.len() > 1 => inside().iter().any(|c| self.is(c)),
            Some("not") if condition.len() > 1 => !inside().iter().any(|c| self.is(c)),
            _ => {
                let leaf = text(condition);
                known(&leaf).unwrap_or_else(|| self.on.iter().any(|(s, on)| *s == leaf && *on))
            }
        }
    }

    /// `tokens` with each `cfg!(..)` as the `true` or `false` it is in this program.
    pub fn answered(&self, tokens: &[TokenTree]) -> Vec<TokenTree> {
        asked(tokens, &mut |c| Some(self.is(c)))
    }

    /// Take out of `item` what isn't in this program. Answers where a `#[cfg]` is that tock can't follow.
    pub fn item(&self, item: &mut Item) -> BTreeSet<At> {
        let mut s = Strip::new(self, item);
        s.visit_item_mut(item);
        s.left
    }

    /// The same for the body of a function, written in `tokens`.
    pub fn block(&self, tokens: &[TokenTree], block: &mut syn::Block) -> BTreeSet<At> {
        let mut s = Strip {
            world: self,
            left: places(tokens),
        };
        s.visit_block_mut(block);
        s.left
    }
}

/// What a setting always is in a program that runs on Solana.
fn known(leaf: &str) -> Option<bool> {
    match leaf {
        "true" => Some(true),
        "false" | "test" | "doc" | "doctest" | "miri" | "clippy" | "rust_analyzer" | "unix" | "windows" => Some(false),
        "target_os = \"solana\"" => Some(true),
        other if other.starts_with("target_os = ") => Some(false),
        _ => None,
    }
}

fn text(t: &[TokenTree]) -> String {
    t.iter().cloned().collect::<TokenStream>().to_string()
}

fn word(t: &[TokenTree]) -> Option<String> {
    match t.first() {
        Some(TokenTree::Ident(i)) => Some(i.to_string().trim_start_matches("r#").to_string()),
        _ => None,
    }
}

fn inside(t: Option<&TokenTree>, d: Delimiter) -> Option<Vec<TokenTree>> {
    match t {
        Some(TokenTree::Group(g)) if g.delimiter() == d => Some(g.stream().into_iter().collect()),
        _ => None,
    }
}

/// `a` and `b` in `all(a, b)`.
fn args(t: &[TokenTree]) -> Vec<Vec<TokenTree>> {
    let list = inside(t.get(1), Delimiter::Parenthesis).unwrap_or_default();
    list.split(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
        .filter(|a| !a.is_empty())
        .map(|a| a.to_vec())
        .collect()
}

/// The conditions an attribute hangs on, or none when it takes nothing away.
fn conditions(attr: &[TokenTree], f: &mut dyn FnMut(&[TokenTree])) {
    match word(attr).as_deref() {
        Some("cfg") => f(&args(attr).concat()),
        Some("cfg_attr") => {
            let list = args(attr);
            let mut any = false;
            for a in list.iter().skip(1) {
                conditions(a, &mut |c| {
                    any = true;
                    f(c);
                });
            }
            if let (true, Some(when)) = (any, list.first()) {
                f(when);
            }
        }
        _ => {}
    }
}

fn leaves(condition: &[TokenTree], f: &mut dyn FnMut(String)) {
    match word(condition).as_deref() {
        Some("all" | "any" | "not") if condition.len() > 1 => args(condition).iter().for_each(|c| leaves(c, f)),
        _ => f(text(condition)),
    }
}

/// Every attribute in here that can take code away, at any depth, and where it is.
fn each(tokens: &[TokenTree], f: &mut dyn FnMut(&[TokenTree], At)) {
    for (i, t) in tokens.iter().enumerate() {
        match t {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                let bang = matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!');
                if let Some(attr) = inside(tokens.get(i + 1 + usize::from(bang)), Delimiter::Bracket) {
                    let mut takes = false;
                    conditions(&attr, &mut |_| takes = true);
                    if takes {
                        let at = p.span().start();
                        f(&attr, (at.line, at.column));
                    }
                }
            }
            TokenTree::Group(g) => each(&g.stream().into_iter().collect::<Vec<_>>(), f),
            _ => {}
        }
    }
}

/// `tokens` with every `cfg!(..)` in it put to `f`, at any depth, and its answer in its place when it has one.
fn asked(tokens: &[TokenTree], f: &mut dyn FnMut(&[TokenTree]) -> Option<bool>) -> Vec<TokenTree> {
    let mut out: Vec<TokenTree> = vec![];
    let mut rest = tokens;
    while let Some((t, after)) = rest.split_first() {
        rest = after;
        if let (TokenTree::Ident(i), [TokenTree::Punct(p), TokenTree::Group(g), then @ ..]) = (t, after) {
            // `other::cfg!` is another macro
            let path: String = out.iter().rev().take(3).map(|t| t.to_string()).collect();
            let ours = !path.starts_with("::") || path == "::std" || path == "::core";
            if i == "cfg" && p.as_char() == '!' && ours {
                if let Some(on) = f(&g.stream().into_iter().collect::<Vec<_>>()) {
                    if path.starts_with("::") {
                        out.truncate(out.len() - 3);
                    }
                    out.push(TokenTree::Ident(proc_macro2::Ident::new(
                        if on { "true" } else { "false" },
                        i.span(),
                    )));
                    rest = then;
                    continue;
                }
            }
        }
        out.push(match t {
            TokenTree::Group(g) => {
                let inside = asked(&g.stream().into_iter().collect::<Vec<_>>(), f);
                let mut new = proc_macro2::Group::new(g.delimiter(), inside.into_iter().collect());
                new.set_span(g.span());
                TokenTree::Group(new)
            }
            t => t.clone(),
        });
    }
    out
}

fn places(tokens: &[TokenTree]) -> BTreeSet<At> {
    let mut all = BTreeSet::new();
    each(tokens, &mut |_, at| {
        all.insert(at);
    });
    all
}

/// The attributes something starts with.
pub fn leading(tokens: &[TokenTree]) -> Vec<Vec<TokenTree>> {
    let mut all = vec![];
    let mut rest = tokens;
    while let [TokenTree::Punct(p), group, after @ ..] = rest {
        match inside(Some(group), Delimiter::Bracket) {
            Some(attr) if p.as_char() == '#' => all.push(attr),
            _ => break,
        }
        rest = after;
    }
    all
}

/// Takes out what is off, and strikes off `left` each `#[cfg]` it has followed.
struct Strip<'w> {
    world: &'w World,
    left: BTreeSet<At>,
}

impl<'w> Strip<'w> {
    fn new(world: &'w World, node: &impl ToTokens) -> Strip<'w> {
        let tokens: Vec<_> = node.to_token_stream().into_iter().collect();
        Strip {
            world,
            left: places(&tokens),
        }
    }

    fn keep(&mut self, node: &impl ToTokens) -> bool {
        if self.left.is_empty() {
            return true;
        }
        let tokens: Vec<_> = node.to_token_stream().into_iter().collect();
        let on = self.world.keeps(&tokens);
        let seen = if on {
            &tokens[..2 * leading(&tokens).len()]
        } else {
            &tokens[..]
        };
        for at in places(seen) {
            self.left.remove(&at);
        }
        on
    }

    fn list<T: ToTokens, P: Default>(&mut self, all: &mut Punctuated<T, P>) {
        let old = std::mem::replace(all, Punctuated::new());
        all.extend(old.into_iter().filter(|one| self.keep(one)));
    }
}

impl VisitMut for Strip<'_> {
    fn visit_item_mut(&mut self, i: &mut Item) {
        match i {
            Item::Mod(m) => {
                if let Some((_, items)) = &mut m.content {
                    items.retain(|i| self.keep(i));
                }
            }
            Item::Impl(m) => m.items.retain(|i| self.keep(i)),
            Item::Trait(m) => m.items.retain(|i| self.keep(i)),
            Item::Struct(s) => match &mut s.fields {
                syn::Fields::Named(f) => self.list(&mut f.named),
                syn::Fields::Unnamed(f) => self.list(&mut f.unnamed),
                syn::Fields::Unit => {}
            },
            // nothing in these is a check, and none is taken for one
            Item::Macro(_) | Item::Enum(_) | Item::Union(_) | Item::Use(_) | Item::ExternCrate(_) => {
                for at in places(&i.to_token_stream().into_iter().collect::<Vec<_>>()) {
                    self.left.remove(&at);
                }
            }
            _ => {}
        }
        visit_mut::visit_item_mut(self, i);
    }

    fn visit_signature_mut(&mut self, s: &mut syn::Signature) {
        self.list(&mut s.inputs);
        visit_mut::visit_signature_mut(self, s);
    }

    fn visit_block_mut(&mut self, b: &mut syn::Block) {
        b.stmts.retain(|s: &Stmt| self.keep(s));
        visit_mut::visit_block_mut(self, b);
    }

    fn visit_expr_match_mut(&mut self, m: &mut syn::ExprMatch) {
        m.arms.retain(|a| self.keep(a));
        visit_mut::visit_expr_match_mut(self, m);
    }

    fn visit_expr_struct_mut(&mut self, s: &mut syn::ExprStruct) {
        self.list(&mut s.fields);
        visit_mut::visit_expr_struct_mut(self, s);
    }
}
