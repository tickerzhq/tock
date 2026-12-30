//! Attributes that can write a program over. An attribute macro is handed what it sits on and gives back any code it likes, after
//! every check here has read the first. Rust's own attributes only describe, and no crate can take their names. An attribute on a
//! field or a parameter is only a note for a `#[derive]`.
use crate::worlds::{self, World};
use proc_macro2::{Delimiter, TokenTree};
use std::collections::BTreeMap;
use syn::UseTree;

/// Every built-in attribute in the Rust Reference, apart from `cfg` and `cfg_attr`, which are followed.
const RUST: [&str; 50] = [
    "allow",
    "automatically_derived",
    "cold",
    "collapse_debuginfo",
    "crate_name",
    "crate_type",
    "debugger_visualizer",
    "deny",
    "deprecated",
    "derive",
    "doc",
    "expect",
    "export_name",
    "forbid",
    "global_allocator",
    "ignore",
    "inline",
    "instruction_set",
    "link",
    "link_name",
    "link_ordinal",
    "link_section",
    "macro_export",
    "macro_use",
    "must_use",
    "naked",
    "no_builtins",
    "no_implicit_prelude",
    "no_link",
    "no_main",
    "no_mangle",
    "no_std",
    "non_exhaustive",
    "optimize",
    "panic_handler",
    "path",
    "proc_macro",
    "proc_macro_attribute",
    "proc_macro_derive",
    "recursion_limit",
    "repr",
    "should_panic",
    "target_feature",
    "test",
    "track_caller",
    "type_length_limit",
    "unsafe",
    "used",
    "warn",
    "windows_subsystem",
];

/// Anchor's. They add to what they sit on, and leave its body as it is.
const ANCHOR: [&str; 10] = [
    "access_control",
    "account",
    "constant",
    "error_code",
    "event",
    "event_cpi",
    "instruction",
    "interface",
    "program",
    "zero_copy",
];

/// Notes for a `#[derive]` that may sit on the whole struct.
const DERIVED: [&str; 4] = ["borsh", "num_enum", "serde", "strum"];

/// Where a `use ..::*` brings in no attribute of another crate's.
const KNOWN: [&str; 10] = [
    "alloc",
    "anchor_lang",
    "anchor_spl",
    "core",
    "crate",
    "self",
    "solana_program",
    "std",
    "super",
    "tock",
];

/// What an item starts with, in Rust and in tock.
const ITEMS: [&str; 26] = [
    "account",
    "accounts",
    "async",
    "auto",
    "const",
    "entry",
    "enum",
    "errors",
    "event",
    "extern",
    "fn",
    "impl",
    "instruction",
    "internal",
    "macro_rules",
    "mod",
    "price",
    "program",
    "static",
    "struct",
    "trait",
    "type",
    "union",
    "unit",
    "unsafe",
    "use",
];

/// Where each attribute is that may write over the code under it, and what it says.
pub type Found = BTreeMap<worlds::At, String>;

/// What is known where an attribute stands.
#[derive(Clone, Copy)]
struct Near<'a> {
    world: &'a World,
    /// All of a macro's rules, or of what it is called with: in these, anything may be put under an attribute.
    rules: Option<&'a str>,
    /// Every name of another crate is here, through a `use other::*` or a `#[macro_use]`.
    stars: bool,
    /// They are nearer than Anchor's. At the top of a program both are as near, and then Rust takes neither.
    nearer: bool,
    /// A `#[macro_use]` at the top, which reaches into every module.
    everywhere: bool,
}

/// Reads `tokens` in the program `world` is, so one on a test is passed over.
pub fn find(tokens: &[TokenTree], world: &World, found: &mut Found) {
    let near = Near {
        world,
        rules: None,
        stars: stars(tokens),
        nearer: false,
        everywhere: crates(tokens),
    };
    read(tokens, near, found);
}

/// Whether a `use other::*` or a `#[macro_use]` on another crate is in `tokens`, and not deeper.
fn stars(tokens: &[TokenTree]) -> bool {
    let punct = |t: &TokenTree, c: char| matches!(t, TokenTree::Punct(p) if p.as_char() == c);
    let uses = (0..tokens.len()).filter(|i| matches!(&tokens[*i], TokenTree::Ident(k) if k == "use"));
    let mut uses = uses.map(|i| {
        let end = tokens[i..].iter().position(|t| punct(t, ';'));
        &tokens[i..end.map_or(tokens.len(), |n| i + n + 1)]
    });
    let foreign = |u: &[TokenTree]| match syn::parse2::<syn::ItemUse>(u.iter().cloned().collect()) {
        Ok(u) => foreign(&u.tree, None),
        Err(_) => u.iter().any(|t| punct(t, '*') || punct(t, '$')),
    };
    crates(tokens) || uses.any(foreign)
}

/// Whether a `#[macro_use]` is on another crate here.
fn crates(tokens: &[TokenTree]) -> bool {
    let mut any = false;
    for (i, t) in tokens.iter().enumerate() {
        let lead = worlds::leading(&tokens[i..]);
        let on = tokens.get(i + 2 * lead.len());
        let uses = lead.iter().flatten().any(|t| t.to_string().contains("macro_use"));
        any |= matches!(t, TokenTree::Punct(_)) && uses && matches!(on, Some(TokenTree::Ident(k)) if k == "extern");
    }
    any
}

/// Whether a `use` brings in all the names of something that isn't Rust's, Anchor's, or right around it: `use super::*`.
fn foreign(tree: &UseTree, first: Option<&str>) -> bool {
    match tree {
        UseTree::Path(p) => {
            let name = p.ident.to_string();
            let around = |n: &str| ["crate", "self", "super"].contains(&n);
            match first {
                Some(f) if !around(f) => foreign(&p.tree, first),
                _ => foreign(&p.tree, Some(&name)),
            }
        }
        UseTree::Group(g) => g.items.iter().any(|t| foreign(t, first)),
        UseTree::Glob(_) => !first.is_some_and(|f| KNOWN.contains(&f) || DERIVED.contains(&f)),
        UseTree::Name(_) | UseTree::Rename(_) => false,
    }
}

fn read(tokens: &[TokenTree], near: Near, found: &mut Found) {
    let mut rest = tokens;
    // whether a `!` was just read, so the next group is a macro's
    let mut call = false;
    while let Some((t, after)) = rest.split_first() {
        let lead = worlds::leading(rest);
        if lead.is_empty() {
            match t {
                TokenTree::Group(g) => {
                    let inside: Vec<_> = g.stream().into_iter().collect();
                    let all =
                        (call && near.rules.is_none()).then(|| g.to_string().split_whitespace().collect::<String>());
                    let here = stars(&inside);
                    let near = Near {
                        rules: near.rules.or(all.as_deref()),
                        stars: near.stars || here,
                        nearer: near.nearer || near.everywhere || here,
                        ..near
                    };
                    read(&inside, near, found);
                    call = false;
                }
                TokenTree::Punct(p) => call = p.as_char() == '!',
                _ => {}
            }
            rest = after;
            continue;
        }
        let on = &rest[2 * lead.len()..];
        if !near.world.keeps(rest) {
            rest = &on[end(on)..];
            continue;
        }
        if near.rules.is_some() || item(on) {
            let derives = lead.iter().any(|a| name(a) == "derive");
            for (i, attr) in lead.iter().enumerate() {
                if let Some(said) = unknown(attr, near, derives) {
                    let at = rest[2 * i].span().start();
                    found.insert((at.line, at.column), said);
                }
            }
        }
        rest = on;
    }
}

/// How much of `tokens` the thing they start with is, or less.
pub fn end(tokens: &[TokenTree]) -> usize {
    let last = |t: &TokenTree| match t {
        TokenTree::Punct(p) => matches!(p.as_char(), ';' | ','),
        TokenTree::Group(g) => g.delimiter() == Delimiter::Brace,
        _ => false,
    };
    tokens.iter().position(last).map_or(tokens.len(), |n| n + 1)
}

/// Whether `tokens` start with an item, or with something that may write one, and not with a field, a variant, a parameter, an
/// arm or a statement, where Rust takes no attribute macro.
fn item(tokens: &[TokenTree]) -> bool {
    let mut rest = tokens;
    if let [TokenTree::Ident(i), after @ ..] = rest {
        if i == "pub" || i == "crate" {
            rest = match after {
                [TokenTree::Group(g), after @ ..] if g.delimiter() == Delimiter::Parenthesis => after,
                _ => after,
            };
        }
    }
    let punct = |t: Option<&TokenTree>, c: char| matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c);
    let Some(TokenTree::Ident(i)) = rest.first() else {
        return false;
    };
    // `event: u8` is a field
    let named = punct(rest.get(1), ':') && !punct(rest.get(2), ':');
    if named {
        return false;
    }
    // `other::make! { .. }`
    let path = rest
        .iter()
        .take_while(|t| matches!(t, TokenTree::Ident(_)) || punct(Some(t), ':'));
    ITEMS.iter().any(|k| i == k)
        || matches!(rest.get(1), Some(TokenTree::Ident(_)))
        || punct(rest.get(path.count()), '!')
}

fn name(attr: &[TokenTree]) -> String {
    match attr.first() {
        Some(TokenTree::Ident(i)) => i.to_string().trim_start_matches("r#").to_string(),
        _ => String::new(),
    }
}

/// What `attr` says, when it isn't one tock knows.
fn unknown(attr: &[TokenTree], near: Near, derives: bool) -> Option<String> {
    let word = name(attr);
    let path = matches!(attr.get(1), Some(TokenTree::Punct(p)) if p.as_char() == ':');
    let list = |names: &[&str]| names.contains(&word.as_str());
    let known = match word.as_str() {
        "cfg" => true,
        "cfg_attr" => return near.world.given(attr).iter().find_map(|a| unknown(a, near, derives)),
        // `#[$note:meta]` in a macro's rules takes what is written in a `#[..]` where the macro is called, and that is read there
        "" => near.rules.is_some_and(|all| picks(attr, all)),
        // `#[clippy::msrv]` is a tool's, until a crate or a module is called `clippy`
        _ if path => false,
        _ => {
            let derived = !near.stars && (derives || near.rules.is_some());
            list(&RUST) || (!near.nearer && list(&ANCHOR)) || (derived && list(&DERIVED))
        }
    };
    (!known).then(|| {
        let mut said = String::new();
        for t in attr.iter().take_while(|t| !matches!(t, TokenTree::Group(_))) {
            said += &t.to_string();
        }
        said
    })
}

/// `$note` or `$note:meta`, where nothing but `#[$note:meta]` in `rules` gives `$note` what it is.
fn picks(attr: &[TokenTree], rules: &str) -> bool {
    let [TokenTree::Punct(d), TokenTree::Ident(note), ..] = attr else {
        return false;
    };
    let given = rules.matches(&format!("${note}:")).count();
    d.as_char() == '$' && given > 0 && given == rules.matches(&format!("#[${note}:meta]")).count()
}

/// Whether a `use` of `path` gives another crate's macro the name of an attribute tock writes or passes over.
pub fn taken(name: &str, path: &[String]) -> bool {
    let from = path.first().map(String::as_str).unwrap_or_default();
    let attribute = name != "instruction" && ANCHOR.iter().chain(&DERIVED).any(|a| name == *a);
    let own = ["crate", "self", "super"].contains(&from);
    attribute && (own || !KNOWN.contains(&from))
}
