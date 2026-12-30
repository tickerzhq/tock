//! A `static` that can be written. Solana has nowhere to keep one: a program is shared by everything that runs it, so
//! it holds no data of its own that changes (https://solana.com/developers/docs/programs/limitations). The checks count
//! on that too. A number the caller chose could go into one and come out as if the program had made it.
use crate::body;
use crate::types::Types;
use proc_macro2::{Ident, TokenTree};
use std::collections::HashSet;

/// Rust's own types that are written through a plain `&`, besides those that end in `Cell` or begin with `Atomic`.
const WRITTEN: [&str; 9] = [
    "Mutex",
    "RwLock",
    "ReentrantLock",
    "OnceLock",
    "LazyLock",
    "Lazy",
    "Once",
    "Condvar",
    "LocalKey",
];

/// Types from outside the program that never change behind a plain `&`.
const PLAIN: [&str; 21] = [
    "Pubkey",
    "String",
    "Vec",
    "Box",
    "Cow",
    "Option",
    "Result",
    "Range",
    "RangeInclusive",
    "RangeFrom",
    "RangeTo",
    "RangeToInclusive",
    "Fn",
    "FnMut",
    "FnOnce",
    "Send",
    "Sync",
    "Sized",
    "PhantomData",
    "NonZero",
    "Ordering",
];

/// Macros that write a `static` which is set later.
const LATER: [&str; 2] = ["thread_local", "lazy_static"];

/// Why a `static` can't be one.
pub enum Why {
    /// It is written to: `static mut`, or a type that is written through a `&`.
    Written,
    /// Its type is another crate's, or a macro's.
    Unseen(String),
}

/// Every name in a type but the ones that are a length: `N` in `[u8; N]`. A type can have a name in capitals too.
fn not_lengths(ty: &[TokenTree], out: &mut HashSet<String>) {
    let mut length = false;
    for t in ty {
        match t {
            TokenTree::Punct(p) if p.as_char() == ';' => length = true,
            TokenTree::Group(g) if !length => not_lengths(&g.stream().into_iter().collect::<Vec<_>>(), out),
            TokenTree::Ident(i) if !length => {
                out.insert(i.to_string());
            }
            _ => {}
        }
    }
}

/// Every `static` in here that can be written, or that may be.
pub fn changing(tokens: &[TokenTree], types: &Types, out: &mut Vec<(Ident, Why)>) {
    let word = |t: Option<&TokenTree>| match t {
        Some(TokenTree::Ident(i)) => Some(i.to_string()),
        _ => None,
    };
    let is = |t: Option<&TokenTree>, c: char| matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c);
    for (i, t) in tokens.iter().enumerate() {
        let at = match t {
            TokenTree::Group(g) => {
                changing(&g.stream().into_iter().collect::<Vec<_>>(), types, out);
                continue;
            }
            TokenTree::Ident(at) => at,
            _ => continue,
        };
        if LATER.contains(&at.to_string().as_str()) && is(tokens.get(i + 1), '!') {
            out.push((at.clone(), Why::Written));
            continue;
        }
        // `&'static str`
        if at != "static" || is(i.checked_sub(1).and_then(|i| tokens.get(i)), '\'') {
            continue;
        }
        if word(tokens.get(i + 1)).as_deref() == Some("mut") {
            let name = match tokens.get(i + 2) {
                Some(TokenTree::Ident(n)) => n.clone(),
                _ => at.clone(),
            };
            out.push((name, Why::Written));
            continue;
        }
        // `static NAME: T = ..;`, and `static $name: T` in a macro
        let named = i + 1 + usize::from(is(tokens.get(i + 1), '$'));
        let (Some(TokenTree::Ident(name)), true) = (tokens.get(named), is(tokens.get(named + 1), ':')) else {
            continue;
        };
        let ty: Vec<TokenTree> = (tokens[named + 2..].iter())
            .take_while(|t| !is(Some(t), '=') && !is(Some(t), ';'))
            .cloned()
            .collect();
        // every name in it, inside `[..]` and `(..)` too
        let mut all = HashSet::new();
        body::words(types.real(&ty, &[]).ty.into_iter().collect(), &mut all);
        let written = |n: &String| n.ends_with("Cell") || n.starts_with("Atomic") || WRITTEN.contains(&n.as_str());
        let holds = |n: &String| {
            let one = TokenTree::Ident(Ident::new(n, name.span()));
            types.deep(&[one]).iter().any(written)
        };
        if all.iter().any(|n| written(n) || (types.known(n) && holds(n))) {
            out.push((name.clone(), Why::Written));
            continue;
        }
        let mut named = HashSet::new();
        not_lengths(&types.real(&ty, &[]).ty, &mut named);
        let made = |n: &&String| {
            n.starts_with(|c: char| c.is_ascii_uppercase())
                && !PLAIN.contains(&n.as_str())
                && !n.starts_with("NonZero")
                && !types.known(n)
        };
        let given = ty
            .iter()
            .any(|t| is(Some(t), '$'))
            .then(|| "type a macro is given".to_string());
        if let Some(n) = given.or_else(|| named.iter().filter(made).min().map(|n| format!("`{n}`"))) {
            out.push((name.clone(), Why::Unseen(n)));
        }
    }
}
