//! The words of the language, and tables of other words for them.
//!
//! A word is a keyword only at the [`Place`] where it counts ([`WORDS`]): `program name { }`,
//! `transfer!(..)`, `#[mints]`. Anywhere else it is an ordinary name, so a field called `unit`
//! or `program` compiles as it reads.
//!
//! A dialect is data: a [`Table`] gives some keywords another word. [`canonical_with`] reads a
//! source through a table and [`to_dialect`] writes one, so a program can try new words for the
//! language without a new compiler (`transpile_with`). `lean/Dialect.lean` proves, for a model of
//! these functions, that reading back what a table wrote gives the program back.

use crate::diag::Diag;
use proc_macro2::{Delimiter, Group, Ident, TokenStream, TokenTree};

/// Where a word is read as a keyword. Anywhere else it is an ordinary name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// `program name { }`: the word, a name, then a block.
    Block,
    /// `errors { }`: the word, then a block.
    BareBlock,
    /// `unit USDC = 6;`: the word, a name, then `=`.
    Alias,
    /// `instruction fn`: the word, then `fn`.
    Fn,
    /// `transfer!(...)`: the word, then `!`.
    Macro,
    /// `#[mints]`: the only word in an attribute.
    Attr,
}

impl Place {
    pub const ALL: [Place; 6] = [
        Place::Block,
        Place::BareBlock,
        Place::Alias,
        Place::Fn,
        Place::Macro,
        Place::Attr,
    ];

    /// The name a dialect table uses for this place.
    pub fn name(self) -> &'static str {
        match self {
            Place::Block => "Block",
            Place::BareBlock => "BareBlock",
            Place::Alias => "Alias",
            Place::Fn => "Fn",
            Place::Macro => "Macro",
            Place::Attr => "Attr",
        }
    }

    pub fn from_name(name: &str) -> Option<Place> {
        Place::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// One word of a dialect: the word, the keyword the compiler reads for it, and where it counts.
pub type Word<'a> = (&'a str, &'a str, Place);

/// Every keyword of the language and where it counts. Rust's own words need no entry.
pub const WORDS: [(&str, Place); 41] = [
    ("program", Place::Block),
    ("account", Place::Block),
    ("accounts", Place::Block),
    ("event", Place::Block),
    ("rule", Place::Block),
    ("allowance", Place::Block),
    ("errors", Place::BareBlock),
    ("unit", Place::Alias),
    ("price", Place::Alias),
    ("instruction", Place::Fn),
    ("entry", Place::Fn),
    ("internal", Place::Fn),
    ("declare_id", Place::Macro),
    ("get", Place::Macro),
    ("set", Place::Macro),
    ("add", Place::Macro),
    ("transfer", Place::Macro),
    ("transfer_lamports", Place::Macro),
    ("mint", Place::Macro),
    ("burn", Place::Macro),
    ("close", Place::Macro),
    ("revoke_mint", Place::Macro),
    ("revoke_freeze", Place::Macro),
    ("lamports", Place::Macro),
    ("require", Place::Macro),
    ("require_in", Place::Macro),
    ("forbid", Place::Macro),
    ("not_before", Place::Macro),
    ("not_after", Place::Macro),
    ("fail", Place::Macro),
    ("err", Place::Macro),
    ("or_fail", Place::Macro),
    ("log", Place::Macro),
    ("bps", Place::Macro),
    ("bonding_curve", Place::Macro),
    ("compact", Place::Macro),
    ("panic_handler", Place::Macro),
    ("mints", Place::Attr),
    ("owed", Place::Attr),
    ("immutable", Place::Attr),
    ("no_logs", Place::Attr),
];

/// The comment a fn that moves money carries.
pub const MOVES_MONEY: &str = "moves money";

/// Names the compiler gives a meaning of its own: a dialect word may not be one of them.
const COMPILER_NAMES: [&str; 5] = ["resize", "public", "ctx", "Ok", "Result"];

/// Every Rust keyword (strict, reserved and weak, 2024 edition): never a dialect word.
pub const RUST_KEYWORDS: [&str; 57] = [
    "as",
    "break",
    "const",
    "continue",
    "crate",
    "else",
    "enum",
    "extern",
    "false",
    "fn",
    "for",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "self",
    "Self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "type",
    "unsafe",
    "use",
    "where",
    "while",
    "async",
    "await",
    "dyn",
    "abstract",
    "become",
    "box",
    "do",
    "final",
    "macro",
    "override",
    "priv",
    "typeof",
    "unsized",
    "virtual",
    "yield",
    "try",
    "gen",
    "union",
    "macro_rules",
    "raw",
    "safe",
    "_",
];

/// A dialect as data: its words, each with the keyword the compiler reads and where it counts.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Table {
    pub words: Vec<(String, String, Place)>,
}

/// The JSON a table is kept in: strings, arrays and objects, nothing else.
enum Json {
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

fn json_value(s: &[u8], at: &mut usize) -> Result<Json, String> {
    let skip = |at: &mut usize| {
        while *at < s.len() && s[*at].is_ascii_whitespace() {
            *at += 1;
        }
    };
    skip(at);
    let open = *s.get(*at).ok_or("the table ends early")?;
    *at += 1;
    match open {
        b'"' => {
            let mut out = vec![];
            loop {
                match *s.get(*at).ok_or("a string never ends")? {
                    b'"' => break,
                    b'\\' => {
                        *at += 1;
                        out.push(*s.get(*at).ok_or("a string never ends")?);
                    }
                    c => out.push(c),
                }
                *at += 1;
            }
            *at += 1;
            String::from_utf8(out).map(Json::Str).map_err(|e| e.to_string())
        }
        b'[' | b'{' => {
            let close = if open == b'[' { b']' } else { b'}' };
            let (mut items, mut fields) = (vec![], vec![]);
            skip(at);
            if s.get(*at) == Some(&close) {
                *at += 1;
            } else {
                loop {
                    if open == b'{' {
                        let Json::Str(key) = json_value(s, at)? else {
                            return Err("an object key is not a string".into());
                        };
                        skip(at);
                        if s.get(*at) != Some(&b':') {
                            return Err("a key without a value".into());
                        }
                        *at += 1;
                        fields.push((key, json_value(s, at)?));
                    } else {
                        items.push(json_value(s, at)?);
                    }
                    skip(at);
                    match s.get(*at) {
                        Some(b',') => *at += 1,
                        Some(c) if *c == close => {
                            *at += 1;
                            break;
                        }
                        _ => return Err("expected `,` or the end of a list".into()),
                    }
                }
            }
            Ok(if open == b'[' {
                Json::Arr(items)
            } else {
                Json::Obj(fields)
            })
        }
        _ => Err("a table holds only strings, lists and objects".into()),
    }
}

fn is_ident_word(w: &str) -> bool {
    let mut c = w.chars();
    matches!(c.next(), Some(f) if f.is_ascii_alphabetic() || f == '_')
        && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
        && w != "_"
}

impl Table {
    /// Read `{"words": [["word", "keyword", "Place"], ...]}`.
    pub fn parse(json: &str) -> Result<Table, String> {
        let s = json.as_bytes();
        let mut at = 0;
        let Json::Obj(fields) = json_value(s, &mut at)? else {
            return Err("a table is an object".into());
        };
        if s[at..].iter().any(|c| !c.is_ascii_whitespace()) {
            return Err("text after the table".into());
        }
        let mut table = Table::default();
        for (key, value) in fields {
            match (key.as_str(), value) {
                ("words", Json::Arr(rows)) => {
                    for row in rows {
                        let Json::Arr(cells) = row else {
                            return Err("a word is a list of three strings".into());
                        };
                        let [Json::Str(w), Json::Str(slang), Json::Str(place)] = cells.as_slice() else {
                            return Err("a word is a list of three strings".into());
                        };
                        let place = Place::from_name(place).ok_or_else(|| format!("no place `{place}`"))?;
                        table.words.push((w.clone(), slang.clone(), place));
                    }
                }
                (k, _) => return Err(format!("`{k}` is not part of a table")),
            }
        }
        Ok(table)
    }

    /// The table as JSON, one word to a line, in the form [`Table::parse`] reads.
    pub fn json(&self) -> String {
        let q = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
        let words: Vec<String> = self
            .words
            .iter()
            .map(|(w, s, p)| format!("    [{}, {}, {}]", q(w), q(s), q(p.name())))
            .collect();
        format!("{{\n  \"words\": [\n{}\n  ]\n}}\n", words.join(",\n"))
    }

    pub fn word_refs(&self) -> Vec<Word<'_>> {
        self.words
            .iter()
            .map(|(w, s, p)| (w.as_str(), s.as_str(), *p))
            .collect()
    }

    /// The conditions on the table alone. Every word is a Rust identifier, not a Rust keyword, not
    /// an old word and not a name the compiler already gives a meaning; no two entries share a word
    /// (the map is injective) and no keyword has two words at one place (it is a map); each word
    /// renames a keyword at the place where it counts; a word is no other entry's keyword.
    pub fn check(&self) -> Result<(), String> {
        for (n, (w, keyword, place)) in self.words.iter().enumerate() {
            if !is_ident_word(w) {
                return Err(format!("`{w}` is not a Rust identifier"));
            }
            if RUST_KEYWORDS.contains(&w.as_str()) {
                return Err(format!("`{w}` is a Rust keyword"));
            }
            if COMPILER_NAMES.contains(&w.as_str()) || crate::old::is_old(w) {
                return Err(format!("`{w}` already means something to the compiler"));
            }
            if !WORDS.contains(&(keyword.as_str(), *place)) {
                return Err(format!("`{keyword}` is not a keyword at {}", place.name()));
            }
            if WORDS.iter().any(|(k, at)| k == w && !(k == keyword && at == place)) {
                return Err(format!("`{w}` is another keyword's word"));
            }
            for (m, (w2, keyword2, place2)) in self.words.iter().enumerate().take(n) {
                if w2 == w {
                    return Err(format!("`{w}` is used twice (entries {m} and {n})"));
                }
                if keyword2 == keyword && place2 == place {
                    return Err(format!("`{keyword}` has two words at {}", place.name()));
                }
            }
        }
        Ok(())
    }

    /// The conditions on a program, the hypothesis of the theorem in
    /// `lean/Dialect.lean` that writing it in this dialect and reading it back gives it back
    /// token for token: at every place where a keyword counts, a word the table has no word for
    /// is not one of the table's words there. And, stronger, a new word is no identifier
    /// anywhere in the program.
    pub fn check_program(&self, src: &str) -> Result<(), String> {
        fn walk(t: &[TokenTree], words: &[Word], all: &mut Vec<String>) -> Result<(), String> {
            let at = |w: &str, place: Place| -> Result<(), String> {
                let written = words.iter().any(|(_, s, p)| *s == w && *p == place);
                match words.iter().find(|(x, _, p)| *x == w && *p == place) {
                    Some((x, s, _)) if !written => Err(format!(
                        "`{x}` is already a keyword here and would be read as `{s}` ({})",
                        place.name()
                    )),
                    _ => Ok(()),
                }
            };
            for (i, tok) in t.iter().enumerate() {
                match tok {
                    TokenTree::Ident(id) => {
                        let w = id.to_string();
                        if let Some(place) = place_of(t, i) {
                            at(&w, place)?;
                        }
                        all.push(w);
                    }
                    TokenTree::Group(g) => {
                        let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                        match (is_attr(t, i), inner.as_slice()) {
                            (true, [TokenTree::Ident(id)]) => {
                                at(&id.to_string(), Place::Attr)?;
                                all.push(id.to_string());
                            }
                            _ => walk(&inner, words, all)?,
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        }
        let toks = tokens(src)?;
        let words = self.word_refs();
        let mut all = vec![];
        walk(&toks, &words, &mut all)?;
        match self.words.iter().find(|(w, k, _)| w != k && all.contains(w)) {
            Some((w, _, _)) => Err(format!("`{w}` is already an identifier in this program")),
            None => Ok(()),
        }
    }
}

/// A source as the compiler reads it: tokens, with every old word refused (SHI011).
pub(crate) fn read(src: &str) -> Result<Vec<TokenTree>, Vec<Diag>> {
    let ts: TokenStream = src.parse().map_err(|e: proc_macro2::LexError| {
        let at = e.span().start();
        vec![Diag::error(
            "this is not a program: a bracket or a quote never closes.",
            at.line,
            at.column,
            1,
            "near here",
        )]
    })?;
    let t: Vec<TokenTree> = ts.into_iter().collect();
    let old = crate::old::check(&t);
    if old.is_empty() {
        Ok(one_name(&t))
    } else {
        Err(old)
    }
}

/// `r#loan` and `loan` are one name to Rust, so to every check too: `r#` comes off here, before any of them reads the
/// program. It stays on Rust's own words, which are no name without it, and where the word without it would be a keyword
/// of the language.
fn one_name(t: &[TokenTree]) -> Vec<TokenTree> {
    let mut out = Vec::with_capacity(t.len());
    for (i, tok) in t.iter().enumerate() {
        out.push(match tok {
            TokenTree::Ident(id) => {
                let raw = id.to_string();
                let keyword = |w: &str| {
                    let of_rust = RUST_KEYWORDS.contains(&w);
                    of_rust || place_of(t, i).is_some_and(|p| WORDS.iter().any(|(k, at)| *k == w && *at == p))
                };
                match raw.strip_prefix("r#").filter(|w| !keyword(w)) {
                    Some(w) => TokenTree::Ident(Ident::new(w, id.span())),
                    None => tok.clone(),
                }
            }
            TokenTree::Group(g) => {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                let mut same = Group::new(g.delimiter(), one_name(&inner).into_iter().collect());
                same.set_span(g.span());
                TokenTree::Group(same)
            }
            _ => tok.clone(),
        });
    }
    out
}

pub(crate) fn punct(x: Option<&TokenTree>, c: char) -> bool {
    matches!(x, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

/// `a.word` or `a::word`: a field, a method or a path, never a keyword.
pub(crate) fn after_path(t: &[TokenTree], i: usize) -> bool {
    i > 0 && (punct(t.get(i - 1), '.') || (i > 1 && punct(t.get(i - 1), ':') && punct(t.get(i - 2), ':')))
}

pub(crate) fn place_of(t: &[TokenTree], i: usize) -> Option<Place> {
    let next = t.get(i + 1);
    let after = t.get(i + 2);
    let ident = |x: Option<&TokenTree>| matches!(x, Some(TokenTree::Ident(_)));
    let block = |x: Option<&TokenTree>| matches!(x, Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace);
    if after_path(t, i) {
        return None;
    }
    // `get!(..)` is a macro call; `get != x` is a comparison
    if punct(next, '!') && matches!(after, Some(TokenTree::Group(_))) {
        return Some(Place::Macro);
    }
    if matches!(next, Some(TokenTree::Ident(n)) if n == "fn") {
        return Some(Place::Fn);
    }
    let starts = match i.checked_sub(1).and_then(|j| t.get(j)) {
        None => true,
        Some(TokenTree::Punct(p)) => p.as_char() == ';',
        Some(TokenTree::Group(g)) => matches!(g.delimiter(), Delimiter::Brace | Delimiter::Bracket),
        Some(_) => false,
    };
    if block(next) && starts {
        return Some(Place::BareBlock);
    }
    if ident(next) && block(after) {
        return Some(Place::Block);
    }
    if ident(next) && punct(after, '=') {
        return Some(Place::Alias);
    }
    None
}

/// The keyword the compiler reads for the dialect word at `t[i]`, if it is one there.
fn rename<'a>(t: &[TokenTree], i: usize, words: &[Word<'a>]) -> Option<&'a str> {
    match &t[i] {
        TokenTree::Ident(id) => place_of(t, i).and_then(|p| keyword_for(words, &id.to_string(), p)),
        _ => None,
    }
}

pub(crate) fn is_attr(t: &[TokenTree], i: usize) -> bool {
    matches!(&t[i], TokenTree::Group(g) if g.delimiter() == Delimiter::Bracket) && i > 0 && punct(t.get(i - 1), '#')
}

fn keyword_for<'a>(words: &[Word<'a>], word: &str, place: Place) -> Option<&'a str> {
    words
        .iter()
        .find(|(p, _, w)| *p == word && *w == place)
        .map(|(_, s, _)| *s)
}

/// Read a dialect table: each of its words at a place where it counts becomes its keyword, keeping
/// its span. Everything else passes through unchanged.
pub fn canonical_with(ts: TokenStream, words: &[Word]) -> TokenStream {
    let t: Vec<TokenTree> = ts.into_iter().collect();
    let mut out = Vec::with_capacity(t.len());
    for (i, tok) in t.iter().enumerate() {
        match tok {
            TokenTree::Ident(id) => out.push(match rename(&t, i, words) {
                Some(s) => TokenTree::Ident(Ident::new(s, id.span())),
                None => tok.clone(),
            }),
            TokenTree::Group(g) => {
                let attr = is_attr(&t, i);
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                let stream = match (attr, inner.as_slice()) {
                    (true, [TokenTree::Ident(id)]) => match keyword_for(words, &id.to_string(), Place::Attr) {
                        Some(s) => TokenStream::from(TokenTree::Ident(Ident::new(s, id.span()))),
                        None => g.stream(),
                    },
                    _ => canonical_with(g.stream(), words),
                };
                let mut ng = Group::new(g.delimiter(), stream);
                ng.set_span(g.span());
                out.push(TokenTree::Group(ng));
            }
            _ => out.push(tok.clone()),
        }
    }
    out.into_iter().collect()
}

/// One replacement in the source text: line (1-based), column (in chars), how many chars, and the new text.
pub(crate) struct Edit {
    pub(crate) line: usize,
    pub(crate) col: usize,
    pub(crate) len: usize,
    pub(crate) text: String,
}

/// An edit at every keyword the table has another word for.
fn word_edits(t: &[TokenTree], words: &[Word], out: &mut Vec<Edit>) {
    let mut put = |id: &Ident, place: Place| {
        let keyword = id.to_string();
        if let Some((w, ..)) = words.iter().find(|(_, k, p)| *k == keyword && *p == place) {
            let s = id.span().start();
            out.push(Edit {
                line: s.line,
                col: s.column,
                len: keyword.chars().count(),
                text: w.to_string(),
            });
        }
    };
    let mut groups = vec![];
    for (i, tok) in t.iter().enumerate() {
        match tok {
            TokenTree::Ident(id) => {
                if let Some(place) = place_of(t, i) {
                    put(id, place);
                }
            }
            TokenTree::Group(g) => {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                match (is_attr(t, i), inner.as_slice()) {
                    (true, [TokenTree::Ident(id)]) => put(id, Place::Attr),
                    _ => groups.push(inner),
                }
            }
            _ => {}
        }
    }
    for g in groups {
        word_edits(&g, words, out);
    }
}

/// A place in the source: line (1-based) and column (in chars).
pub(crate) type Pos = (usize, usize);

/// Where every literal is, as (line, column) start and end. A doc comment is not one here: its
/// text is a comment to the person reading it.
pub(crate) fn literals(t: &[TokenTree], out: &mut Vec<(Pos, Pos)>) {
    let at = |s: proc_macro2::Span| ((s.start().line, s.start().column), (s.end().line, s.end().column));
    for (i, tok) in t.iter().enumerate() {
        match tok {
            TokenTree::Literal(l) => out.push(at(l.span())),
            TokenTree::Group(g) if !is_attr(t, i) => literals(&g.stream().into_iter().collect::<Vec<_>>(), out),
            _ => {}
        }
    }
}

pub(crate) fn apply(src: &str, mut edits: Vec<Edit>) -> String {
    let mut lines: Vec<String> = src.split('\n').map(str::to_string).collect();
    // from the end, so no edit moves another; an insertion lands before what replaces its place
    edits.sort_by_key(|e| std::cmp::Reverse((e.line, e.col, e.len.min(1))));
    for e in edits {
        let Some(line) = lines.get_mut(e.line - 1) else {
            continue;
        };
        let at = |c: usize| line.char_indices().nth(c).map(|(b, _)| b).unwrap_or(line.len());
        let (from, to) = (at(e.col), at(e.col + e.len));
        line.replace_range(from..to, &e.text);
    }
    lines.join("\n")
}

pub(crate) fn tokens(src: &str) -> Result<Vec<TokenTree>, String> {
    let ts: TokenStream = src.parse().map_err(|e: proc_macro2::LexError| e.to_string())?;
    Ok(ts.into_iter().collect())
}

/// Rewrite a source in the dialect `table` describes: each keyword becomes the table's word for
/// it, or stays when the table has none.
pub fn to_dialect(src: &str, table: &Table) -> Result<String, String> {
    let mut edits = vec![];
    word_edits(&tokens(src)?, &table.word_refs(), &mut edits);
    Ok(apply(src, edits))
}

/// How wide to underline a message at `line:col` of `src`. The checks know the keywords' lengths;
/// where the source has a table's word instead, that word's length counts.
pub fn width_in(src: &str, line: usize, col: usize, width: usize, words: &[Word]) -> usize {
    let Some(text) = line.checked_sub(1).and_then(|l| src.split('\n').nth(l)) else {
        return width;
    };
    let word: String = text
        .chars()
        .skip(col)
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    match words.iter().find(|(p, _, _)| *p == word) {
        Some((p, s, _)) if width == s.len() => p.len(),
        Some((p, s, _)) if width == s.len() + 1 => p.len() + 1,
        _ => width,
    }
}
