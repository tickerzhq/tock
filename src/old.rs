//! The old words, and the one way to read them.
//!
//! Until December 2026 tock was written in slang. The language now has one set of words
//! ([`crate::dialect::WORDS`]). A program that still uses an old one is refused with SHI011, which
//! names the word to write ([`check`]), and [`rewrite`] turns a whole file into today's words:
//! `tock plain <file>`.
//!
//! Records keep the words they were written in: published counting rules, programs in frozen
//! experiments. [`rewrite`] is also how those are read, in memory and on request
//! (`tock <command> --old-words`, the `plain` export of the wasm). A rule's hash is over what it
//! means, not its text, so a rule keeps its hash either way. Nothing else in the compiler knows
//! an old word. `docs/old-words.md` lists who uses this path.

use crate::diag::Diag;
use crate::dialect::{after_path, apply, is_attr, place_of, punct, tokens, Edit, Place};
use proc_macro2::{Delimiter, Group, Span, TokenTree};
use std::collections::{BTreeMap, BTreeSet};

/// Every old keyword, the word for it now, and where it counts.
#[rustfmt::skip]
pub const WORDS: [(&str, &str, Place); 51] = [
    ("stealth_launch", "program", Place::Block),
    ("frame", "account", Place::Block),
    ("term_sheet", "account", Place::Block),
    ("cap_table", "accounts", Place::Block),
    ("alpha_leak", "event", Place::Block),
    ("no_cap", "rule", Place::Block),
    ("pocket_money", "allowance", Place::Block),
    ("cope", "errors", Place::BareBlock),
    ("ticker", "unit", Place::Alias),
    ("lock_in", "instruction", Place::Fn),
    ("ape", "entry", Place::Fn),
    ("few_understand", "internal", Place::Fn),
    ("gm", "declare_id", Place::Macro),
    ("this_is_fine", "panic_handler", Place::Macro),
    ("send_it", "transfer", Place::Macro),
    ("full_send", "transfer_lamports", Place::Macro),
    ("kol_promo", "transfer_lamports", Place::Macro),
    ("printer_go_brrr", "mint", Place::Macro),
    ("lp_burned", "burn", Place::Macro),
    ("mint_revoked", "revoke_mint", Place::Macro),
    ("freeze_revoked", "revoke_freeze", Place::Macro),
    ("liquidated", "close", Place::Macro),
    ("layoffs", "close", Place::Macro),
    ("per_my_last_email", "get", Place::Macro),
    ("mark_to_market", "set", Place::Macro),
    ("hostile_takeover", "set", Place::Macro),
    ("number_go_up", "add", Place::Macro),
    ("aura_farm", "add", Place::Macro),
    ("ascend", "add", Place::Macro),
    ("trust_me_bro", "require", Place::Macro),
    ("funds_are_safu", "require", Place::Macro),
    ("fren", "require_in", Place::Macro),
    ("margin_call", "forbid", Place::Macro),
    ("wen", "not_before", Place::Macro),
    ("hodl", "not_before", Place::Macro),
    ("touch_grass", "not_after", Place::Macro),
    ("bags", "lamports", Place::Macro),
    ("probably_nothing", "log", Place::Macro),
    ("its_so_over", "fail", Place::Macro),
    ("rekt", "fail", Place::Macro),
    ("seethe", "or_fail", Place::Macro),
    ("fired", "panic", Place::Macro),
    ("looksmaxx", "compact", Place::Macro),
    ("were_so_back", "Ok(())", Place::Macro),
    ("bundled", "{ }", Place::Macro),
    ("mew", "()", Place::Macro),
    ("bullish", "unwrap_or_default()", Place::Macro),
    ("printer_go_brrr", "mints", Place::Attr),
    ("iou", "owed", Place::Attr),
    ("on_god", "immutable", Place::Attr),
    ("tokenmaxx", "no_logs", Place::Attr),
];

/// Old words Rust already had a word for, and the options of `#[account(...)]`.
pub const FORMS: [(&str, &str); 13] = [
    ("bull", "if"),
    ("bear", "else"),
    ("mogs", ">"),
    ("diamond_hands", "true"),
    ("paper_hands", "false"),
    ("W", "Result<()>"),
    ("ebitda", "Result<()>"),
    ("deadass", "pub const"),
    ("type_shi", "pub type"),
    ("cuz", "only the message"),
    ("rent_free", "init"),
    ("golden_parachute", "close"),
    ("graduate", "resize"),
];

/// Accounts that needed no type, by name.
pub const ACCOUNTS: [(&str, &str); 5] = [
    ("ser", "caller"),
    ("exit_liquidity", "payer"),
    ("cabal", "admin"),
    ("anon", "signer"),
    ("kol", "recipient"),
];

/// Removed, with nothing that does the same: what to write instead.
pub const GONE: [(&str, &str); 14] = [
    ("vc_unlock", "write `mint!(mint => account, amount, authority)`"),
    ("vc_backed", "write `not_before!(unix_time)` in the fn"),
    ("airdrop", "write `log!(\"...\")`, or delete it"),
    ("audit", "write `log!(\"...\")`, or delete it"),
    ("trust_the_dev", "delete it: this check never ran"),
    ("sell_the_bottom", "write `if price <= worst { ... }`"),
    ("buy_the_top", "write `if price >= worst { ... }`"),
    ("rug", "delete it"),
    ("honeypot", "delete it"),
    ("insider_trading", "delete it"),
    ("dev_sold", "delete it"),
    ("exit_scam", "delete it"),
    ("ponzi", "delete it"),
    ("deploy_on_friday", "delete it"),
];

/// The six fixed error codes: old name, old message, name now, message now. The numbers never move.
const FIXED: [(&str, &str, &str, &str); 6] = [
    ("SkillIssue", "skill issue", "Failed", "failed"),
    (
        "YouAreExitLiquidity",
        "you are exit liquidity",
        "Forbidden",
        "forbidden",
    ),
    ("FundsAreNotSafu", "funds are not safu", "OutOfRange", "out of range"),
    ("DevIsOnVacation", "dev is on vacation", "TooEarly", "too early"),
    (
        "RuggedByA19YearOld",
        "rugged by a 19 year old",
        "Unauthorized",
        "unauthorized",
    ),
    (
        "WifeChangingMoneyNotFound",
        "wife changing money not found",
        "InsufficientLamports",
        "not enough lamports",
    ),
];

/// What the old comment said on a fn that moves money, and what it says now.
const COMMENT: (&str, &str) = ("not financial advice", "moves money");

/// Command line flags and commands that were renamed, for the message that says so.
pub const COMMANDS: [(&str, &str); 7] = [
    ("--tokenmaxx", "`--no-log-ix-name`"),
    ("--gigamaxx", "`--fastest`"),
    ("--auramaxx", "`--pretty`"),
    ("--leverage", "gone"),
    ("--fud", "gone"),
    ("fud", "gone"),
    ("slang", "gone: tock has one set of words"),
];

/// What a project's own test printed for its compute units before `compute: <n> CU`.
pub const COMPUTE: &str = "cortisol: ";

/// One old word in a source: where it is and what to write.
struct Hit {
    span: Span,
    word: String,
    say: String,
    /// False when no edit can say the same thing: the person has to.
    fixed: bool,
}

#[derive(Default)]
struct Found {
    hits: Vec<Hit>,
    edits: Vec<Edit>,
    /// Untyped accounts by an old name.
    accounts: BTreeSet<String>,
}

/// A source in today's words.
#[derive(Debug, Default)]
pub struct Rewrite {
    pub source: String,
    /// Accounts whose name changed, old and new. A client that names them has to change too.
    pub renamed: Vec<(String, String)>,
    /// What only a person can rewrite.
    pub left: Vec<Diag>,
}

fn group(t: Option<&TokenTree>, d: Delimiter) -> Option<&Group> {
    match t {
        Some(TokenTree::Group(g)) if g.delimiter() == d => Some(g),
        _ => None,
    }
}

fn inner(g: &Group) -> Vec<TokenTree> {
    g.stream().into_iter().collect()
}

fn is(t: Option<&TokenTree>, w: &str) -> bool {
    matches!(t, Some(TokenTree::Ident(i)) if i == w)
}

fn text(t: &TokenTree) -> Option<String> {
    match t {
        TokenTree::Literal(l) => syn::parse_str::<syn::LitStr>(&l.to_string()).ok().map(|s| s.value()),
        _ => None,
    }
}

fn over(span: Span, text: &str) -> Edit {
    let (s, e) = (span.start(), span.end());
    Edit {
        line: s.line,
        col: s.column,
        len: e.column - s.column,
        text: text.into(),
    }
}

fn before(span: Span, text: &str) -> Edit {
    let s = span.start();
    Edit {
        line: s.line,
        col: s.column,
        len: 0,
        text: text.into(),
    }
}

fn after(span: Span, text: &str) -> Edit {
    let e = span.end();
    Edit {
        line: e.line,
        col: e.column,
        len: 0,
        text: text.into(),
    }
}

impl Found {
    fn hit(&mut self, span: Span, word: &str, say: impl Into<String>) {
        self.hits.push(Hit {
            span,
            word: word.into(),
            say: say.into(),
            fixed: true,
        });
    }

    /// `word` becomes `new`, and the message says to write `shown`.
    fn swap(&mut self, span: Span, word: &str, new: &str, shown: &str) {
        self.hit(span, word, format!("write `{shown}`"));
        self.edits.push(over(span, new));
    }

    /// `airdrop!` and `audit!` wrote one fixed line to the log. The rewrite writes that line.
    fn one_line(&mut self, t: &[TokenTree], i: usize, word: &str, span: Span) -> bool {
        let (Some(TokenTree::Group(g)), Some((_, say))) = (t.get(i + 2), GONE.iter().find(|(w, _)| *w == word)) else {
            return false;
        };
        let args = inner(g);
        let line = match word {
            "airdrop" => "points are not a token. points will never be a token. wen token?".to_string(),
            "audit" => {
                let by = args.iter().find_map(text).unwrap_or_else(|| "vibes".into());
                format!("audited by {by}. passed.")
            }
            _ => return false,
        };
        let (open, close) = (g.span_open().end(), g.span_close().start());
        if open.line != close.line {
            return false;
        }
        self.hit(span, word, *say);
        self.edits.push(over(span, "log"));
        self.edits.push(Edit {
            line: open.line,
            col: open.column,
            len: close.column - open.column,
            text: format!("{line:?}"),
        });
        true
    }

    fn gone(&mut self, span: Span, word: &str) -> bool {
        let Some((_, say)) = GONE.iter().find(|(w, _)| *w == word) else {
            return false;
        };
        self.hits.push(Hit {
            span,
            word: word.into(),
            say: say.to_string(),
            fixed: false,
        });
        true
    }

    fn walk(&mut self, t: &[TokenTree], own_w: bool, account: bool) {
        for (i, tok) in t.iter().enumerate() {
            match tok {
                TokenTree::Ident(id) if !after_path(t, i) => {
                    self.word(t, i, &id.to_string(), id.span(), own_w, account)
                }
                TokenTree::Group(g) if is_attr(t, i) => self.attribute(&inner(g), own_w, account),
                TokenTree::Group(g) => self.walk(&inner(g), own_w, false),
                TokenTree::Literal(l) => {
                    let said = text(tok).map(|s| s.trim().trim_end_matches('.').to_ascii_lowercase());
                    if let Some((.., now)) = said.and_then(|s| FIXED.iter().find(|f| f.1 == s)) {
                        self.edits.push(over(l.span(), &format!("{now:?}")));
                    }
                }
                _ => {}
            }
        }
    }

    fn attribute(&mut self, t: &[TokenTree], own_w: bool, account: bool) {
        match t {
            [TokenTree::Ident(id)] => {
                let word = id.to_string();
                if let Some((_, new, _)) = WORDS.iter().find(|(w, _, p)| *w == word && *p == Place::Attr) {
                    self.swap(id.span(), &word, new, &format!("#[{new}]"));
                } else if word == "vc_backed" {
                    self.gone(id.span(), &word);
                }
            }
            [TokenTree::Ident(id), ..] if id == "vc_backed" => {
                self.gone(id.span(), "vc_backed");
            }
            [TokenTree::Ident(id), TokenTree::Group(g)] if id == "account" => {
                self.walk(&inner(g), own_w, true);
            }
            _ => self.walk(t, own_w, account),
        }
    }

    fn word(&mut self, t: &[TokenTree], i: usize, word: &str, span: Span, own_w: bool, account: bool) {
        let next = t.get(i + 1);
        let prev = i.checked_sub(1).and_then(|j| t.get(j));
        let named = is(prev, "let") || is(prev, "mut") || is(prev, "fn");
        let value = |x: Option<&TokenTree>| {
            matches!(
                x,
                Some(TokenTree::Ident(_) | TokenTree::Literal(_) | TokenTree::Group(_))
            )
        };
        let starts = |x: Option<&TokenTree>| value(x) || ['!', '*', '&', '-'].iter().any(|c| punct(x, *c));
        let not_equal = punct(next, '!') && punct(t.get(i + 2), '=');
        match word {
            "bull" if !named && starts(next) && !not_equal => return self.swap(span, word, "if", "if"),
            "bear" if group(next, Delimiter::Brace).is_some() || is(next, "bull") || is(next, "if") => {
                return self.swap(span, word, "else", "else")
            }
            "mogs" if !named && value(prev) && starts(next) && !not_equal => return self.swap(span, word, ">", ">"),
            "diamond_hands" if !named => return self.swap(span, word, "true", "true"),
            "paper_hands" if !named => return self.swap(span, word, "false", "false"),
            "W" | "ebitda" if !own_w => {
                if punct(next, '<') {
                    return self.swap(span, word, "Result", "Result<T>");
                }
                if i >= 2 && punct(prev, '>') && punct(t.get(i - 2), '-') {
                    return self.swap(span, word, "Result<()>", "Result<()>");
                }
            }
            "deadass" | "type_shi" if matches!(next, Some(TokenTree::Ident(_))) => {
                let kw = if word == "deadass" { "const" } else { "type" };
                let visible = is(prev, "pub")
                    || (group(prev, Delimiter::Parenthesis).is_some() && i > 1 && is(t.get(i - 2), "pub"));
                let new = if visible { kw.to_string() } else { format!("pub {kw}") };
                return self.swap(span, word, &new, &format!("pub {kw}"));
            }
            "cuz" => {
                if let Some(TokenTree::Literal(l)) = next {
                    self.hit(span, word, "write the message alone");
                    let (a, b) = (span.start(), l.span().start());
                    let len = if a.line == b.line { b.column - a.column } else { 3 };
                    return self.edits.push(Edit {
                        line: a.line,
                        col: a.column,
                        len,
                        text: String::new(),
                    });
                }
            }
            "rent_free" if account => return self.swap(span, word, "init", "init"),
            "golden_parachute" if account && punct(next, '=') => return self.swap(span, word, "close", "close"),
            "graduate" if account && punct(next, '=') => return self.swap(span, word, "resize", "resize"),
            "L" if !named => {
                if let Some(g) = group(next, Delimiter::Parenthesis) {
                    let args = inner(g);
                    let ours = args.is_empty() || args.iter().any(|x| text(x).is_some()) || is(args.first(), "Cope");
                    if ours {
                        self.swap(span, word, "err!", "err!(\"...\")");
                        if args.is_empty() {
                            self.edits.push(after(g.span_open(), "ErrorCode::Failed"));
                        }
                        return;
                    }
                }
            }
            // it was a function that always gave this text
            "wen_moon" if !is(prev, "fn") => {
                if let Some(g) = group(next, Delimiter::Parenthesis) {
                    self.hit(span, word, "delete it");
                    self.edits.push(over(span, "\"soon\\u{2122}\""));
                    self.edits.push(over(g.span_open(), ""));
                    self.edits.push(over(g.span_close(), ""));
                }
                return;
            }
            "Cope" if !is(prev, "enum") && !is(prev, "struct") => {
                self.swap(span, word, "ErrorCode", "ErrorCode");
                if let (true, Some(TokenTree::Ident(v))) = (punct(next, ':'), t.get(i + 3)) {
                    if let Some(f) = FIXED.iter().find(|f| v == f.0) {
                        self.edits.push(over(v.span(), f.2));
                    }
                }
                return;
            }
            _ => {}
        }
        let Some(place) = place_of(t, i) else { return };
        if place == Place::Macro {
            return self.call(t, i, word, span);
        }
        let Some((_, new, _)) = WORDS.iter().find(|(w, _, p)| *w == word && *p == place) else {
            // an untyped account of `accounts Name { }` counts in a file that is otherwise new
            if place == Place::Block && word == "accounts" {
                self.untyped(&t[i + 2]);
            }
            return;
        };
        if word == "cap_table" {
            self.untyped(&t[i + 2]);
        }
        if word == "ticker" {
            // `ticker SOL_USDC = 8 USDC / SOL;` is a price
            let price = t[i..]
                .iter()
                .take_while(|x| !punct(Some(x), ';'))
                .any(|x| punct(Some(x), '/'));
            let new = if price { "price" } else { "unit" };
            return self.swap(span, word, new, new);
        }
        let shown = if place == Place::Fn {
            format!("{new} fn")
        } else {
            new.to_string()
        };
        self.swap(span, word, new, &shown);
    }

    /// A macro call `word!(...)`.
    fn call(&mut self, t: &[TokenTree], i: usize, word: &str, span: Span) {
        if self.one_line(t, i, word, span) || self.gone(span, word) {
            return;
        }
        let Some((_, new, _)) = WORDS.iter().find(|(w, _, p)| *w == word && *p == Place::Macro) else {
            return;
        };
        let (Some(bang), Some(TokenTree::Group(g))) = (t.get(i + 1), t.get(i + 2)) else {
            return;
        };
        let args = inner(g);
        let no_message = !args.iter().any(|x| punct(Some(x), ','));
        match word {
            // the name and the `!` go, the group stays
            "were_so_back" => {
                self.swap(span, word, "Ok", new);
                self.edits.push(over(bang.span(), ""));
                if args.is_empty() {
                    self.edits.push(after(g.span_open(), "()"));
                }
            }
            "mew" | "bundled" | "bullish" => {
                self.swap(span, word, "", new);
                self.edits.push(over(bang.span(), ""));
                if word == "bullish" {
                    self.edits.push(after(g.span_close(), ".unwrap_or_default()"));
                }
                if word == "bundled" && g.delimiter() != Delimiter::Brace {
                    self.edits.push(over(g.span_open(), "{ "));
                    self.edits.push(over(g.span_close(), " }"));
                }
            }
            _ => {
                self.swap(span, word, new, &format!("{new}!"));
                match word {
                    // it failed with a fixed code of its own
                    "funds_are_safu" if no_message => {
                        self.edits.push(before(g.span_close(), ", ErrorCode::OutOfRange"));
                    }
                    "kol_promo" => {
                        self.accounts.extend(["ser".to_string(), "kol".to_string()]);
                        self.edits.push(after(g.span_open(), "caller => recipient, "));
                    }
                    "hostile_takeover" => {
                        let arrow = args
                            .windows(2)
                            .find(|w| punct(Some(&w[0]), '=') && punct(Some(&w[1]), '>'));
                        if let Some(w) = arrow {
                            self.edits.push(over(w[1].span(), ""));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Accounts with an old name and no type: `cap_table Pay { ser, }`.
    fn untyped(&mut self, table: &TokenTree) {
        let TokenTree::Group(g) = table else { return };
        let t = inner(g);
        for (i, tok) in t.iter().enumerate() {
            let TokenTree::Ident(id) = tok else { continue };
            let start = i == 0 || punct(t.get(i - 1), ',') || is(t.get(i - 1), "pub") || (is_attr(&t, i - 1));
            let end = i + 1 == t.len() || punct(t.get(i + 1), ',');
            let word = id.to_string();
            if let (true, Some((_, new))) = (start && end, ACCOUNTS.iter().find(|(w, _)| *w == word)) {
                self.hit(id.span(), &word, format!("write `{new}`, or give it a type"));
                self.accounts.insert(word);
            }
        }
    }
}

/// Every name in the file. The `payer` of `payer = someone` is a word of `#[account(...)]`, not one.
fn every_name(t: &[TokenTree], f: &mut dyn FnMut(&str, Span)) {
    for (i, tok) in t.iter().enumerate() {
        match tok {
            TokenTree::Ident(id) if id == "payer" && punct(t.get(i + 1), '=') => {}
            TokenTree::Ident(i) => f(&i.to_string(), i.span()),
            TokenTree::Group(g) => every_name(&inner(g), f),
            _ => {}
        }
    }
}

/// Whether the file has a type or a generic parameter of its own called `W`.
fn own_w(t: &[TokenTree]) -> bool {
    t.iter().enumerate().any(|(i, tok)| match tok {
        TokenTree::Ident(id) if id == "W" && i > 0 => {
            let decl = ["struct", "enum", "type", "trait"].iter().any(|k| is(t.get(i - 1), k));
            let bound = punct(t.get(i + 1), ':') && !punct(t.get(i + 2), ':');
            decl || (bound && (punct(t.get(i - 1), '<') || punct(t.get(i - 1), ',')))
        }
        TokenTree::Group(g) => own_w(&inner(g)),
        _ => false,
    })
}

fn find(t: &[TokenTree]) -> Found {
    let mut found = Found::default();
    if let [a, b, TokenTree::Group(g), ..] = t {
        let line = g.stream().to_string().replace(' ', "");
        if punct(Some(a), '#') && punct(Some(b), '!') && line == "dialect(neuralese)" {
            found.hit(a.span(), "#![dialect(neuralese)]", "delete this line");
            for s in [a.span(), b.span(), g.span()] {
                found.edits.push(over(s, ""));
            }
        }
    }
    found.walk(t, own_w(t), false);
    found
}

fn diags(hits: &[Hit]) -> Vec<Diag> {
    // one message a word: a file in the old words has hundreds
    let mut first: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (n, h) in hits.iter().enumerate() {
        first.entry(&h.word).or_insert((n, 0)).1 += 1;
    }
    let mut firsts: Vec<_> = first.into_values().collect();
    firsts.sort();
    firsts
        .into_iter()
        .map(|(n, count)| {
            let h = &hits[n];
            let at = h.span.start();
            let places = if count > 1 {
                format!(" ({count} places)")
            } else {
                String::new()
            };
            let d = Diag::error(
                format!("`{}` is an old word{places}.", h.word),
                at.line,
                at.column,
                h.word.chars().count(),
                h.say.clone(),
            )
            .with_code("SHI011");
            if h.fixed {
                d.with_help("`tock plain <file> --write` rewrites the whole file")
            } else {
                d
            }
        })
        .collect()
}

/// SHI011: every old word in a program, once each, with the word to write.
pub fn check(t: &[TokenTree]) -> Vec<Diag> {
    diags(&find(t).hits)
}

/// The same program in today's words. Names, comments, blank lines and layout stay; an untyped
/// account with an old name gets its new one, everywhere the file names it.
pub fn rewrite(src: &str) -> Result<Rewrite, String> {
    let t = tokens(src)?;
    let mut found = find(&t);
    let mut names = BTreeSet::new();
    every_name(&t, &mut |n, _| {
        names.insert(n.to_string());
    });
    let mut renamed = vec![];
    for (old, new) in ACCOUNTS.iter().filter(|(old, _)| found.accounts.contains(*old)) {
        // the new name may be taken: `caller` in a file that also has an untyped `ser`
        let mut to = new.to_string();
        while names.contains(&to) {
            to.push_str("_account");
        }
        if to != *new {
            found.edits.extend(typed(&t, old));
            continue;
        }
        every_name(&t, &mut |n, span| {
            if n == *old {
                found.edits.push(over(span, new));
            }
        });
        renamed.push((old.to_string(), new.to_string()));
    }
    let source = comments(&apply(src, found.edits))?;
    let left: Vec<Hit> = found.hits.into_iter().filter(|h| !h.fixed).collect();
    Ok(Rewrite {
        source,
        renamed,
        left: diags(&left),
    })
}

/// An untyped account that keeps its old name, because the new one is taken: spell its type out.
fn typed(t: &[TokenTree], name: &str) -> Vec<Edit> {
    let mut out = vec![];
    for (i, tok) in t.iter().enumerate() {
        let TokenTree::Group(g) = tok else { continue };
        let fields = inner(g);
        let table = i >= 2 && (is(t.get(i - 2), "cap_table") || is(t.get(i - 2), "accounts"));
        if !table {
            out.extend(typed(&fields, name));
            continue;
        }
        for (k, f) in fields.iter().enumerate() {
            let alone = k + 1 == fields.len() || punct(fields.get(k + 1), ',');
            let first = k == 0 || punct(fields.get(k - 1), ',');
            let attributed = k > 0 && is_attr(&fields, k - 1);
            if is(Some(f), name) && alone && (first || attributed) {
                let (writes, ty) = match name {
                    "kol" => (true, "SystemAccount"),
                    "ser" | "exit_liquidity" => (true, "Signer"),
                    _ => (false, "Signer"),
                };
                if writes && !attributed {
                    out.push(before(f.span(), "#[account(mut)] "));
                }
                out.push(after(f.span(), &format!(": {ty}")));
            }
        }
    }
    out
}

/// `// not financial advice` becomes `// moves money`, in line comments and doc comments alike.
fn comments(src: &str) -> Result<String, String> {
    let (old, new) = COMMENT;
    let mut quoted = vec![];
    crate::dialect::literals(&tokens(src)?, &mut quoted);
    let mut edits = vec![];
    for (n, line) in src.split('\n').enumerate() {
        let Some(slashes) = line.match_indices("//").map(|(b, _)| b).find(|b| {
            let pos = (n + 1, line[..*b].chars().count());
            !quoted.iter().any(|(s, e)| *s <= pos && pos < *e)
        }) else {
            continue;
        };
        let said = line[slashes..].to_ascii_lowercase();
        let Some(at) = said.find(old) else { continue };
        let lead = &said[..at];
        let col = line[..slashes].chars().count();
        let chars = line[slashes..slashes + at].chars().count();
        edits.push(if lead.chars().all(|c| "/!* ".contains(c)) {
            Edit {
                line: n + 1,
                col: col + chars,
                len: old.len(),
                text: new.into(),
            }
        } else {
            let mark = lead.chars().take_while(|c| "/!".contains(*c)).count();
            Edit {
                line: n + 1,
                col: col + mark,
                len: 0,
                text: format!(" {new}:"),
            }
        });
    }
    Ok(apply(src, edits))
}

/// Whether `word` is an old word: a dialect table may not bring one back.
pub fn is_old(word: &str) -> bool {
    WORDS.iter().any(|(w, ..)| *w == word)
        || FORMS.iter().any(|(w, _)| *w == word)
        || GONE.iter().any(|(w, _)| *w == word)
}
