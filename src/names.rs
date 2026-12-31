//! Names a program can't give to something of its own. The checks that read bodies know what `Some(x)`, `u8` and
//! `cmp::min(a, b)` are by their names alone, so a function called `Some` would be read as Rust's.
use proc_macro2::{Delimiter, Ident, TokenStream, TokenTree};
use std::collections::HashSet;

/// Values, and functions by the look of them.
const VALUES: [&str; 4] = ["Some", "None", "Ok", "Err"];

/// Types and modules.
const TYPES: [&str; 30] = [
    "u8",
    "u16",
    "u32",
    "u64",
    "u128",
    "usize",
    "i8",
    "i16",
    "i32",
    "i64",
    "i128",
    "isize",
    "bool",
    "char",
    "str",
    "String",
    "Vec",
    "Box",
    "Option",
    "Result",
    "core",
    "std",
    "alloc",
    "cmp",
    "mem",
    "ptr",
    "ops",
    "anchor_lang",
    "anchor_spl",
    "solana_program",
];

/// Functions known without a path, once `core::cmp::min` is brought in.
const BROUGHT: [&str; 2] = ["min", "max"];

/// Where Rust's own names come from.
const HOMES: [&str; 7] = [
    "core",
    "std",
    "alloc",
    "anchor_lang",
    "anchor_spl",
    "solana_program",
    "tock",
];

/// What gives a name to something.
const GIVES: [&str; 13] = [
    "fn", "const", "static", "struct", "enum", "union", "type", "mod", "trait", "account", "accounts", "event", "error",
];

/// Every place one of Rust's own names is given to something else.
pub fn taken(items: &[Vec<TokenTree>]) -> Vec<Ident> {
    let mut found = Found::default();
    for tokens in items {
        found.read(tokens, true);
    }
    // `enum Kind { Some(u64) }` is fine until `use Kind::*`
    let shown = found.shown();
    let variants = std::mem::take(&mut found.variants);
    found
        .names
        .extend(variants.into_iter().filter(|(of, _)| shown(of)).map(|(_, name)| name));
    let mut makers = std::mem::take(&mut found.makers);
    if found.brings_cases() {
        makers.extend(std::mem::take(&mut found.cases));
    }
    for tokens in items {
        made(tokens, &makers, &mut found.names);
    }
    let mut seen = HashSet::new();
    found.names.retain(|n| {
        let at = n.span().start();
        seen.insert((at.line, at.column))
    });
    found.names
}

/// Every type or number the caller picks, under the name of one the program declares: `fn p<Small>(x: Small)` next to
/// `type Small = u8;`.
pub fn hidden(items: &[Vec<TokenTree>]) -> Vec<Ident> {
    let mut mine = HashSet::new();
    let gives: Vec<&str> = GIVEN.into_iter().chain(["as"]).collect();
    items.iter().for_each(|t| declared(t, true, &gives, &mut mine));
    let mut out = vec![];
    items.iter().for_each(|t| {
        picked(t, &mut |n| {
            if mine.contains(plain(&n.to_string())) {
                out.push(n.clone());
            }
        })
    });
    out
}

/// Every type and number the program declares.
pub fn given(items: &[Vec<TokenTree>]) -> HashSet<String> {
    let mut all = HashSet::new();
    items.iter().for_each(|t| declared(t, true, &GIVEN, &mut all));
    all
}

/// What declares a type or a number.
const GIVEN: [&str; 8] = [
    "struct", "enum", "union", "type", "const", "static", "account", "accounts",
];

/// The names of the types and constants in here. What an `impl` or a `trait` has is only ever `Self::Item`.
fn declared(tokens: &[TokenTree], outside: bool, gives: &[&str], out: &mut HashSet<String>) {
    for (i, t) in tokens.iter().enumerate() {
        if let TokenTree::Group(g) = t {
            let inner: Vec<TokenTree> = g.stream().into_iter().collect();
            declared(&inner, !within(&tokens[..i]), gives, out);
            continue;
        }
        let before = i.checked_sub(1).and_then(|i| tokens.get(i));
        // the `const` of `<const N: usize>` is the caller's
        let own = outside && !is(before, '<') && !is(before, ',') && !is(before, '$');
        if let (Some(w), Some(name), true) = (word(Some(t)), word(tokens.get(i + 1)), own) {
            if gives.contains(&w.as_str()) {
                out.insert(plain(&name).to_string());
            }
        }
    }
}

/// Whether a group after these tokens is the body of an `impl` or a `trait`.
fn within(before: &[TokenTree]) -> bool {
    (before.iter().rev())
        .take_while(|t| !is(Some(t), ';') && !matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace))
        .any(|t| matches!(word(Some(t)).as_deref(), Some("impl" | "trait")))
}

/// The names between the `<` and `>` after a `fn`, a type or an `impl`.
fn picked(tokens: &[TokenTree], out: &mut dyn FnMut(&Ident)) {
    for (i, t) in tokens.iter().enumerate() {
        if let TokenTree::Group(g) = t {
            picked(&g.stream().into_iter().collect::<Vec<_>>(), out);
            continue;
        }
        let from = match word(Some(t)).as_deref() {
            Some("impl") => i + 1,
            Some("fn" | "struct" | "enum" | "union" | "type" | "trait") => i + 2,
            _ => continue,
        };
        params(tokens.get(from..).unwrap_or_default(), out);
    }
}

#[derive(Default)]
struct Found {
    names: Vec<Ident>,
    /// The variants with one of these names, and the `enum` each is of. A macro may be handed that: `enum $name`.
    variants: Vec<(Option<String>, Ident)>,
    /// What every name is brought in from: `Kind` of `use Kind::*`, or nothing where a macro is handed it.
    all_of: Vec<Option<String>>,
    /// The other names something goes by: `use Kind as K`.
    also: Vec<(String, Option<String>)>,
    /// The program's macros that name what they are given: `fn $name`.
    makers: HashSet<String>,
    /// Those that make variants of it: `enum Kind { $($name),* }`.
    cases: HashSet<String>,
}

fn word(t: Option<&TokenTree>) -> Option<String> {
    match t {
        Some(TokenTree::Ident(i)) => Some(i.to_string()),
        _ => None,
    }
}

fn is(t: Option<&TokenTree>, c: char) -> bool {
    matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn plain(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

fn known(name: &str) -> bool {
    VALUES.contains(&plain(name)) || TYPES.contains(&plain(name))
}

impl Found {
    fn read(&mut self, tokens: &[TokenTree], outside: bool) {
        for (i, t) in tokens.iter().enumerate() {
            if let TokenTree::Group(g) = t {
                // an `impl` has types of its own that are only ever `Self::Result`
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                self.read(&inner, !within(&tokens[..i]));
                continue;
            }
            let Some(gives) = word(Some(t)) else { continue };
            // `x.type` can't be written, and `$fn` is a macro's
            if is(i.checked_sub(1).and_then(|i| tokens.get(i)), '$') {
                continue;
            }
            match gives.as_str() {
                "use" => self.brings(&tokens[i + 1..]),
                // `extern crate other as core`
                "crate" if i > 0 && word(tokens.get(i - 1)).as_deref() == Some("extern") => {
                    if let (Some("as"), Some(TokenTree::Ident(name))) =
                        (word(tokens.get(i + 2)).as_deref(), tokens.get(i + 3))
                    {
                        if known(&name.to_string()) {
                            self.names.push(name.clone());
                        }
                    }
                }
                "impl" => self.kinds(&tokens[i + 1..]),
                "macro_rules" if is(tokens.get(i + 1), '!') => self.maker(tokens.get(i + 2), tokens.get(i + 3)),
                _ if GIVES.contains(&gives.as_str()) => {
                    if matches!(gives.as_str(), "enum" | "error") {
                        self.variants(&tokens[i + 1..]);
                    }
                    let Some(TokenTree::Ident(name)) = tokens.get(i + 1) else {
                        continue;
                    };
                    self.kinds(&tokens[i + 2..]);
                    let text = name.to_string();
                    let bad = match gives.as_str() {
                        // a function called `u8` doesn't stand in the way of the type
                        "fn" | "const" | "static" => outside && VALUES.contains(&plain(&text)),
                        // `type Result<T> = core::result::Result<T, Error>` is what it says
                        "type" if plain(&text) == "Result" => outside && !still(&tokens[i + 2..]),
                        "type" => outside && known(&text),
                        _ => known(&text),
                    };
                    if bad {
                        self.names.push(name.clone());
                    }
                }
                _ => {}
            }
        }
    }

    /// The variants of `enum Kind { Some(u64) }` that have one of these names.
    fn variants(&mut self, after: &[TokenTree]) {
        let of = word(after.first()).map(|n| plain(&n).to_string());
        let body = after.iter().find_map(|t| match t {
            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => Some(g.stream()),
            _ => None,
        });
        let own = body.into_iter().flatten().filter_map(|t| match t {
            TokenTree::Ident(i) if VALUES.contains(&plain(&i.to_string())) => Some((of.clone(), i)),
            _ => None,
        });
        self.variants.extend(own);
    }

    /// Whether what an `enum` of this name has is brought in, by whatever name.
    fn shown(&self) -> impl Fn(&Option<String>) -> bool {
        let mut from: HashSet<Option<String>> = self.all_of.iter().cloned().collect();
        while self
            .also
            .iter()
            .any(|(new, old)| from.contains(&Some(new.clone())) && from.insert(old.clone()))
        {}
        let any = self.brings_cases();
        move |of| from.contains(of) || from.contains(&None) || (of.is_none() && any)
    }

    /// Whether anything brought in whole can be an `enum` that a macro wrote, and not a module.
    fn brings_cases(&self) -> bool {
        let module = |n: &str| matches!(n, "crate" | "self" | "super" | "prelude");
        self.all_of.iter().any(|n| !n.as_deref().is_some_and(module))
    }

    /// `fn p<u8>(x: u8)`: a type the caller picks, under Rust's name.
    fn kinds(&mut self, after: &[TokenTree]) {
        params(after, &mut |name| {
            if known(&name.to_string()) {
                self.names.push(name.clone());
            }
        });
    }

    /// `use other::wrap as Some;`
    fn brings(&mut self, after: &[TokenTree]) {
        let list: Vec<TokenTree> = after.iter().take_while(|t| !is(Some(t), ';')).cloned().collect();
        let root = list.iter().find_map(|t| word(Some(t)));
        let rusts = root.as_deref().is_some_and(|r| HOMES.contains(&r));
        // one of the program's own is found by its name wherever it is
        let own = matches!(root.as_deref(), Some("crate" | "self" | "super"));
        self.brought(&list, None, rusts, own);
    }

    /// `up` is what a `{..}` is of: `Kind` of `use Kind::{*}`.
    fn brought(&mut self, list: &[TokenTree], up: Option<&TokenTree>, rusts: bool, own: bool) {
        // what is before the `::` in front of this one. A `$name` may be anything
        let before = |i: usize| match i.checked_sub(3) {
            Some(i) if is(i.checked_sub(1).and_then(|i| list.get(i)), '$') => None,
            Some(i) => list.get(i),
            None => up,
        };
        let text = |t: Option<&TokenTree>| word(t).map(|n| plain(&n).to_string());
        for (i, t) in list.iter().enumerate() {
            match t {
                TokenTree::Group(g) => {
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    self.brought(&inner, before(i), rusts, own);
                }
                TokenTree::Punct(p) if p.as_char() == '*' => {
                    self.all_of.push(text(before(i)));
                }
                TokenTree::Ident(name) => {
                    let called = name.to_string();
                    let renamed = i > 0 && word(list.get(i - 1)).as_deref() == Some("as");
                    if renamed {
                        // `use Kind::{self as K}`
                        let old = match text(i.checked_sub(2).and_then(|i| list.get(i))) {
                            Some(me) if me == "self" => text(before(i - 2)),
                            _ if is(i.checked_sub(3).and_then(|i| list.get(i)), '$') => None,
                            old => old,
                        };
                        self.also.push((plain(&called).to_string(), old));
                    }
                    let last = list.get(i + 1).is_none_or(|t| is(Some(t), ','));
                    let short = BROUGHT.contains(&plain(&called)) && !own;
                    // `use core::cmp::max as min` too
                    let given = if rusts { renamed } else { last };
                    if given && (known(&called) || short) {
                        self.names.push(name.clone());
                    }
                }
                _ => {}
            }
        }
    }

    fn maker(&mut self, name: Option<&TokenTree>, body: Option<&TokenTree>) {
        let (Some(name), Some(TokenTree::Group(g))) = (word(name), body) else {
            return;
        };
        if names_it(g.stream()) {
            self.makers.insert(name);
        } else if lists_it(g.stream()) {
            self.cases.insert(name);
        }
    }
}

/// Each name in `<T: Copy, const N: usize>`.
fn params(after: &[TokenTree], out: &mut dyn FnMut(&Ident)) {
    if !is(after.first(), '<') {
        return;
    }
    let mut deep = 0;
    let mut starts = false;
    for (i, t) in after.iter().enumerate() {
        match t {
            TokenTree::Punct(p) if p.as_char() == '<' => {
                deep += 1;
                starts = deep == 1;
                continue;
            }
            // `->` closes nothing
            TokenTree::Punct(p) if p.as_char() == '>' && !is(i.checked_sub(1).and_then(|i| after.get(i)), '-') => {
                deep -= 1;
                if deep == 0 {
                    return;
                }
            }
            TokenTree::Punct(p) if p.as_char() == ',' && deep == 1 => {
                starts = true;
                continue;
            }
            TokenTree::Ident(name) if starts && name == "const" => continue,
            TokenTree::Ident(name) if starts => out(name),
            _ => {}
        }
        starts = false;
    }
}

/// Whether what a `type` stands for is a `Result` still.
fn still(after: &[TokenTree]) -> bool {
    (after.iter())
        .skip_while(|t| !is(Some(t), '='))
        .take_while(|t| !is(Some(t), ';') && !is(Some(t), '<'))
        .any(|t| word(Some(t)).as_deref() == Some("Result"))
}

/// Whether a macro gives a name it is handed to something: `fn $name`, `use $path`.
fn names_it(tokens: TokenStream) -> bool {
    let all: Vec<TokenTree> = tokens.into_iter().collect();
    all.iter().enumerate().any(|(i, t)| match t {
        TokenTree::Group(g) => names_it(g.stream()),
        TokenTree::Ident(w) => {
            let gives = w == "use" || w == "as" || GIVES.iter().any(|g| w == g);
            gives && is(all.get(i + 1), '$')
        }
        _ => false,
    })
}

/// Whether a macro writes an `enum` with what it is handed in it.
fn lists_it(tokens: TokenStream) -> bool {
    let all: Vec<TokenTree> = tokens.into_iter().collect();
    all.iter().enumerate().any(|(i, t)| match t {
        TokenTree::Group(g) => lists_it(g.stream()),
        TokenTree::Ident(w) if w == "enum" => (all[i..].iter())
            .find_map(|t| match t {
                TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => Some(g.stream()),
                _ => None,
            })
            .is_some_and(|body| body.into_iter().any(|t| is(Some(&t), '$'))),
        _ => false,
    })
}

/// Rust's names handed to one of those macros.
fn made(tokens: &[TokenTree], makers: &HashSet<String>, out: &mut Vec<Ident>) {
    if makers.is_empty() {
        return;
    }
    for (i, t) in tokens.iter().enumerate() {
        let TokenTree::Group(g) = t else { continue };
        let inner: Vec<TokenTree> = g.stream().into_iter().collect();
        let called =
            i > 1 && is(tokens.get(i - 1), '!') && word(tokens.get(i - 2)).is_some_and(|n| makers.contains(&n));
        if called {
            out.extend(inner.iter().enumerate().filter_map(|(i, t)| match t {
                // `Some(x)` is a value handed over, not a name
                TokenTree::Ident(n)
                    if known(&n.to_string()) && !matches!(inner.get(i + 1), Some(TokenTree::Group(_))) =>
                {
                    Some(n.clone())
                }
                _ => None,
            }));
        }
        made(&inner, makers, out);
    }
}
