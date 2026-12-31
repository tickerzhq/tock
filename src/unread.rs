//! Code tock can't read. Beside a debt nothing may hide: another file, or a macro or a derive of another crate, can write an
//! `impl Drop` that moves collateral after the last check, and no call shows where. So each one is refused by name.
use crate::body::{Macros, KNOWN};
use crate::worlds::{self, World};
use crate::{attrs, limits};
use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use std::collections::HashSet;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Path, Token, UseTree};

/// Crates whose macros and derives write nothing that touches an account by itself.
const TRUSTED: [&str; 15] = [
    "alloc",
    "anchor_lang",
    "anchor_spl",
    "borsh",
    "bytemuck",
    "core",
    "num_derive",
    "num_enum",
    "serde",
    "solana_msg",
    "solana_program",
    "solana_pubkey",
    "std",
    "strum",
    "tock",
];

/// Rust's derives and Anchor's.
const DERIVES: [&str; 15] = [
    "Accounts",
    "AnchorDeserialize",
    "AnchorSerialize",
    "BorshDeserialize",
    "BorshSerialize",
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Eq",
    "Hash",
    "InitSpace",
    "Ord",
    "PartialEq",
    "PartialOrd",
];

/// `include!` has an error of its own. `security_txt!` is how a program says who to write to, and only a macro can.
const ELSEWHERE: [&str; 2] = ["include", "security_txt"];

pub struct Unread {
    pub at: Span,
    pub says: String,
    pub why: &'static str,
    pub help: &'static str,
}

struct Reader<'a> {
    world: &'a World,
    macros: &'a Macros,
    /// Names a `use` gives to something of another crate, straight or through a module of the program's.
    outside: HashSet<String>,
    /// The program's own `enum`s: `use Side::*` brings in no macro.
    enums: HashSet<String>,
    found: Vec<Unread>,
}

/// What can't be read in `tokens`, in the program `world` is.
pub fn find(tokens: &[TokenTree], world: &World, macros: &Macros) -> Vec<Unread> {
    let mut crates = after(tokens, "crate");
    crates.retain(|c| c != "self" && !TRUSTED.contains(&c.as_str()));
    let mut r = Reader {
        world,
        macros,
        outside: outside(macros, crates),
        enums: after(tokens, "enum"),
        found: vec![],
    };
    r.read(tokens, false);
    r.found
}

/// Every name of something from another crate. `out`: the ones an `extern crate` gives.
fn outside(macros: &Macros, mut out: HashSet<String>) -> HashSet<String> {
    loop {
        let before = out.len();
        for (name, path) in macros.given() {
            let (Some(first), Some(last)) = (path.first(), path.last()) else {
                continue;
            };
            let far = !TRUSTED.contains(&first.as_str()) && !macros.is_own(first);
            if far || out.contains(last) || path.iter().any(|p| out.contains(p)) {
                out.insert(name.trim_start_matches("r#").to_string());
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

fn punct(t: Option<&TokenTree>, c: char) -> bool {
    matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn ident(t: Option<&TokenTree>) -> Option<String> {
    match t {
        Some(TokenTree::Ident(i)) => Some(i.to_string().trim_start_matches("r#").to_string()),
        _ => None,
    }
}

impl Reader<'_> {
    /// `given`: these are what a macro of the program's is called with, so it may take them apart.
    fn read(&mut self, tokens: &[TokenTree], given: bool) {
        let mut i = 0;
        while i < tokens.len() {
            let rest = &tokens[i..];
            let lead = worlds::leading(rest);
            if !lead.is_empty() {
                let on = &rest[2 * lead.len()..];
                if !self.world.keeps(rest) {
                    i = tokens.len() - on.len() + attrs::end(on);
                    continue;
                }
                let uses = lead.iter().flatten().any(|t| t.to_string().contains("macro_use"));
                if uses && ident(on.first()).as_deref() == Some("extern") {
                    self.star(rest[0].span());
                }
                for attr in &lead {
                    self.attribute(attr);
                }
                i = tokens.len() - on.len();
                continue;
            }
            let word = ident(rest.first());
            let bang = word.is_some() && punct(rest.get(1), '!');
            match word.as_deref() {
                Some("macro_rules") if bang => {
                    let name = 2 + usize::from(punct(rest.get(2), '$'));
                    if let Some(TokenTree::Group(g)) = rest.get(name + 1) {
                        self.rules(rest[0].span(), &ident(rest.get(name)).unwrap_or_default(), &inside(g));
                        i += name + 2;
                        continue;
                    }
                }
                Some(k @ ("mod" | "use" | "extern")) if given => self.apart(rest[0].span(), k),
                Some("mod") => self.module(rest),
                Some("use") => self.brings(rest),
                Some(_) if bang => {
                    if let Some(TokenTree::Group(g)) = rest.get(2) {
                        let own = self.call(tokens, i);
                        self.read(&inside(g), own);
                        i += 3;
                        continue;
                    }
                }
                _ => {}
            }
            if let TokenTree::Group(g) = &tokens[i] {
                self.read(&inside(g), given);
            }
            i += 1;
        }
    }

    fn say(&mut self, at: Span, says: String, why: &'static str, help: &'static str) {
        self.found.push(Unread { at, says, why, help });
    }

    fn apart(&mut self, at: Span, word: &str) {
        self.say(
            at,
            format!("a macro of the program's own is given `{word}`, and tock can't tell what it makes of it."),
            "it can take what it is given apart, and bring in code from elsewhere",
            "write it out, without the macro",
        );
    }

    /// The rules of a macro the program writes: `(what it is given) => {what it makes};`. Only the second makes code. What it
    /// makes is read as it stands, and that says what it is only when no name, `!` or `;` in it comes from somewhere else.
    fn rules(&mut self, at: Span, name: &str, all: &[TokenTree]) {
        let mut arms = vec![];
        let mut i = 0;
        while let (Some(TokenTree::Group(from)), true, true, Some(TokenTree::Group(to))) = (
            all.get(i),
            punct(all.get(i + 1), '='),
            punct(all.get(i + 2), '>'),
            all.get(i + 3),
        ) {
            arms.push((inside(from), inside(to)));
            i += 4 + usize::from(punct(all.get(i + 4), ';'));
        }
        let mut whole = i >= all.len();
        for (from, to) in &arms {
            let mut tokens = HashSet::new();
            whole &= whole_tokens(from, &mut tokens) && passes(to, &tokens);
            self.read(to, false);
        }
        if !whole {
            self.say(
                at,
                format!("`{name}!` puts code together from single tokens, and tock can't tell what it makes."),
                "a name from here and a `!` from there make a call",
                "take whole pieces, such as `$x:expr`, or hand on all of `$($x:tt)*` by itself",
            );
        }
        if i < all.len() {
            self.read(all, false);
        }
    }

    /// `mod helper;`, or in a macro anything else that isn't `mod helper {..}`.
    fn module(&mut self, t: &[TokenTree]) {
        let n = 1 + usize::from(punct(t.get(1), '$'));
        let here = matches!(t.get(n + 1), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace);
        if let (Some(name), false) = (ident(t.get(n)), here) {
            self.say(
                t[0].span(),
                format!("`mod {name};` is in another file, and tock can't read what it does to an account."),
                "an `impl` there can run where no call is written",
                "write the module here, between braces",
            );
        }
    }

    fn star(&mut self, at: Span) {
        self.say(
            at,
            "this brings in every macro of another crate, and tock can't tell which one a name stands for.".into(),
            "one may be called `msg` or `Clone`",
            "name what you need: `use other::{this, that};`",
        );
    }

    fn brings(&mut self, t: &[TokenTree]) {
        let end = t.iter().position(|t| punct(Some(t), ';')).map_or(t.len(), |n| n + 1);
        // `$crate` is this program
        let mut all: Vec<TokenTree> = vec![];
        for (i, x) in t[..end].iter().enumerate() {
            if !(punct(Some(x), '$') && ident(t.get(i + 1)).as_deref() == Some("crate")) {
                all.push(x.clone());
            }
        }
        match syn::parse2::<syn::ItemUse>(all.into_iter().collect()) {
            Ok(u) if self.far(&u.tree, None) => self.star(t[0].span()),
            // `use` can be a word in what a macro is given
            Err(_) if t[..end].iter().any(|t| punct(Some(t), '$')) => self.say(
                t[0].span(),
                "tock can't tell what this `use` brings in: a macro fills in its path.".into(),
                "it may bring in a macro called `msg` or `Clone`",
                "write the `use` out, without the macro",
            ),
            _ => {}
        }
    }

    /// Whether a `use` has a `*` on something that isn't Rust's, Anchor's or the program's.
    fn far(&self, tree: &UseTree, first: Option<&str>) -> bool {
        match tree {
            UseTree::Path(p) => {
                let name = p.ident.to_string();
                let name = name.trim_start_matches("r#");
                // `crate::other` is another crate after an `extern crate other`
                let over = first.is_none_or(|f| ["crate", "self", "super"].contains(&f)) || self.outside.contains(name);
                self.far(&p.tree, if over { Some(name) } else { first })
            }
            UseTree::Group(g) => g.items.iter().any(|t| self.far(t, first)),
            UseTree::Glob(_) => !first.is_some_and(|f| self.near(f)),
            UseTree::Name(_) | UseTree::Rename(_) => false,
        }
    }

    /// Whether a path that starts with `first` leads to Rust, Anchor or the program itself.
    fn near(&self, first: &str) -> bool {
        let known = TRUSTED.contains(&first) || self.macros.is_own(first) || self.enums.contains(first);
        known && !self.outside.contains(first)
    }

    fn attribute(&mut self, attr: &[TokenTree]) {
        let says: Vec<TokenTree> = match attr.get(1) {
            Some(TokenTree::Group(g)) => inside(g),
            _ => vec![],
        };
        match ident(attr.first()).as_deref() {
            Some("cfg") => {}
            Some("cfg_attr") => {
                for a in self.world.given(attr) {
                    self.attribute(&a);
                }
            }
            Some("derive") => {
                let all = Punctuated::<Path, Token![,]>::parse_terminated;
                let named = all.parse2(says.iter().cloned().collect::<TokenStream>());
                let known = |p: &Path| {
                    let path: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
                    match path.as_slice() {
                        [one] => (DERIVES.contains(&one.as_str()) || self.brought(one)) && !self.outside.contains(one),
                        [first, ..] => TRUSTED.contains(&first.as_str()) && !self.outside.contains(first),
                        [] => false,
                    }
                };
                let far = match &named {
                    Ok(all) => all.iter().find(|p| !known(p)).map(text),
                    Err(_) => Some(says.into_iter().collect::<TokenStream>().to_string()),
                };
                if let Some(name) = far {
                    self.say(
                        attr[0].span(),
                        format!("tock can't tell what `#[derive({name})]` writes, or what that does to an account."),
                        "it can write an `impl` that runs where no call is written",
                        "write the `impl` out. Rust's own derives and Anchor's are fine",
                    );
                }
            }
            _ => self.read(&says, false),
        }
    }

    /// Whether a `use` gives this name to something of Rust's or Anchor's.
    fn brought(&self, name: &str) -> bool {
        (self.macros.given()).any(|(n, path)| n == name && path.first().is_some_and(|f| TRUSTED.contains(&f.as_str())))
    }

    /// The macro called at `i`: `make!(..)`, `other::make!{..}` or `$make![..]`. Whether it may be one the program wrote.
    fn call(&mut self, tokens: &[TokenTree], i: usize) -> bool {
        let mut path = vec![ident(tokens.get(i)).unwrap_or_default()];
        let mut at = i;
        while at >= 2 && punct(tokens.get(at - 1), ':') && punct(tokens.get(at - 2), ':') {
            let Some(name) = at.checked_sub(3).and_then(|n| ident(tokens.get(n))) else {
                at -= 2;
                break;
            };
            path.insert(0, name);
            at -= 3;
        }
        let before = |c| at > 0 && punct(tokens.get(at - 1), c);
        let given = before('$') && path[0] != "crate";
        let last = path.last().cloned().unwrap_or_default();
        let ok = match path.as_slice() {
            // what one of the program's macros calls is what it is given, and `include!` is looked for there on its own
            [_] if given => !self.hands_on(),
            _ if given => false,
            [one] => {
                let known = limits::known_macro(one) || ELSEWHERE.contains(&one.as_str()) || self.brought(one);
                // one that takes the name of a check has an error of its own
                let fine = !self.outside.contains(one) || one == "security_txt" || KNOWN.contains(&one.as_str());
                (self.macros.own.contains_key(one) || known) && fine
            }
            [first, ..] if TRUSTED.contains(&first.as_str()) || self.brought(first) => !self.outside.contains(first),
            [on @ .., _] if self.macros.is_own(&on[0]) => {
                self.macros.own.contains_key(&last)
                    && !self.outside.contains(&last)
                    && !on.iter().any(|p| self.outside.contains(p))
            }
            _ => last == "security_txt",
        };
        if !ok {
            let name = if given { format!("${last}") } else { path.join("::") };
            self.say(
                tokens[at].span(),
                format!("tock can't tell what `{name}!` writes here, or what that does to an account."),
                "a macro of another crate can write an `impl` that runs where no call is written",
                "write the code out. Rust's own macros, Anchor's, tock's and the program's are fine",
            );
        }
        given || self.macros.own.contains_key(&last)
    }

    /// Whether anything of another crate could be what a macro is given to call.
    fn hands_on(&self) -> bool {
        !self.outside.is_empty()
            || self.macros.words().any(|t| {
                let all: Vec<_> = t.into_iter().collect();
                paths(&all).iter().any(|first| !self.near(first))
            })
    }
}

/// Every name that stands right after `word`: the program's own `enum`s, or the crates in `extern crate`.
fn after(tokens: &[TokenTree], word: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for (i, t) in tokens.iter().enumerate() {
        if let TokenTree::Group(g) = t {
            out.extend(after(&inside(g), word));
        }
        if ident(Some(t)).as_deref() == Some(word) {
            out.extend(ident(tokens.get(i + 1)));
        }
    }
    out
}

fn inside(g: &Group) -> Vec<TokenTree> {
    g.stream().into_iter().collect()
}

/// Whether what a macro takes token by token is only ever a whole run of them, `$($x:tt)*`. The names go in `out`.
fn whole_tokens(from: &[TokenTree], out: &mut HashSet<String>) -> bool {
    let mut whole = true;
    for (i, t) in from.iter().enumerate() {
        let TokenTree::Group(g) = t else {
            // `$x:tt` by itself
            whole &= !(punct(Some(t), '$')
                && punct(from.get(i + 2), ':')
                && ident(from.get(i + 3)).as_deref() == Some("tt"));
            continue;
        };
        let has = inside(g);
        let run = i > 0 && punct(from.get(i - 1), '$') && punct(has.first(), '$') && punct(has.get(2), ':');
        if run && has.len() == 4 && ident(has.get(3)).as_deref() == Some("tt") {
            out.extend(ident(has.get(1)));
            whole &= ['*', '+', '?'].iter().any(|c| punct(from.get(i + 1), *c));
        } else {
            whole &= whole_tokens(&has, out);
        }
    }
    whole
}

/// Whether what a macro makes hands on each run in `runs` whole, with nothing beside it to make a call or an item of it.
fn passes(to: &[TokenTree], runs: &HashSet<String>) -> bool {
    let is = |t: Option<&TokenTree>, all: &str| all.chars().any(|c| punct(t, c));
    let mut whole = true;
    for (i, t) in to.iter().enumerate() {
        let run = |t: Option<&TokenTree>| ident(t).is_some_and(|n| runs.contains(&n));
        let TokenTree::Group(g) = t else {
            whole &= !(punct(Some(t), '$') && run(to.get(i + 1)));
            continue;
        };
        let has = inside(g);
        if i > 0 && punct(to.get(i - 1), '$') && has.len() == 2 && punct(has.first(), '$') && run(has.get(1)) {
            let before = i < 2 || is(to.get(i - 2), ",;=>");
            let after = to.get(i + 2).is_none() || is(to.get(i + 2), ",");
            whole &= is(to.get(i + 1), "*+?") && before && after;
        } else {
            whole &= passes(&has, runs);
        }
    }
    whole
}

fn text(p: &Path) -> String {
    let all: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
    all.join("::")
}

/// The first name of each path in here: `other` in `other::make`.
fn paths(tokens: &[TokenTree]) -> Vec<String> {
    let mut out = vec![];
    for (i, t) in tokens.iter().enumerate() {
        if let TokenTree::Group(g) = t {
            out.extend(paths(&inside(g)));
        }
        let on = punct(tokens.get(i + 1), ':') && punct(tokens.get(i + 2), ':');
        let from = i >= 2 && punct(tokens.get(i - 1), ':') && punct(tokens.get(i - 2), ':');
        if let (Some(name), true, false) = (ident(Some(t)), on, from) {
            out.push(name);
        }
    }
    out
}
