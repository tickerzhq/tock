//! The tock transpiler: `.tock` source in, Anchor Rust out.
//!
//! It works on tokens (proc-macro2 with real line/column spans), expands the
//! language's own words into Anchor, then parses the result with `syn` and prints it with
//! `prettyplease`. The output is ordinary Rust that `anchor build` compiles.

use crate::diag::Diag;
use crate::guard;
use crate::sourcemap::{self, Chunk, SourceMap, Tok};
use crate::types::{self, Holds, Types};
use crate::{attrs, body, limits, names, shift, statics, unread, worlds};
use proc_macro2::{Delimiter, Group, Spacing, Span, TokenStream, TokenTree};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Error codes 0x1 to 0x6 are fixed, in this order, forever.
pub const FIXED_ERRORS: [(&str, &str); 6] = [
    ("Failed", "failed"),
    ("Forbidden", "forbidden"),
    ("OutOfRange", "out of range"),
    ("TooEarly", "too early"),
    ("Unauthorized", "unauthorized"),
    ("InsufficientLamports", "not enough lamports"),
];

/// Macros that move lamports or tokens. A fn that uses one must say `// moves money`.
const MOVES_MONEY: [&str; 5] = ["transfer_lamports", "transfer", "mint", "close", "burn"];

/// Macros that read or write `ctx.accounts`, so they only work inside an instruction.
const NEEDS_CTX: [&str; 12] = [
    "transfer",
    "get",
    "set",
    "add",
    "lamports",
    "transfer_lamports",
    "mint",
    "burn",
    "revoke_mint",
    "revoke_freeze",
    "close",
    "not_before",
];

/// Accounts that need no type, by name: their default attributes and their type.
const UNTYPED: [(&str, &str, &str); 7] = [
    ("caller", "#[account(mut)]", "Signer<'info>"),
    ("payer", "#[account(mut)]", "Signer<'info>"),
    ("admin", "", "Signer<'info>"),
    ("signer", "", "Signer<'info>"),
    ("recipient", "#[account(mut)]", "SystemAccount<'info>"),
    ("system_program", "", "Program<'info, System>"),
    ("token_program", "", "Program<'info, anchor_spl::token::Token>"),
];

/// Account types that need Anchor's `'info` lifetime injected.
const INFO_TYPES: [&str; 10] = [
    "Signer",
    "Account",
    "Program",
    "SystemAccount",
    "UncheckedAccount",
    "AccountInfo",
    "Sysvar",
    "Interface",
    "InterfaceAccount",
    "AccountLoader",
];

#[derive(Clone, Debug)]
pub struct Options {
    /// Drop every `msg!` and text `log!` (what `--fastest` does). Logs cost compute.
    pub strip_logs: bool,
    /// Shown in the generated header, e.g. `lib.tock`.
    pub source_name: String,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            strip_logs: false,
            source_name: "lib.tock".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Output {
    /// The generated Anchor Rust.
    pub rust: String,
    /// Warnings (errors make `transpile` return `Err`).
    pub diags: Vec<Diag>,
    /// The name of the `program`, if there is one.
    pub program: Option<String>,
    /// Whether the source has any `#[test]`.
    pub has_tests: bool,
    /// Every fn and its length in lines.
    pub fns: Vec<(String, usize)>,
    /// Generated line and column back to the `.tock`, for rustc and anchor errors.
    pub map: SourceMap,
}

pub fn transpile(src: &str, opts: &Options) -> Result<Output, Vec<Diag>> {
    deep(|| compile(src, opts, None))
}

/// [`transpile`] with a dialect table read first: each word of `words` at a place where it
/// counts becomes its keyword. For trying other words without another compiler.
pub fn transpile_with(src: &str, opts: &Options, words: &[crate::dialect::Word]) -> Result<Output, Vec<Diag>> {
    deep(|| compile(src, opts, Some(words)))
}

/// How much room the compiler has for calls inside calls. It reads so many deep and refuses what goes deeper, and this
/// is several times what that takes, so the program it is given can't make it run out.
#[cfg(not(target_arch = "wasm32"))]
const STACK: usize = 16 << 20;

/// `f` with room of its own, whatever the thread that asked has left. A page has no threads.
fn deep<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    #[cfg(target_arch = "wasm32")]
    return f();
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::scope(|s| {
        let run = std::thread::Builder::new().stack_size(STACK).spawn_scoped(s, f);
        let run = run.expect("a thread for the compiler");
        run.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
    })
}

fn compile(src: &str, opts: &Options, words: Option<&[crate::dialect::Word]>) -> Result<Output, Vec<Diag>> {
    let mut toks = crate::dialect::read(src)?;
    if let Some(w) = words {
        toks = crate::dialect::canonical_with(toks.into_iter().collect(), w)
            .into_iter()
            .collect();
    }
    let mut cx = Cx::new(src, opts);
    cx.anchor = toks.first().map(|t| t.span());
    let out = cx.run(&toks);
    for d in cx.diags.iter_mut() {
        d.width = crate::dialect::width_in(src, d.line, d.col, d.width, words.unwrap_or(&[]));
    }
    let has_errors = cx.diags.iter().any(|d| d.is_error());
    match out {
        Some(rust) if !has_errors => {
            let map = SourceMap::build(&rust, cx.program.as_deref(), &cx.chunks);
            Ok(Output {
                rust,
                diags: cx.diags,
                program: cx.program,
                has_tests: src.contains("#[test]"),
                fns: cx.fn_lengths,
                map,
            })
        }
        _ => Err(cx.diags),
    }
}

// ---------------------------------------------------------------------------
// token helpers

fn is_ident(t: Option<&TokenTree>, s: &str) -> bool {
    matches!(t, Some(TokenTree::Ident(i)) if i == s)
}

fn is_punct(t: Option<&TokenTree>, c: char) -> bool {
    matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn group_of(t: Option<&TokenTree>, d: Delimiter) -> Option<&Group> {
    match t {
        Some(TokenTree::Group(g)) if g.delimiter() == d => Some(g),
        _ => None,
    }
}

fn ident_str(t: Option<&TokenTree>) -> Option<String> {
    match t {
        Some(TokenTree::Ident(i)) => Some(i.to_string()),
        _ => None,
    }
}

fn loc(span: Span) -> (usize, usize) {
    let s = span.start();
    (s.line, s.column)
}

fn toks_of(s: &str) -> Vec<TokenTree> {
    s.parse::<TokenStream>()
        // the template is built from the user's program, so it stays out of the message
        .unwrap_or_else(|e| panic!("tock bug: a generated template does not tokenize: {e}"))
        .into_iter()
        .collect()
}

fn to_s(t: &[TokenTree]) -> String {
    t.iter().cloned().collect::<TokenStream>().to_string()
}

fn inner(g: &Group) -> Vec<TokenTree> {
    g.stream().into_iter().collect()
}

/// Split on top-level commas. Groups are already nested, so only bare commas count.
fn split_commas(t: &[TokenTree]) -> Vec<Vec<TokenTree>> {
    let mut out = vec![];
    let mut cur = vec![];
    for tt in t {
        if is_punct(Some(tt), ',') {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(tt.clone());
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Split struct fields on commas that are not inside `<...>` (types only, so `<` is never a comparison).
fn split_fields(t: &[TokenTree]) -> Vec<Vec<TokenTree>> {
    let mut out = vec![];
    let mut cur = vec![];
    let mut depth = 0i32;
    for (i, tt) in t.iter().enumerate() {
        if let TokenTree::Punct(p) = tt {
            match p.as_char() {
                '<' => depth += 1,
                '>' if !(i > 0 && is_punct(t.get(i - 1), '-')) => depth -= 1,
                ',' if depth == 0 => {
                    out.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
        }
        cur.push(tt.clone());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `a => b` into `(a, b)`.
fn split_arrow(t: &[TokenTree]) -> Option<(Vec<TokenTree>, Vec<TokenTree>)> {
    for i in 0..t.len().saturating_sub(1) {
        if let (TokenTree::Punct(a), TokenTree::Punct(b)) = (&t[i], &t[i + 1]) {
            if a.as_char() == '=' && a.spacing() == Spacing::Joint && b.as_char() == '>' {
                return Some((t[..i].to_vec(), t[i + 2..].to_vec()));
            }
        }
    }
    None
}

fn string_lit(t: &[TokenTree]) -> Option<String> {
    let [t] = t else { return None };
    match t {
        TokenTree::Literal(l) => syn::parse_str::<syn::LitStr>(&l.to_string()).ok().map(|s| s.value()),
        _ => None,
    }
}

fn pascal(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(8)
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase(),
                None => String::new(),
            }
        })
        .collect()
}

fn snake_to_pascal(s: &str) -> String {
    s.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_ascii_uppercase().to_string()).unwrap_or_default() + c.as_str()
        })
        .collect()
}

fn any_ident(t: &[TokenTree], pred: &dyn Fn(&str) -> bool) -> Option<Span> {
    for tt in t {
        match tt {
            TokenTree::Ident(i) if pred(&i.to_string()) => return Some(i.span()),
            TokenTree::Group(g) => {
                if let Some(s) = any_ident(&inner(g), pred) {
                    return Some(s);
                }
            }
            _ => {}
        }
    }
    None
}

// ---------------------------------------------------------------------------
// items

#[derive(Clone, Debug)]
struct RawItem {
    attrs: Vec<Vec<TokenTree>>, // each is `#` + `[...]`
    body: Vec<TokenTree>,
}

impl RawItem {
    fn has_attr(&self, name: &str) -> bool {
        self.attrs.iter().any(|a| match a.get(1) {
            Some(TokenTree::Group(g)) => {
                let t = inner(g);
                t.len() == 1 && is_ident(t.first(), name)
            }
            _ => false,
        })
    }

    /// Attributes minus tock's own (`immutable`, `no_logs`, `mints`).
    fn rust_attrs(&self) -> Vec<TokenTree> {
        let mut out = vec![];
        for a in &self.attrs {
            if let Some(TokenTree::Group(g)) = a.get(1) {
                let t = inner(g);
                if t.len() == 1 && ["immutable", "no_logs", "mints"].iter().any(|w| is_ident(t.first(), w)) {
                    continue;
                }
            }
            out.extend(a.iter().cloned());
        }
        out
    }

    fn first_span(&self) -> Span {
        self.attrs
            .first()
            .and_then(|a| a.first())
            .or(self.body.first())
            .map(|t| t.span())
            .unwrap_or_else(Span::call_site)
    }

    /// Body tokens after `pub` / `pub(...)`.
    fn after_vis(&self) -> &[TokenTree] {
        let b = &self.body[..];
        if is_ident(b.first(), "pub") {
            if group_of(b.get(1), Delimiter::Parenthesis).is_some() {
                &b[2..]
            } else {
                &b[1..]
            }
        } else {
            b
        }
    }

    /// `#[derive(Accounts)] struct Name<'info> { }` is `accounts Name { }`, and is read as one.
    fn anchor_accounts(&mut self) {
        let is_struct = is_ident(self.after_vis().first(), "struct");
        let derives = |a: &[TokenTree]| match group_of(a.get(1), Delimiter::Bracket).map(inner) {
            Some(t) if is_ident(t.first(), "derive") => group_of(t.get(1), Delimiter::Parenthesis).map(inner),
            _ => None,
        };
        let at = (self.attrs.iter())
            .position(|a| derives(a).is_some_and(|t| t.iter().any(|t| is_ident(Some(t), "Accounts"))));
        let (true, Some(at)) = (is_struct, at) else { return };
        let b = self.after_vis().to_vec();
        // `<'info>` is the only thing `accounts` has no place for
        let end = match (
            is_punct(b.get(2), '<'),
            is_ident(b.get(4), "info"),
            is_punct(b.get(5), '>'),
        ) {
            (true, true, true) => 6,
            (false, ..) => 2,
            _ => return,
        };
        let (Some(name), Some(TokenTree::Group(g))) = (b.get(1), b.get(end)) else {
            return;
        };
        if g.delimiter() != Delimiter::Brace {
            return;
        }
        let others: Vec<Vec<TokenTree>> = split_commas(&derives(&self.attrs[at]).unwrap_or_default())
            .into_iter()
            .filter(|d| !is_ident(d.last(), "Accounts"))
            .collect();
        if others.is_empty() {
            self.attrs.remove(at);
        } else {
            let list: Vec<String> = others.iter().map(|d| to_s(d)).collect();
            self.attrs[at] = toks_of(&format!("#[derive({})]", list.join(", ")));
        }
        let kw = proc_macro2::Ident::new("accounts", b[0].span());
        self.body = vec![TokenTree::Ident(kw), name.clone(), TokenTree::Group(g.clone())];
    }

    /// The word an item starts with; `name!` for a macro call, nothing for a path.
    fn keyword(&self) -> String {
        let b = self.after_vis();
        let word = ident_str(b.first()).unwrap_or_default();
        if is_punct(b.get(1), '!') {
            word + "!"
        } else if is_punct(b.get(1), ':') {
            String::new()
        } else {
            word
        }
    }
}

/// Split a token list into items (attributes + body).
fn split_items(t: &[TokenTree]) -> Vec<RawItem> {
    let mut items = vec![];
    let mut i = 0;
    while i < t.len() {
        let mut attrs = vec![];
        // outer attributes (and doc comments, which arrive as #[doc = ...])
        while is_punct(t.get(i), '#') && group_of(t.get(i + 1), Delimiter::Bracket).is_some() {
            attrs.push(vec![t[i].clone(), t[i + 1].clone()]);
            i += 2;
        }
        // inner attribute #![...]
        if attrs.is_empty()
            && is_punct(t.get(i), '#')
            && is_punct(t.get(i + 1), '!')
            && group_of(t.get(i + 2), Delimiter::Bracket).is_some()
        {
            items.push(RawItem {
                attrs: vec![],
                body: t[i..i + 3].to_vec(),
            });
            i += 3;
            continue;
        }
        if i >= t.len() {
            if !attrs.is_empty() {
                items.push(RawItem { attrs, body: vec![] });
            }
            break;
        }
        let start = i;
        let mut j = i;
        // skip visibility
        if is_ident(t.get(j), "pub") {
            j += 1;
            if group_of(t.get(j), Delimiter::Parenthesis).is_some() {
                j += 1;
            }
        }
        let kw = ident_str(t.get(j)).unwrap_or_default();
        let until_semi = matches!(kw.as_str(), "use" | "const" | "static" | "type" | "extern")
            || (matches!(kw.as_str(), "unit" | "price") && ident_str(t.get(j + 1)).is_some());
        let mut end = j;
        loop {
            if end >= t.len() {
                break;
            }
            let tt = &t[end];
            end += 1;
            if is_punct(Some(tt), ';') {
                break;
            }
            if !until_semi && group_of(Some(tt), Delimiter::Brace).is_some() {
                // `foo! { }` style macro items may be followed by `;`
                if is_punct(t.get(end), ';') {
                    end += 1;
                }
                break;
            }
        }
        items.push(RawItem {
            attrs,
            body: t[start..end].to_vec(),
        });
        i = end;
    }
    items
}

/// Every item as one token list (attributes included).
pub(crate) fn top_items(t: &[TokenTree]) -> Vec<Vec<TokenTree>> {
    split_items(t)
        .into_iter()
        .map(|it| it.attrs.into_iter().flatten().chain(it.body).collect())
        .collect()
}

/// (keyword, name) of an item: ("struct", "Feed"), ("fn", "print"), ("macro", "declare_id").
/// The source map uses it to find a generated item in the printed output.
pub(crate) fn item_key(t: &[TokenTree]) -> (String, String) {
    let mut i = 0;
    while is_punct(t.get(i), '#') {
        let j = if is_punct(t.get(i + 1), '!') { i + 2 } else { i + 1 };
        if group_of(t.get(j), Delimiter::Bracket).is_none() {
            break;
        }
        i = j + 1;
    }
    if is_ident(t.get(i), "pub") {
        i += 1;
        if group_of(t.get(i), Delimiter::Parenthesis).is_some() {
            i += 1;
        }
    }
    while ["unsafe", "async", "default", "extern", "auto"]
        .iter()
        .any(|q| is_ident(t.get(i), q))
        || matches!(t.get(i), Some(TokenTree::Literal(_)))
    {
        i += 1;
    }
    if is_ident(t.get(i), "const") && is_ident(t.get(i + 1), "fn") {
        i += 1;
    }
    let kw = ident_str(t.get(i)).unwrap_or_default();
    if is_punct(t.get(i + 1), '!') {
        return ("macro".into(), kw);
    }
    if kw == "impl" {
        let names: Vec<String> = t[i + 1..]
            .iter()
            .take_while(|x| group_of(Some(x), Delimiter::Brace).is_none())
            .filter_map(|x| ident_str(Some(x)))
            .collect();
        return (kw, names.join(" "));
    }
    (kw, ident_str(t.get(i + 1)).unwrap_or_default())
}

// ---------------------------------------------------------------------------
// the transpiler

struct FnCx {
    /// The `accounts` an instruction runs with; empty outside instructions.
    table: String,
    instruction: bool,
    strip_logs: bool,
    moves_money: bool,
}

/// The `accounts` a context is of: `Withdraw` for `Context<'_, '_, '_, 'info, Withdraw<'info>>`.
fn list_of(ctx: &[TokenTree], types: &Types) -> Option<String> {
    types::names(&types.real(ctx, &[]).ty).pop().filter(|n| n != "Context")
}

/// An `instruction` or `entry fn` as a tree, or nothing when it doesn't parse: `gen_instruction` and
/// rustc say what is wrong with it.
fn instruction_body(b: &[TokenTree], kw: &str, types: &Types) -> Option<body::Func> {
    debug_assert!(is_ident(b.first(), kw));
    let name = ident_str(b.get(2)).filter(|_| is_ident(b.get(1), "fn"))?;
    let params = b.iter().find_map(|t| group_of(Some(t), Delimiter::Parenthesis))?;
    let block = group_of(b.last(), Delimiter::Brace)?;
    let list = split_fields(&inner(params));
    let ctx = list.first()?;
    let table = match ctx.get(2..) {
        None | Some([]) => snake_to_pascal(&name),
        Some(ty) => list_of(ty, types)?,
    };
    let typed = |p: &Vec<TokenTree>| match syn::parse2(p.iter().cloned().collect()) {
        Ok(syn::FnArg::Typed(t)) => Some((*t.pat, *t.ty)),
        _ => None,
    };
    Some(body::Func {
        name,
        table: Some(table),
        self_ty: None,
        home: body::Home::default(),
        params: list[1..].iter().filter_map(typed).collect(),
        generics: vec![],
        bounds: vec![],
        on: vec![],
        output: None,
        block: body::block(block)?,
        instruction: true,
        kept: false,
        given: None,
    })
}

struct Cx<'a> {
    src: &'a str,
    opts: &'a Options,
    diags: Vec<Diag>,
    errors: Vec<(String, String)>,
    msg_to_variant: HashMap<String, String>,
    helpers: BTreeSet<&'static str>,
    immutable: HashSet<String>,
    /// `accounts` name -> does it write anything
    account_sets: HashMap<String, bool>,
    /// account name -> its `Pubkey` fields, the keys that can own it
    data_keys: HashMap<String, Vec<String>>,
    /// account name -> field name -> the field's type, when it is one name (`USDC`, `u64`)
    data_fields: HashMap<String, HashMap<String, String>>,
    /// `unit USDC = 6;`: money units and their decimals (SHI002)
    units: HashMap<String, u8>,
    /// price -> (quote, base): `price SOL_USDC = 8 USDC / SOL;`
    prices: HashMap<String, (String, String)>,
    /// (account, field) marked `#[owed]`: money the program is owed, not money it holds
    owed: HashSet<(String, String)>,
    /// every account of every `accounts`, for the checks that guard money (src/guard.rs)
    tables: Vec<guard::Table>,
    /// What each name for a type stands for
    types: Types,
    /// The names of every `accounts`
    lists: HashSet<String>,
    uses_bps: bool,
    declares_bps: bool,
    /// `type` aliases, inlined into accounts so `#[derive(InitSpace)]` can size them
    aliases: HashMap<String, Vec<TokenTree>>,
    program: Option<String>,
    fn_lengths: Vec<(String, usize)>,
    /// hint tokens per generated item, for the source map
    chunks: Vec<Chunk>,
    /// any span from the `.tock`, to tell its tokens from template tokens
    anchor: Option<Span>,
}

impl<'a> Cx<'a> {
    fn new(src: &'a str, opts: &'a Options) -> Self {
        let mut cx = Cx {
            src,
            opts,
            diags: vec![],
            errors: vec![],
            msg_to_variant: HashMap::new(),
            helpers: BTreeSet::new(),
            immutable: HashSet::new(),
            account_sets: HashMap::new(),
            data_keys: HashMap::new(),
            data_fields: HashMap::new(),
            units: HashMap::new(),
            prices: HashMap::new(),
            owed: HashSet::new(),
            tables: vec![],
            types: Types::default(),
            lists: HashSet::new(),
            uses_bps: false,
            declares_bps: false,
            aliases: HashMap::new(),
            program: None,
            fn_lengths: vec![],
            chunks: vec![],
            anchor: None,
        };
        for (v, m) in FIXED_ERRORS {
            cx.errors.push((v.to_string(), m.to_string()));
            cx.msg_to_variant.insert(m.to_string(), v.to_string());
        }
        cx
    }

    fn err_at(&mut self, span: Span, width: usize, msg: impl Into<String>, label: impl Into<String>) {
        let (l, c) = loc(span);
        self.diags.push(Diag::error(msg, l, c, width, label));
    }

    /// Source-map hints: the flat `.tock` tokens of `t`, template tokens left out.
    fn hint(&self, t: &[TokenTree], out: &mut Vec<Tok>) {
        sourcemap::flatten(t, self.anchor, out);
    }

    /// A source-map hint for generated text that stands in for the token at `span`.
    fn hint_at(&self, text: &str, span: Span, out: &mut Vec<Tok>) {
        sourcemap::tok_at(self.anchor, text, span, out);
    }

    fn chunk(&mut self, in_program: bool, kw: &str, name: &str, toks: Vec<Tok>, at: Span) {
        let mut fallback = vec![];
        self.hint_at(kw, at, &mut fallback);
        self.chunks.push(Chunk {
            in_program,
            key: (kw.to_string(), name.to_string()),
            toks,
            fallback: fallback.first().map(|t| t.pos),
        });
    }

    /// Register an error message and return `ErrorCode::Variant`.
    fn register(&mut self, msg: &str) -> String {
        let key = msg.trim().trim_end_matches('.').to_ascii_lowercase();
        if let Some(v) = self.msg_to_variant.get(&key) {
            return format!("ErrorCode::{v}");
        }
        let mut base = pascal(msg);
        if base.is_empty() || base.starts_with(|c: char| c.is_ascii_digit()) {
            base = format!("Error{base}");
        }
        let mut v = base.clone();
        let mut n = 2;
        while self.errors.iter().any(|(x, _)| *x == v) {
            v = format!("{base}{n}");
            n += 1;
        }
        self.errors.push((v.clone(), msg.trim().to_string()));
        self.msg_to_variant.insert(key, v.clone());
        format!("ErrorCode::{v}")
    }

    /// An error argument: a string (registered) or any path like `ErrorCode::X`.
    fn err_arg(&mut self, arg: Option<&Vec<TokenTree>>, default: &str, fx: &mut FnCx) -> String {
        match arg {
            None => self.register(default),
            Some(a) if a.is_empty() => self.register(default),
            Some(a) => match string_lit(a) {
                Some(m) => self.register(&m),
                None => to_s(&self.rw(a, fx)),
            },
        }
    }

    fn run(&mut self, toks: &[TokenTree]) -> Option<String> {
        // pass 1: items, with the `program` body flattened in
        let mut items = vec![];
        let mut declare_id: Option<String> = None;
        for it in split_items(toks) {
            // an agent's allowance: checked here (SHI008), compiled by `tock allowance`, no Rust
            if it.keyword() == "allowance" {
                let (_, found) = crate::policy::check_item(it.after_vis());
                self.diags.extend(found);
                continue;
            }
            // a counting rule: checked here (SHI009), compiled by `tock rule`, no program Rust
            if it.keyword() == "rule" {
                let (_, found) = crate::rule::check_item(it.after_vis());
                self.diags.extend(found);
                continue;
            }
            if it.keyword() == "program" {
                let b = it.after_vis();
                let name = ident_str(b.get(1));
                let body = group_of(b.get(2), Delimiter::Brace);
                match (name, body) {
                    (Some(n), Some(g)) => {
                        if self.program.is_some() {
                            self.err_at(b[0].span(), 7, "a file has one `program`.", "this is the second");
                        }
                        self.program = Some(n);
                        for inner_it in split_items(&inner(g)) {
                            if inner_it.keyword() == "allowance" {
                                let (_, found) = crate::policy::check_item(inner_it.after_vis());
                                self.diags.extend(found);
                            } else {
                                items.push(inner_it);
                            }
                        }
                    }
                    _ => self.err_at(
                        b[0].span(),
                        7,
                        "a program needs a name and a body.",
                        "write `program my_program { ... }`",
                    ),
                }
                continue;
            }
            items.push(it);
        }

        for it in &mut items {
            it.anchor_accounts();
        }
        // what every name for a type stands for, before any is read
        for it in &items {
            let b = it.after_vis();
            match (it.keyword().as_str(), ident_str(b.get(1))) {
                ("account", Some(n)) => self.types.account(&n),
                ("accounts", Some(n)) => {
                    self.lists.insert(n);
                }
                _ => self.types.learn(b),
            }
        }

        for it in &items {
            let whole: Vec<TokenTree> = it
                .rust_attrs()
                .into_iter()
                .chain(it.after_vis().iter().cloned())
                .collect();
            if let Some(at) = self.types.programs(&whole) {
                self.err_at(
                    at.span(),
                    3,
                    "this program is written as plain Rust, where no check reads its instructions.",
                    "write `program name { instruction fn .. }`",
                );
            }
        }

        // pass 2: what exists (accounts, error codes, plain structs)
        for it in &items {
            let b = it.after_vis();
            match it.keyword().as_str() {
                "account" => {
                    if it.has_attr("immutable") {
                        if let Some(n) = ident_str(b.get(1)) {
                            self.immutable.insert(n);
                        }
                    }
                    if let (Some(n), Some(g)) = (ident_str(b.get(1)), group_of(b.get(2), Delimiter::Brace)) {
                        self.data(&n, g);
                    }
                }
                "errors" => {
                    if let Some(g) = group_of(b.get(1), Delimiter::Brace) {
                        for f in split_commas(&inner(g)) {
                            let name = ident_str(f.first());
                            let msg = if is_punct(f.get(1), '=') {
                                string_lit(&f[2..])
                            } else {
                                None
                            };
                            match (name, msg) {
                                (Some(n), Some(m)) => {
                                    self.errors.push((n.clone(), m.clone()));
                                    self.msg_to_variant
                                        .insert(m.trim().trim_end_matches('.').to_ascii_lowercase(), n);
                                }
                                _ => self.err_at(
                                    f.first().map(|t| t.span()).unwrap_or_else(Span::call_site),
                                    1,
                                    "an error reads like `Name = \"message\"`.",
                                    "write a name and its message",
                                ),
                            }
                        }
                    }
                }
                "struct" | "enum" => {
                    if let Some(n) = ident_str(b.get(1)) {
                        if n == "ErrorCode" {
                            self.err_at(
                                b[1].span(),
                                n.len(),
                                "tock writes `enum ErrorCode` itself.",
                                "write `errors { Zero = \"zero\" }` in the program, or give this one another name",
                            );
                        }
                    }
                }
                "unit" | "price" => match (ident_str(b.get(1)), is_punct(b.get(2), '='), b.get(3)) {
                    (Some(n), true, Some(TokenTree::Literal(l))) => match l.to_string().parse::<u8>() {
                        Ok(d) if d <= 18 => {
                            // `price SOL_USDC = 8 USDC / SOL;` is a price: 8 decimals of USDC per whole SOL
                            let rest: Vec<&TokenTree> = b[4..].iter().filter(|t| !is_punct(Some(t), ';')).collect();
                            match rest.as_slice() {
                                [] => {}
                                [q, slash, base] if is_punct(Some(slash), '/') => {
                                    match (ident_str(Some(q)), ident_str(Some(base))) {
                                        (Some(q), Some(base)) => {
                                            self.prices.insert(n.clone(), (q, base));
                                        }
                                        _ => self.err_at(
                                            q.span(),
                                            1,
                                            "a price reads like `price SOL_USDC = 8 USDC / SOL;`: its decimals, then quote per base.",
                                            "write its quote and its base",
                                        ),
                                    }
                                }
                                [first, ..] => self.err_at(
                                    first.span(),
                                    1,
                                    "a price reads like `price SOL_USDC = 8 USDC / SOL;`: its decimals, then quote per base.",
                                    "write its quote and its base",
                                ),
                            }
                            self.units.insert(n, d);
                        }
                        _ => self.err_at(
                            l.span(),
                            l.to_string().len(),
                            "decimals are a whole number from 0 to 18.",
                            "USDC is 6, SOL is 9, ETH is 18",
                        ),
                    },
                    _ => self.err_at(
                        b[0].span(),
                        b[0].to_string().len(),
                        "a unit reads like `unit USDC = 6;`: a name and its decimals.",
                        "write a name and its decimals",
                    ),
                },
                "type" => {
                    if is_ident(b.get(1), "Bps") {
                        self.declares_bps = true;
                    }
                    if let (Some(n), true) = (ident_str(b.get(1)), is_punct(b.get(2), '=')) {
                        let end = if is_punct(b.last(), ';') { b.len() - 1 } else { b.len() };
                        if end > 3 {
                            self.aliases.insert(n, b[3..end].to_vec());
                        }
                    }
                }
                _ => {}
            }
        }
        // `accounts` need the immutable set, so they get their own pass
        let mut sets: HashMap<usize, String> = HashMap::new();
        for (idx, it) in items.iter().enumerate() {
            if it.keyword() == "accounts" {
                sets.insert(idx, self.gen_accounts(it));
            }
        }
        let found = guard::check(&self.tables, &self.data_keys);
        self.diags.extend(found);
        self.check_twice(&items);
        self.check_names(&items);
        self.check_statics(&items);
        self.check_bodies(&items);

        // pass 3: generate
        let mut inner_attrs = String::new();
        let mut crate_items = String::new();
        let mut instructions = String::new();
        let mut panic_handler = String::new();
        let mut saw_instruction: Option<Span> = None;
        for (idx, it) in items.iter().enumerate() {
            let kw = it.keyword();
            let b = it.after_vis().to_vec();
            if it.attrs.is_empty() && is_punct(it.body.first(), '#') && is_punct(it.body.get(1), '!') {
                inner_attrs.push_str(&to_s(&it.body));
                inner_attrs.push('\n');
                continue;
            }
            match kw.as_str() {
                "declare_id!" => {
                    let arg = group_of(b.get(2), Delimiter::Parenthesis)
                        .map(inner)
                        .unwrap_or_default();
                    if string_lit(&arg).is_none() {
                        self.err_at(
                            b[0].span(),
                            10,
                            "`declare_id!` needs the program's address.",
                            "write `declare_id!(\"<program id>\");`",
                        );
                    }
                    declare_id = Some(format!("declare_id!({});", to_s(&arg)));
                    let mut h = vec![];
                    self.hint_at("declare_id", b[0].span(), &mut h);
                    self.hint(&b[1..b.len().min(3)], &mut h);
                    self.chunk(false, "macro", "declare_id", h, b[0].span());
                }
                "panic_handler!" => {
                    panic_handler =
                        "/// panic_handler!(): log the message. Turn on the `custom-panic` feature to use it.\n\
                        #[cfg(all(feature = \"custom-panic\", target_os = \"solana\"))]\n\
                        #[no_mangle]\n\
                        fn custom_panic(info: &core::panic::PanicInfo<'_>) {\n\
                            anchor_lang::prelude::msg!(\"panicked\");\n\
                            if let Some(m) = info.message().as_str() { anchor_lang::prelude::msg!(m); }\n\
                        }\n"
                        .to_string();
                    self.chunk(false, "fn", "custom_panic", vec![], b[0].span());
                }
                "account" => crate_items.push_str(&self.gen_data(it, "account")),
                "event" => crate_items.push_str(&self.gen_data(it, "event")),
                "accounts" => crate_items.push_str(sets.get(&idx).map(|s| s.as_str()).unwrap_or("")),
                "errors" => {}
                "unit" | "price" => {
                    if let Some(n) = ident_str(b.get(1)) {
                        if let Some(d) = self.units.get(&n) {
                            let what = match self.prices.get(&n) {
                                Some((q, base)) => format!("a price, {q} per {base}"),
                                None => format!("an amount of {n} in its smallest unit"),
                            };
                            // SOL_USDC is how prices are written; rustc would want SolUsdc
                            let allow = if n.contains('_') {
                                "#[allow(non_camel_case_types)]\n"
                            } else {
                                ""
                            };
                            crate_items.push_str(&format!(
                                "/// {kw} {n}: {what} ({d} decimals).\n\
                                 {allow}pub type {n} = u64;\n\
                                 pub const {n}_DECIMALS: u8 = {d};\n"
                            ));
                        }
                    }
                }
                "const" if it.has_attr("immutable") => crate_items.push_str(&self.gen_alias(it, "const")),
                "instruction" | "entry" => {
                    if saw_instruction.is_none() {
                        saw_instruction = Some(b[0].span());
                    }
                    if let Some(s) = self.gen_instruction(it, &kw) {
                        instructions.push_str(&s);
                    }
                }
                "internal" | "fn" => {
                    if let Some(s) = self.gen_helper(it, kw == "internal") {
                        crate_items.push_str(&s);
                    }
                }
                _ => {
                    // Rust: expand tock's words inside it and pass it through
                    let mut fx = FnCx::item();
                    let attrs = it.rust_attrs();
                    let body = self.rw(&it.body, &mut fx);
                    let mut h = vec![];
                    self.hint(&attrs, &mut h);
                    self.hint(&body, &mut h);
                    let whole: Vec<TokenTree> = attrs.iter().chain(body.iter()).cloned().collect();
                    let (kw, name) = item_key(&whole);
                    self.chunk(false, &kw, &name, h, it.first_span());
                    crate_items.push_str(&format!("{} {}\n", to_s(&attrs), to_s(&body)));
                }
            }
        }

        if self.program.is_none() {
            if let Some(s) = saw_instruction {
                self.err_at(
                    s,
                    11,
                    "an instruction outside a `program`.",
                    "put it in `program my_program { ... }`",
                );
            }
        }
        if self.program.is_some() && declare_id.is_none() {
            self.diags.push(Diag::error(
                "this program has no address.",
                0,
                0,
                1,
                "add `declare_id!(\"<program id>\");` at the top",
            ));
        }
        if self.diags.iter().any(|d| d.is_error()) {
            return None;
        }

        let mut out = String::new();
        out.push_str(&inner_attrs);
        out.push_str("use anchor_lang::prelude::*;\n");
        if let Some(d) = &declare_id {
            out.push_str(d);
            out.push('\n');
        }
        if self.uses_bps && !self.declares_bps {
            out.push_str("/// Basis points: 100 is 1%.\npub type Bps = u64;\n");
        }
        out.push_str(&crate_items);
        if let Some(p) = &self.program {
            out.push_str(&format!(
                "#[program] pub mod {p} {{ #![allow(unused_variables)] use super::*; {instructions} }}\n"
            ));
        }
        out.push_str(&self.gen_errors());
        out.push_str(&self.gen_helpers());
        out.push_str(&panic_handler);

        match syn::parse_file(&out) {
            Ok(file) => {
                let pretty = rejoin_eq(&prettyplease::unparse(&file));
                Some(format!(
                    "// @generated by tock {} from {}. Do not edit it: change that file.\n\n{}",
                    env!("CARGO_PKG_VERSION"),
                    self.opts.source_name,
                    pretty
                ))
            }
            Err(e) => {
                self.diags.push(Diag::error(
                    format!("the rust this turns into doesn't parse: {e}"),
                    0,
                    0,
                    1,
                    "`tock expand` prints it",
                ));
                None
            }
        }
    }

    fn gen_errors(&self) -> String {
        let mut s = String::from(
            "/// Error codes. 0x1 to 0x6 are fixed forever; the rest come from the messages in the program.\n\
             #[error_code(offset = 1)]\npub enum ErrorCode {\n",
        );
        for (v, m) in &self.errors {
            s.push_str(&format!("    #[msg({m:?})]\n    {v},\n"));
        }
        s.push_str("}\n");
        s
    }

    fn gen_helpers(&self) -> String {
        let mut s = String::new();
        for h in &self.helpers {
            s.push_str(match *h {
                "bps" => "/// bps!(amount, rate): amount * rate / 10_000, overflow checked.\n\
                    #[allow(dead_code)]\n\
                    fn __tock_bps(amount: impl TryInto<u64>, rate: impl TryInto<u64>) -> Result<u64> {\n\
                        let amount = amount.try_into().map_err(|_| error!(ErrorCode::OutOfRange))?;\n\
                        let rate = rate.try_into().map_err(|_| error!(ErrorCode::OutOfRange))?;\n\
                        u64::try_from((amount as u128) * (rate as u128) / 10_000u128).map_err(|_| error!(ErrorCode::OutOfRange))\n\
                    }\n",
                "bonding_curve" => "/// bonding_curve!(supply, base, slope): price = base + slope * supply, overflow checked.\n\
                    #[allow(dead_code)]\n\
                    fn __tock_bonding_curve(supply: u64, base: u64, slope: u64) -> Result<u64> {\n\
                        slope.checked_mul(supply).and_then(|x| x.checked_add(base)).ok_or(error!(ErrorCode::Forbidden))\n\
                    }\n",
                "compact" => "/// compact!(n): 1234567 -> \"1.23M\".\n\
                    #[allow(dead_code)]\n\
                    fn __tock_compact(n: u64) -> String {\n\
                        const UNITS: [(u64, &str); 4] = [(1_000_000_000_000, \"T\"), (1_000_000_000, \"B\"), (1_000_000, \"M\"), (1_000, \"k\")];\n\
                        for (size, unit) in UNITS {\n\
                            if n >= size {\n\
                                let whole = n / size;\n\
                                let cents = (n % size) * 100 / size;\n\
                                return if cents == 0 { format!(\"{whole}{unit}\") } else { format!(\"{whole}.{cents:02}{unit}\") };\n\
                            }\n\
                        }\n\
                        n.to_string()\n\
                    }\n",
                _ => "",
            });
        }
        s
    }

    /// `#[immutable] const X: T = v;`: `pub const`.
    fn gen_alias(&mut self, it: &RawItem, kw: &str) -> String {
        let b = it.after_vis();
        let mut fx = FnCx::item();
        let rest = self.rw(&b[1..], &mut fx);
        let attrs = it.rust_attrs();
        let mut h = vec![];
        self.hint(&attrs, &mut h);
        self.hint_at(kw, b[0].span(), &mut h);
        self.hint(&rest, &mut h);
        let name = ident_str(b.get(1)).unwrap_or_default();
        self.chunk(false, kw, &name, h, b[0].span());
        format!("{} pub {kw} {}\n", to_s(&attrs), to_s(&rest))
    }

    // --- accounts, events -----------------------------------------------------

    fn gen_data(&mut self, it: &RawItem, kind: &str) -> String {
        let b = it.after_vis();
        let name = match ident_str(b.get(1)) {
            Some(n) => n,
            None => {
                self.err_at(
                    b[0].span(),
                    kind.len(),
                    format!("this {kind} needs a name."),
                    format!("write `{kind} Name {{ ... }}`"),
                );
                return String::new();
            }
        };
        let group = match group_of(b.get(2), Delimiter::Brace) {
            Some(g) => g.clone(),
            None => {
                self.err_at(
                    b[1].span(),
                    name.len(),
                    format!("`{name}` needs a body."),
                    format!("write `{kind} {name} {{ ... }}`"),
                );
                return String::new();
            }
        };
        let item_attrs = it.rust_attrs();
        let mut h = vec![];
        self.hint(&item_attrs, &mut h);
        self.hint_at("struct", b[0].span(), &mut h);
        self.hint(&b[1..2], &mut h);
        self.hint_at("{", group.span_open(), &mut h);
        let mut fields = String::new();
        let mut fx = FnCx::item();
        for f in split_fields(&inner(&group)) {
            let (attrs, rest) = take_attrs(&f);
            // `#[owed]` is tock's word for money owed: SHI006 reads it, Rust never sees it
            let attrs: Vec<TokenTree> = attrs
                .chunks(2)
                .filter(|a| !is_owed(a))
                .flat_map(|a| a.to_vec())
                .collect();
            let mut rest = strip_vis(&rest);
            if kind == "account" && rest.len() == 3 && is_punct(rest.get(1), ':') {
                if let Some(real) = ident_str(rest.get(2)).and_then(|t| self.aliases.get(&t).cloned()) {
                    rest.truncate(2);
                    rest.extend(real);
                }
            }
            let rest = self.rw(&rest, &mut fx);
            self.hint(&attrs, &mut h);
            self.hint(&rest, &mut h);
            fields.push_str(&format!("{} pub {},\n", to_s(&attrs), to_s(&rest)));
        }
        self.hint_at("}", group.span_close(), &mut h);
        self.chunk(false, "struct", &name, h, b[0].span());
        let attrs = to_s(&item_attrs);
        let note = if it.has_attr("immutable") {
            "/// #[immutable]: written once, at init.\n"
        } else {
            ""
        };
        match kind {
            "event" => format!("{attrs}\n#[event]\npub struct {name} {{\n{fields}}}\n"),
            _ => format!("{attrs}\n{note}#[account]\n#[derive(InitSpace)]\npub struct {name} {{\n{fields}}}\n"),
        }
    }

    // --- the checks that read bodies (SHI012, SHI013) ----------------------------------------

    /// What the fields of an account are, for the checks that go by them.
    fn data(&mut self, name: &str, fields: &Group) {
        let (mut types, mut keys) = (HashMap::new(), vec![]);
        for f in split_fields(&inner(fields)) {
            let (attrs, rest) = take_attrs(&f);
            let rest = strip_vis(&rest);
            let (Some(field), true) = (ident_str(rest.first()), is_punct(rest.get(1), ':')) else {
                continue;
            };
            let real = self.types.real(&rest[2..], &["Bps"]);
            if real.lost {
                self.err_at(
                    rest[2].span(),
                    1,
                    format!("tock can't tell what type `{field}` is."),
                    "a macro, a trait or too many aliases say so. write the type out here, so every check sees it",
                );
            }
            let real = real.ty;
            if let [TokenTree::Ident(ty)] = &real[..] {
                types.insert(field.clone(), ty.to_string());
            }
            if is_owed(&attrs) {
                self.owed.insert((name.to_string(), field.clone()));
            }
            // `Option<Pubkey>` is an owner that may not be set
            let named = types::names(&real);
            let one: Vec<&str> = named
                .iter()
                .map(|n| n.as_str())
                .filter(|n| !["Option", "Box"].contains(n))
                .collect();
            if let ["Pubkey" | "Address"] = one[..] {
                keys.push(field.trim_start_matches("r#").to_string());
            }
        }
        self.data_fields.insert(name.to_string(), types);
        self.data_keys.insert(name.to_string(), keys);
    }

    /// The checks on accounts read one of each name. Where a `#[cfg]` picks between two, the other could run.
    fn check_twice(&mut self, items: &[RawItem]) {
        let mut twice = |seen: &mut HashMap<String, bool>, name: &TokenTree, picked: bool| {
            let first = seen.insert(name.to_string(), picked);
            if first.is_some_and(|p| p || picked) {
                let (line, col) = loc(name.span());
                self.diags.push(
                    Diag::error(
                        format!("`{name}` is written twice, and a `#[cfg]` picks one."),
                        line,
                        col,
                        name.to_string().len(),
                        "tock checks one of the two, and the other may be the one that runs",
                    )
                    .with_help("Write it once, or give the two different names."),
                );
            }
        };
        let mut named = HashMap::new();
        for it in items {
            let b = it.after_vis();
            if !matches!(it.keyword().as_str(), "account" | "accounts") {
                continue;
            }
            let (Some(name), Some(g)) = (b.get(1), group_of(b.get(2), Delimiter::Brace)) else {
                continue;
            };
            twice(&mut named, name, worlds::has(&it.rust_attrs()));
            let mut fields = HashMap::new();
            for f in split_fields(&inner(g)) {
                let (attrs, rest) = take_attrs(&f);
                if let Some(name) = strip_vis(&rest).first() {
                    twice(&mut fields, name, worlds::has(&attrs));
                }
            }
        }
    }

    /// The checks read `Some`, `u8` and `cmp::min` as Rust's own, so nothing else can have their names.
    fn check_names(&mut self, items: &[RawItem]) {
        let all: Vec<Vec<TokenTree>> = items.iter().map(|it| it.after_vis().to_vec()).collect();
        for name in names::hidden(&all) {
            let (line, col) = loc(name.span());
            self.diags.push(
                Diag::error(
                    format!("`{name}` is already something in this program, and here it stands for anything."),
                    line,
                    col,
                    name.to_string().len(),
                    format!("tock's checks read `{name}` as the other one, wherever it is used"),
                )
                .with_help("Give it a name of its own."),
            );
        }
        for name in names::taken(&all) {
            let (line, col) = loc(name.span());
            self.diags.push(
                Diag::error(
                    format!("`{name}` is Rust's own name, and here it is something else."),
                    line,
                    col,
                    name.to_string().len(),
                    format!("tock's checks read `{name}` as Rust's, wherever it is used"),
                )
                .with_help("Give it a name of its own."),
            );
        }
    }

    /// Solana has nowhere to keep a `static` that is written, and the checks would lose what goes through one.
    fn check_statics(&mut self, items: &[RawItem]) {
        let mut found = vec![];
        for it in items {
            statics::changing(it.after_vis(), &self.types, &mut found);
        }
        for (name, why) in found {
            let (line, col) = loc(name.span());
            let msg = match &why {
                statics::Why::Written => {
                    format!("`{name}` can be written, and a Solana program has nowhere to keep it.")
                }
                statics::Why::Unseen(ty) => format!("tock can't tell whether `{name}` can be written: it is a {ty}."),
            };
            self.diags.push(
                Diag::error(
                    msg,
                    line,
                    col,
                    name.to_string().len(),
                    "a program is shared by everything that runs it, so it can't hold data that changes",
                )
                .with_help("Keep it in an account. If it never changes, write `const`."),
            );
        }
    }

    /// Reads the bodies of every program these items can be: Rust takes out what a `#[cfg]` turns off, checks too.
    fn check_bodies(&mut self, items: &[RawItem]) {
        let tokens: Vec<TokenTree> = (items.iter())
            .flat_map(|it| it.rust_attrs().into_iter().chain(it.after_vis().iter().cloned()))
            .collect();
        let settings = worlds::settings(&tokens);
        if settings.len() > worlds::MOST {
            let (line, col) = worlds::first(&tokens).unwrap_or_default();
            let msg = format!(
                "This program can be built more ways than tock reads: its `#[cfg]`s ask about {} settings.",
                settings.len()
            );
            let most = format!("{} settings at most", worlds::MOST);
            self.diags.push(Diag::error(msg, line, col, 1, most).with_help(
                "Each `#[cfg]` can take a check away, so tock reads every program Rust can build from the file. \
                 Use fewer settings, or move some of the code to a crate of its own.",
            ));
            return;
        }
        let mut own = body::Macros::default();
        for it in items {
            own.find(it.after_vis());
            if it.attrs.iter().flatten().any(|t| t.to_string().contains("macro_use")) {
                own.find(&[&it.attrs.concat(), it.after_vis()].concat());
            }
        }
        let after: Vec<Vec<TokenTree>> = items.iter().map(|it| it.after_vis().to_vec()).collect();
        for name in own.doubles(&names::given(&after)) {
            let (line, col) = loc(name.span());
            self.diags.push(
                Diag::error(
                    format!("`{name}` is already something in this program, and here it is something else."),
                    line,
                    col,
                    name.to_string().len(),
                    format!("tock's checks read `{name}` as the other one, wherever it is used"),
                )
                .with_help("Give it a name of its own."),
            );
        }
        let mut lost = BTreeSet::new();
        let mut found: Vec<(Diag, String, usize)> = vec![];
        let all = worlds::every(&settings);
        let mut rewrites = attrs::Found::new();
        for name in own.attributes() {
            rewrites.insert(loc(name.span()), name.to_string());
        }
        for world in &all {
            attrs::find(&tokens, world, &mut rewrites);
        }
        for ((line, col), name) in rewrites {
            self.diags.push(
                Diag::error(
                    format!("tock can't tell what `#[{name}]` does to the code under it."),
                    line,
                    col,
                    1,
                    "an attribute from another crate can write this over after tock has read it",
                )
                .with_help("Take it off. Rust's own attributes, Anchor's and `#[derive(..)]` are fine."),
            );
        }
        for world in &all {
            for d in self.read_bodies(items, world, &own, &mut lost, &tokens) {
                let same = |o: &Diag| (o.line, o.col, o.code) == (d.line, d.col, d.code);
                match found.iter_mut().find(|(o, ..)| same(o)) {
                    Some((.., times)) => *times += 1,
                    None => found.push((d, world.said(), 1)),
                }
            }
        }
        for (line, col) in lost {
            self.diags.push(
                Diag::error(
                    "tock can't follow a `#[cfg]` here.",
                    line,
                    col,
                    1,
                    "Rust may take this away, and a check with it",
                )
                .with_help("Put it on a statement, a match arm, a field or a whole function."),
            );
        }
        found.sort_by_key(|(d, ..)| (d.line, d.col));
        self.diags.extend(found.into_iter().map(|(mut d, when, times)| {
            if times < all.len() {
                let help = d.help.take().map(|h| h + " ").unwrap_or_default();
                d.help = Some(format!("{help}This is the program Rust builds when {when}."));
            }
            d
        }));
    }

    fn read_bodies(
        &self,
        items: &[RawItem],
        built: &worlds::World,
        own: &body::Macros,
        lost: &mut BTreeSet<worlds::At>,
        tokens: &[TokenTree],
    ) -> Vec<Diag> {
        let mut funcs = vec![];
        let mut tables: HashMap<String, HashMap<String, syn::Type>> = HashMap::new();
        let mut declared = shift::Declared::default();
        let mut macros = vec![];
        let mut units = self.units.clone();
        for (data, field, ty) in shift::BUILT_IN {
            declared.field(data, field, syn::parse_str(ty).expect("a type's name"));
        }
        for it in items {
            let attrs = it.rust_attrs();
            if !built.keeps(&attrs) {
                continue;
            }
            let b = &built.answered(it.after_vis())[..];
            match it.keyword().as_str() {
                kw @ ("instruction" | "entry") => {
                    if let Some(mut f) = instruction_body(b, kw, &self.types) {
                        lost.extend(built.block(b, &mut f.block));
                        funcs.push(f);
                    }
                }
                "type" => {
                    if let (Some(n), true) = (ident_str(b.get(1)), is_punct(b.get(2), '=')) {
                        let end = if is_punct(b.last(), ';') { b.len() - 1 } else { b.len() };
                        if let Ok(ty) = syn::parse2(b[3..end.max(3)].iter().cloned().collect()) {
                            declared.alias(&n, ty);
                        }
                    }
                }
                // one that may be something else, or not there, has no size tock knows
                "unit" | "price" if worlds::has(&attrs) => {
                    ident_str(b.get(1)).and_then(|n| units.remove(&n));
                }
                "event" | "errors" | "unit" | "price" => {}
                kw @ ("account" | "accounts") => {
                    if let (Some(n), Some(g)) = (ident_str(b.get(1)), group_of(b.get(2), Delimiter::Brace)) {
                        for f in split_fields(&inner(g)) {
                            let (attrs, rest) = take_attrs(&f);
                            if !built.keeps(&attrs) {
                                continue;
                            }
                            let rest = strip_vis(&rest);
                            if let (Some(name), true) = (ident_str(rest.first()), is_punct(rest.get(1), ':')) {
                                if let Ok(ty) = syn::parse2(rest[2..].iter().cloned().collect()) {
                                    if kw == "account" {
                                        declared.field(&n, &name, ty);
                                    } else {
                                        tables.entry(n.clone()).or_default().insert(name, ty);
                                    }
                                }
                            }
                        }
                    }
                }
                kw => {
                    let from = if kw == "internal" { &b[1..] } else { b };
                    // rustc says what is wrong with one that doesn't parse
                    if let Ok(mut item) = syn::parse2::<syn::Item>(from.iter().cloned().collect()) {
                        lost.extend(built.item(&mut item));
                        declared.item(&item);
                        shift::macros(&item, &[], &mut macros);
                        body::functions(item, &[], &mut funcs);
                    }
                }
            }
        }
        let mut returns: HashMap<String, Vec<_>> = HashMap::new();
        for f in &funcs {
            returns.entry(f.name.clone()).or_default().push(f);
        }
        let world = shift::World {
            declared,
            units: &units,
            tables,
            returns,
            macros,
            depth: Default::default(),
            loops: Default::default(),
            types: &self.types,
            uses: own,
        };
        let mut found = shift::check(&funcs, &world);
        let unread = unread::find(tokens, built, own);
        let world = limits::World {
            tables: &self.tables,
            data_fields: &self.data_fields,
            data_keys: &self.data_keys,
            owed: &self.owed,
            units: &self.units,
            macros: own,
            unread: &unread,
            types: &self.types,
            declared: &world.declared,
            lent: Default::default(),
        };
        found.extend(limits::check(&funcs, &world));
        found
    }

    // --- an instruction's accounts ---------------------------------------------------------

    fn gen_accounts(&mut self, it: &RawItem) -> String {
        let b = it.after_vis().to_vec();
        let name = match ident_str(b.get(1)) {
            Some(n) => n,
            None => {
                self.err_at(
                    b[0].span(),
                    8,
                    "`accounts` needs a name.",
                    "write `accounts Withdraw { ... }` for `instruction fn withdraw`",
                );
                return String::new();
            }
        };
        let group = match group_of(b.get(2), Delimiter::Brace) {
            Some(g) => g.clone(),
            None => return String::new(),
        };
        let item_attrs = it.rust_attrs();
        let mut h = vec![];
        self.hint(&item_attrs, &mut h);
        self.hint_at("struct", b[0].span(), &mut h);
        self.hint(&b[1..2], &mut h);
        self.hint_at("{", group.span_open(), &mut h);
        let mut writes = false;
        let mut fields = String::new();
        let mut fx = FnCx::item();
        // #[instruction(to: Pubkey)], in a `cfg_attr` too
        fn sent(tokens: &[TokenTree], out: &mut Vec<String>) {
            for (i, t) in tokens.iter().enumerate() {
                let TokenTree::Group(g) = t else { continue };
                if i > 0 && is_ident(tokens.get(i - 1), "instruction") {
                    out.extend(split_fields(&inner(g)).iter().filter_map(|p| ident_str(p.first())));
                } else {
                    sent(&inner(g), out);
                }
            }
        }
        let mut args = vec![];
        sent(&item_attrs, &mut args);
        let mut table = guard::Table {
            name: name.clone(),
            args,
            accounts: vec![],
        };
        let list = split_fields(&inner(&group));
        let names: Vec<String> = list
            .iter()
            .filter_map(|f| ident_str(strip_vis(&take_attrs(f).1).first()))
            .collect();
        for f in list {
            let (attrs, rest) = take_attrs(&f);
            let rest = strip_vis(&rest);
            let mut fh = vec![];
            // rewrite #[account(...)]
            let mut attr_s = String::new();
            let mut field_writes = false;
            let mut mut_span: Option<Span> = None;
            let mut is_init = false;
            let mut public = false;
            let mut binds: Vec<String> = vec![];
            let mut address: Vec<String> = vec![];
            let mut seeds_of: Vec<String> = vec![];
            let mut constraints: Vec<String> = vec![];
            let mut rules: Vec<TokenStream> = vec![];
            let mut reinit: Option<Span> = None;
            let mut seeds: Option<Vec<TokenTree>> = None;
            for a in attrs.chunks(2) {
                let g = match a.get(1) {
                    Some(TokenTree::Group(g)) => g,
                    _ => continue,
                };
                let t = inner(g);
                if is_ident(t.first(), "account") {
                    if let Some(args) = group_of(t.get(1), Delimiter::Parenthesis) {
                        self.hint(&a[..1], &mut fh);
                        self.hint_at("[", g.span_open(), &mut fh);
                        self.hint(&t[..1], &mut fh);
                        self.hint_at("(", args.span_open(), &mut fh);
                        let mut new_args = vec![];
                        for arg in split_commas(&inner(args)) {
                            let first = ident_str(arg.first()).unwrap_or_default();
                            // `public`: anyone may write this account, on purpose. tock's word, not Anchor's.
                            if first == "public" && arg.len() == 1 {
                                public = true;
                                continue;
                            }
                            if matches!(first.as_str(), "has_one" | "constraint" | "seeds" | "address" | "owner") {
                                guard::idents(&arg[1..], &mut binds);
                            }
                            if first == "address" {
                                guard::free_idents(&arg[1..], &mut address);
                            }
                            constraints.push(first.clone());
                            if is_punct(arg.get(1), '=') {
                                // `loan.debt == 0 @ Code::Owed`
                                let says = arg[2..].iter().take_while(|t| !is_punct(Some(t), '@'));
                                let says: TokenStream = says.cloned().collect();
                                let name = rest.first().filter(|t| ident_str(Some(t)).is_some());
                                match (first.as_str(), name) {
                                    ("constraint", _) => rules.push(says),
                                    ("has_one", Some(n)) => rules.push(quote::quote!(#n.#says == #says.key())),
                                    ("address", Some(n)) => rules.push(quote::quote!(#n.key() == (#says))),
                                    _ => {}
                                }
                            }
                            if first == "init_if_needed" {
                                reinit = arg.first().map(|t| t.span());
                            }
                            // `seeds::program = other`
                            if first == "seeds" && is_punct(arg.get(1), ':') {
                                let own = seeds_of.len();
                                guard::free_idents(&arg[3..], &mut seeds_of);
                                seeds_of.remove(own);
                            }
                            if first == "seeds" && is_punct(arg.get(1), '=') {
                                seeds = group_of(arg.get(2), Delimiter::Bracket).map(inner);
                            }
                            match first.as_str() {
                                "init" | "init_if_needed" | "zero" => {
                                    field_writes = true;
                                    is_init = true;
                                }
                                "mut" | "close" | "realloc" | "resize" => {
                                    field_writes = true;
                                    if mut_span.is_none() {
                                        mut_span = arg.first().map(|t| t.span());
                                    }
                                }
                                _ => {}
                            }
                            let s = match first.as_str() {
                                // `resize = n`: the payer covers the new rent, and new bytes are not cleared
                                "resize" if is_punct(arg.get(1), '=') => {
                                    self.hint_at("realloc", arg[0].span(), &mut fh);
                                    self.hint(&arg[1..], &mut fh);
                                    let payer = ["payer", "caller"].into_iter().find(|p| names.iter().any(|n| n == p));
                                    if payer.is_none() {
                                        self.err_at(
                                            arg[0].span(),
                                            6,
                                            "`resize` needs someone to pay for the new space.",
                                            "add an account called `payer` or `caller`",
                                        );
                                    }
                                    format!(
                                        "realloc {}, realloc::payer = {}, realloc::zero = false",
                                        to_s(&arg[1..]),
                                        payer.unwrap_or("payer")
                                    )
                                }
                                _ => {
                                    let r = self.rw(&arg, &mut fx);
                                    self.hint(&r, &mut fh);
                                    to_s(&r)
                                }
                            };
                            new_args.push(s);
                        }
                        self.hint_at(")", args.span_close(), &mut fh);
                        self.hint_at("]", g.span_close(), &mut fh);
                        attr_s.push_str(&format!("#[account({})]\n", new_args.join(", ")));
                        continue;
                    }
                }
                self.hint(a, &mut fh);
                attr_s.push_str(&to_s(a));
                attr_s.push('\n');
            }
            // shorthand fields
            if rest.len() == 1 {
                let short = ident_str(rest.first()).unwrap_or_default();
                let Some((_, default_attr, ty)) = UNTYPED.iter().find(|(n, ..)| *n == short) else {
                    let known: Vec<&str> = UNTYPED.iter().map(|(n, ..)| *n).collect();
                    self.err_at(
                        rest[0].span(),
                        short.len().max(1),
                        format!("`{short}` has no type."),
                        format!(
                            "write `{short}: Signer`, or use a name that has one: {}",
                            known.join(", ")
                        ),
                    );
                    continue;
                };
                let a = if attr_s.is_empty() {
                    default_attr.to_string()
                } else {
                    attr_s.clone()
                };
                table.accounts.push(guard::Account {
                    name: short.clone(),
                    span: rest[0].span(),
                    data: None,
                    signer: ty.starts_with("Signer"),
                    writes: false,
                    public,
                    binds: binds.clone(),
                    address: address.clone(),
                    seeds_of: seeds_of.clone(),
                    kind: guard::Kind::Typed,
                    constraints: constraints.clone(),
                    rules: vec![],
                    reinit,
                    seeds: seeds.clone(),
                    created: is_init,
                });
                self.hint(&rest, &mut fh);
                h.append(&mut fh);
                fields.push_str(&format!("{a}\npub {short}: {ty},\n"));
                continue;
            }
            // name: Type
            let field_name = ident_str(rest.first()).unwrap_or_default();
            let ty = if is_punct(rest.get(1), ':') {
                rest[2..].to_vec()
            } else {
                vec![]
            };
            if ty.is_empty() {
                self.err_at(
                    rest.first().map(|t| t.span()).unwrap_or_else(Span::call_site),
                    field_name.len().max(1),
                    format!("`{field_name}` needs a type."),
                    "e.g. `feed: Account<Feed>`",
                );
                continue;
            }
            let ty_rw = self.rw(&ty, &mut fx);
            let ty_s = inject_info(&ty_rw);
            // the type itself, whatever it is called here
            let real = self.types.real(&ty, &[]);
            if let Some(name) = real.torn {
                self.err_at(
                    rest[2].span(),
                    1,
                    format!("`{name}` is the name of more than one type here."),
                    "tock's checks go by the account's type, and can't tell which this is",
                );
            }
            if real.lost {
                self.err_at(
                    rest[2].span(),
                    1,
                    format!("tock can't tell what type `{field_name}` is."),
                    "a macro, a trait or too many aliases say so. write the account's type out here, so every check sees it",
                );
            }
            let data = match self.types.holds(&real.ty, &self.lists) {
                Holds::Data(d) => {
                    if !self.data_fields.contains_key(&d) {
                        // written as a plain Rust struct
                        if let Some(g) = self.types.fields(&d).cloned() {
                            self.data(&d, &g);
                        }
                    }
                    Some(d)
                }
                Holds::Nothing => None,
                Holds::Accounts(list) => {
                    self.err_at(
                        rest[2].span(),
                        list.len(),
                        format!("`{field_name}` is a list of accounts inside another."),
                        format!("write the accounts of `{list}` here, so every check sees them"),
                    );
                    None
                }
            };
            let is_signer = is_ident(real.ty.first(), "Signer");
            if field_writes && !is_signer {
                writes = true;
            }
            table.accounts.push(guard::Account {
                name: field_name.clone(),
                span: rest[0].span(),
                data,
                signer: is_signer,
                writes: field_writes && !is_init,
                public,
                binds: binds.clone(),
                address: address.clone(),
                seeds_of: seeds_of.clone(),
                kind: guard::Kind::of(&real.ty),
                constraints: constraints.clone(),
                rules: (rules.iter())
                    .filter(|r| {
                        let mut words = HashSet::new();
                        body::words((*r).clone(), &mut words);
                        let left_out = is_ident(real.ty.first(), "Option");
                        !left_out || names.iter().all(|n| *n == field_name || !words.contains(n))
                    })
                    .map(|r| r.clone().into_iter().collect())
                    .collect(),
                reinit,
                seeds: seeds.clone(),
                created: is_init,
            });
            // #[immutable] accounts are written once, at init
            if !is_init {
                if let Some(ms) = mut_span {
                    let frozen = self.immutable.iter().find(|g| ty_mentions(&real.ty, g)).cloned();
                    if let Some(data) = frozen {
                        self.err_at(
                            ms,
                            3,
                            format!("`{field_name}` can't be written here: `{data}` is #[immutable]."),
                            "it is written once, at init",
                        );
                    }
                }
            }
            self.hint(&rest[..2], &mut fh);
            self.hint(&ty_rw, &mut fh);
            h.append(&mut fh);
            fields.push_str(&format!("{attr_s}pub {field_name}: {ty_s},\n"));
        }
        self.hint_at("}", group.span_close(), &mut h);
        self.chunk(false, "struct", &name, h, b[0].span());
        self.account_sets.insert(name.clone(), writes);
        self.tables.push(table);
        let attrs = to_s(&item_attrs);
        format!("#[derive(Accounts)]\n{attrs}\npub struct {name}<'info> {{\n{fields}}}\n")
    }

    // --- functions ----------------------------------------------------------

    fn fn_parts(&mut self, b: &[TokenTree]) -> Option<(String, Span, Group, Vec<TokenTree>, Group)> {
        // b starts at `fn`
        let name_span = b.get(1)?.span();
        let name = ident_str(b.get(1))?;
        let params = group_of(b.get(2), Delimiter::Parenthesis)?.clone();
        let body_idx = b.iter().rposition(|t| group_of(Some(t), Delimiter::Brace).is_some())?;
        let ret = b[3..body_idx].to_vec();
        let body = group_of(b.get(body_idx), Delimiter::Brace)?.clone();
        Some((name, name_span, params, ret, body))
    }

    fn lints_for_fn(&mut self, it: &RawItem, name: &str, name_span: Span, body: &Group, fx: &FnCx) {
        // a fn that moves money says so
        let start = loc(it.first_span()).0;
        let end = body.span().end().line;
        self.fn_lengths.push((name.to_string(), end.saturating_sub(start) + 1));
        if fx.moves_money {
            let lines: Vec<&str> = self.src.lines().collect();
            let from = start.saturating_sub(4);
            let to = end.min(lines.len());
            let said = lines[from..to].iter().any(|l| {
                l.find("//")
                    .map(|i| l[i..].to_ascii_lowercase().contains(crate::dialect::MOVES_MONEY))
                    .unwrap_or(false)
            });
            if !said {
                self.err_at(
                    name_span,
                    name.len(),
                    format!("`{name}` moves money and doesn't say so."),
                    "add a `// moves money` comment above it",
                );
            }
        }
    }

    fn gen_instruction(&mut self, it: &RawItem, kw: &str) -> Option<String> {
        let b = it.after_vis();
        let kw_span = b[0].span();
        if !is_ident(b.get(1), "fn") {
            self.err_at(
                kw_span,
                kw.len(),
                format!("`{kw}` is followed by `fn`."),
                format!("write `{kw} fn name(ctx) -> Result<()> {{ ... }}`"),
            );
            return None;
        }
        let (name, name_span, params, ret, body) = match self.fn_parts(&b[1..]) {
            Some(p) => p,
            None => {
                self.err_at(
                    kw_span,
                    kw.len(),
                    "this fn has no parameters or no body.",
                    format!("write `{kw} fn name(ctx) -> Result<()> {{ ... }}`"),
                );
                return None;
            }
        };
        // ctx shorthand
        let ps = split_fields(&inner(&params));
        let first = ps.first().cloned().unwrap_or_default();
        let (ctx_s, cap) = if first.len() == 1 && is_ident(first.first(), "ctx") {
            let cap = snake_to_pascal(&name);
            (format!("ctx: Context<{cap}>"), cap)
        } else if is_ident(first.first(), "ctx") && is_punct(first.get(1), ':') && first.len() == 3 {
            let cap = ident_str(first.get(2)).unwrap_or_default();
            (format!("ctx: Context<{cap}>"), cap)
        } else if is_ident(first.first(), "ctx") && is_punct(first.get(1), ':') {
            let cap = list_of(&first[2..], &self.types).unwrap_or_default();
            (to_s(&first), cap)
        } else {
            self.err_at(
                name_span,
                name.len(),
                format!("`{name}` needs `ctx` as its first param."),
                "write `ctx` first: it holds the accounts",
            );
            return None;
        };
        // `instruction` means it writes
        match self.account_sets.get(&cap) {
            Some(false) if kw == "instruction" => self.err_at(
                kw_span,
                11,
                format!("`{name}` writes no account."),
                "write `entry fn` for an instruction that only reads",
            ),
            None => self.err_at(
                name_span,
                name.len(),
                format!("`{name}` has no `accounts {cap}`."),
                format!("add `accounts {cap} {{ ... }}`"),
            ),
            _ => {}
        }
        // SHI002: money units, checked on the .tock as written
        if !self.units.is_empty() {
            let accounts = self
                .tables
                .iter()
                .find(|t| t.name == cap)
                .map(|t| {
                    t.accounts
                        .iter()
                        .filter_map(|a| a.data.clone().map(|f| (a.name.clone(), f)))
                        .collect()
                })
                .unwrap_or_default();
            let locals = ps
                .iter()
                .skip(1)
                .filter_map(
                    |p| match (ident_str(p.first()), is_punct(p.get(1), ':'), ident_str(p.get(2))) {
                        (Some(n), true, Some(ty)) if p.len() == 3 && self.units.contains_key(&ty) => Some((n, ty)),
                        _ => None,
                    },
                )
                .collect();
            let mut units = guard::Units {
                units: &self.units,
                prices: &self.prices,
                owed: &self.owed,
                data_fields: &self.data_fields,
                accounts,
                locals,
            };
            let mut found = vec![];
            units.check(&inner(&body), &mut found);
            // SHI006: conservation, unless the fn says it mints or burns on purpose
            if !it.has_attr("mints") {
                if let Some(table) = self.tables.iter().find(|t| t.name == cap) {
                    units.conservation(&inner(&body), table, &name, name_span, &mut found);
                }
            }
            found.sort_by_key(|d| (d.line, d.col));
            self.diags.extend(found);
        }
        let mut fx = FnCx {
            table: cap.clone(),
            instruction: true,
            strip_logs: self.opts.strip_logs || it.has_attr("no_logs"),
            moves_money: false,
        };
        let attrs = it.rust_attrs();
        let mut h = vec![];
        self.hint(&attrs, &mut h);
        self.hint(&b[1..3], &mut h);
        self.hint_at("(", params.span_open(), &mut h);
        self.hint(&first, &mut h);
        let mut rest_params = vec![ctx_s];
        for p in ps.iter().skip(1) {
            let r = self.rw(p, &mut fx);
            self.hint(&r, &mut h);
            rest_params.push(to_s(&r));
        }
        self.hint_at(")", params.span_close(), &mut h);
        let ret_s = if ret.is_empty() {
            "-> Result<()>".to_string()
        } else {
            let r = self.rw(&ret, &mut fx);
            self.hint(&r, &mut h);
            to_s(&r)
        };
        let body_rw = self.rw(&inner(&body), &mut fx);
        self.hint_at("{", body.span_open(), &mut h);
        self.hint(&body_rw, &mut h);
        self.hint_at("}", body.span_close(), &mut h);
        self.chunk(true, "fn", &name, h, name_span);
        let body_s = to_s(&body_rw);
        let mut docs = String::new();
        if it.has_attr("no_logs") {
            docs.push_str("/// #[no_logs]: logs left out.\n");
        }
        self.lints_for_fn(it, &name, name_span, &body, &fx);
        Some(format!(
            "{}\n{docs}pub fn {name}({}) {ret_s} {{ {body_s} }}\n",
            to_s(&attrs),
            rest_params.join(", ")
        ))
    }

    fn gen_helper(&mut self, it: &RawItem, private: bool) -> Option<String> {
        let b = it.after_vis();
        let fn_idx = if private { 1 } else { 0 };
        if !is_ident(b.get(fn_idx), "fn") {
            self.err_at(
                b[0].span(),
                8,
                "`internal` is followed by `fn`.",
                "write `internal fn name() { ... }`",
            );
            return None;
        }
        let (name, name_span, params, ret, body) = self.fn_parts(&b[fn_idx..])?;
        let mut fx = FnCx {
            table: String::new(),
            instruction: false,
            strip_logs: self.opts.strip_logs,
            moves_money: false,
        };
        let attrs = it.rust_attrs();
        let params_rw = self.rw(&inner(&params), &mut fx);
        let ret_rw = self.rw(&ret, &mut fx);
        let body_rw = self.rw(&inner(&body), &mut fx);
        let mut h = vec![];
        self.hint(&attrs, &mut h);
        self.hint(&it.body[..it.body.len() - it.after_vis().len()], &mut h);
        self.hint(&b[fn_idx..fn_idx + 2], &mut h);
        self.hint_at("(", params.span_open(), &mut h);
        self.hint(&params_rw, &mut h);
        self.hint_at(")", params.span_close(), &mut h);
        self.hint(&ret_rw, &mut h);
        self.hint_at("{", body.span_open(), &mut h);
        self.hint(&body_rw, &mut h);
        self.hint_at("}", body.span_close(), &mut h);
        self.chunk(false, "fn", &name, h, name_span);
        let (params_s, ret_s, body_s) = (to_s(&params_rw), to_s(&ret_rw), to_s(&body_rw));
        self.lints_for_fn(it, &name, name_span, &body, &fx);
        let vis = if private {
            "#[allow(dead_code)]\n".to_string()
        } else {
            // keep whatever visibility was written
            let n = it.body.len() - it.after_vis().len();
            to_s(&it.body[..n])
        };
        Some(format!(
            "{}\n{vis} fn {name}({params_s}) {ret_s} {{ {body_s} }}\n",
            to_s(&attrs)
        ))
    }

    // --- expressions --------------------------------------------------------

    fn rw(&mut self, t: &[TokenTree], fx: &mut FnCx) -> Vec<TokenTree> {
        let mut out: Vec<TokenTree> = vec![];
        let mut i = 0;
        while i < t.len() {
            let tt = &t[i];
            let prev_path = i > 0
                && (is_punct(t.get(i - 1), '.')
                    || (i > 1 && is_punct(t.get(i - 1), ':') && is_punct(t.get(i - 2), ':')));
            match tt {
                TokenTree::Ident(id) => {
                    let s = id.to_string();
                    // macro call?
                    if !prev_path && is_punct(t.get(i + 1), '!') {
                        if let Some(TokenTree::Group(g)) = t.get(i + 2) {
                            match self.expand(&s, id.span(), g, fx) {
                                Some(exp) => out.extend(exp),
                                None => {
                                    out.push(tt.clone());
                                    out.push(t[i + 1].clone());
                                    out.push(self.rw_group(g, fx));
                                }
                            }
                            i += 3;
                            continue;
                        }
                    }
                    if !prev_path && s == "Bps" {
                        self.uses_bps = true;
                    }
                    out.push(tt.clone());
                }
                TokenTree::Group(g) => out.push(self.rw_group(g, fx)),
                TokenTree::Punct(_) | TokenTree::Literal(_) => out.push(tt.clone()),
            }
            i += 1;
        }
        out
    }

    fn rw_group(&mut self, g: &Group, fx: &mut FnCx) -> TokenTree {
        let body = self.rw(&inner(g), fx);
        let mut ng = Group::new(g.delimiter(), body.into_iter().collect());
        ng.set_span(g.span());
        TokenTree::Group(ng)
    }

    fn acc(&mut self, t: &[TokenTree], fx: &mut FnCx) -> String {
        format!("ctx.accounts.{}", self.rw_s(t, fx))
    }

    fn rw_s(&mut self, t: &[TokenTree], fx: &mut FnCx) -> String {
        to_s(&self.rw(t, fx))
    }

    fn need_ctx(&mut self, name: &str, span: Span, fx: &FnCx) -> bool {
        if NEEDS_CTX.contains(&name) && !fx.instruction {
            self.err_at(
                span,
                name.len() + 1,
                format!("`{name}!` needs `ctx`."),
                "it only works inside `instruction fn` or `entry fn`",
            );
            return false;
        }
        true
    }

    fn log(&self, fx: &FnCx, s: String) -> String {
        if !fx.strip_logs {
            s
        } else if s.trim_end().ends_with(';') {
            "();".to_string()
        } else {
            "()".to_string()
        }
    }

    /// Expand one macro call. `None` means "not ours, leave it alone".
    fn expand(&mut self, name: &str, span: Span, g: &Group, fx: &mut FnCx) -> Option<Vec<TokenTree>> {
        let args_t = inner(g);
        let args = split_commas(&args_t);
        if MOVES_MONEY.contains(&name) {
            fx.moves_money = true;
        }
        if !self.need_ctx(name, span, fx) {
            return Some(toks_of("()"));
        }
        let s: String = match name {
            "fail" => {
                let e = self.err_arg(args.first(), "failed", fx);
                format!("return err!({e})")
            }
            "err" => {
                let e = self.err_arg(args.first(), "failed", fx);
                format!("err!({e})")
            }
            "or_fail" => {
                let expr = self.rw_s(args.first().map(|v| &v[..]).unwrap_or(&[]), fx);
                let e = self.err_arg(args.get(1), "failed", fx);
                format!("({expr}).map_err(|_| error!({e}))?")
            }
            "require" | "forbid" | "not_before" | "not_after" => {
                let cond = self.rw_s(args.first().map(|v| &v[..]).unwrap_or(&[]), fx);
                let (default, check) = match name {
                    "require" => ("a requirement does not hold", cond.clone()),
                    "forbid" => ("forbidden", format!("!({cond})")),
                    "not_before" => ("too early", format!("Clock::get()?.unix_timestamp >= ({cond}) as i64")),
                    _ => ("too late", format!("Clock::get()?.unix_timestamp <= ({cond}) as i64")),
                };
                let e = self.err_arg(args.get(1), default, fx);
                format!("require!({check}, {e})")
            }
            "require_in" => {
                let first = args.first().cloned().unwrap_or_default();
                let pos = first.iter().position(|t| is_ident(Some(t), "in"));
                match pos {
                    Some(p) => {
                        let key = self.rw_s(&first[..p], fx);
                        let list = self.rw_s(&first[p + 1..], fx);
                        let e = self.err_arg(args.get(1), "not in the list", fx);
                        format!("require!(({list}).iter().any(|__tock_k| *__tock_k == ({key})), {e})")
                    }
                    None => return Some(self.shape(span, name, "require_in!(key in list)")),
                }
            }
            "get" => self.acc(&args_t, fx),
            "set" => {
                let eq = args_t.iter().position(
                    |t| matches!(t, TokenTree::Punct(p) if p.as_char() == '=' && p.spacing() == Spacing::Alone),
                );
                match eq {
                    Some(p) => {
                        let lhs = self.acc(&args_t[..p], fx);
                        let rhs = self.rw_s(&args_t[p + 1..], fx);
                        format!("{lhs} = {rhs}")
                    }
                    None => return Some(self.shape(span, name, "set!(account.field = value)")),
                }
            }
            "add" => {
                let target = match args.first() {
                    Some(t) if !t.is_empty() => t.clone(),
                    _ => return Some(self.shape(span, name, "add!(account.field, amount)")),
                };
                let p = self.acc(&target, fx);
                let n = match args.get(1) {
                    Some(a) => self.rw_s(a, fx),
                    None => "1".into(),
                };
                let e = self.register("overflow");
                format!("{{ {p} = {p}.checked_add({n}).ok_or(error!({e}))?; }}")
            }
            "lamports" => format!("{}.to_account_info().lamports()", self.acc(&args_t, fx)),
            "log" => {
                if matches!(args_t.first(), Some(TokenTree::Literal(_))) {
                    let a = self.rw_s(&args_t, fx);
                    self.log(fx, format!("msg!({a})"))
                } else {
                    format!("emit!({})", self.rw_s(&args_t, fx))
                }
            }
            "msg" => {
                let a = self.rw_s(&args_t, fx);
                self.log(fx, format!("msg!({a})"))
            }
            "compact" => {
                self.helpers.insert("compact");
                format!("__tock_compact(({}) as u64)", self.rw_s(&args_t, fx))
            }
            "bps" => {
                self.helpers.insert("bps");
                let a = self.rw_s(args.first().map(|v| &v[..]).unwrap_or(&[]), fx);
                let r = self.rw_s(args.get(1).map(|v| &v[..]).unwrap_or(&[]), fx);
                format!("__tock_bps({a}, {r})?")
            }
            "bonding_curve" => {
                self.helpers.insert("bonding_curve");
                let a: Vec<String> = args.iter().map(|x| self.rw_s(x, fx)).collect();
                if a.len() != 3 {
                    return Some(self.shape(span, name, "bonding_curve!(supply, base, slope)"));
                }
                format!(
                    "__tock_bonding_curve(({}) as u64, ({}) as u64, ({}) as u64)?",
                    a[0], a[1], a[2]
                )
            }
            "transfer_lamports" => {
                let first = args.first().cloned().unwrap_or_default();
                let (Some((from, to)), Some(amount)) = (split_arrow(&first), args.get(1)) else {
                    return Some(self.shape(span, name, "transfer_lamports!(from => to, lamports)"));
                };
                let f = self.acc(&from, fx);
                let t = self.acc(&to, fx);
                let a = self.rw_s(amount, fx);
                format!(
                    "{{ let __tock_amount: u64 = {a}; \
                     require!({f}.to_account_info().lamports() >= __tock_amount, ErrorCode::InsufficientLamports); \
                     anchor_lang::system_program::transfer(CpiContext::new(anchor_lang::system_program::ID, \
                     anchor_lang::system_program::Transfer {{ from: {f}.to_account_info(), to: {t}.to_account_info() }}), \
                     __tock_amount)?; }}"
                )
            }
            "transfer" => {
                // transfer!(from => to, amount, authority): an SPL token transfer. A signer authority
                // signs as itself; a PDA authority signs with its own seeds from its `accounts`.
                let first = args.first().cloned().unwrap_or_default();
                let (Some((from, to)), Some(amount), Some(auth)) = (split_arrow(&first), args.get(1), args.get(2))
                else {
                    return Some(self.shape(span, name, "transfer!(from => to, amount, authority)"));
                };
                let auth_name = ident_str(auth.first()).unwrap_or_default();
                let account = self
                    .tables
                    .iter()
                    .find(|t| t.name == fx.table)
                    .and_then(|t| t.accounts.iter().find(|a| a.name == auth_name).cloned());
                let names: Vec<String> = self
                    .tables
                    .iter()
                    .find(|t| t.name == fx.table)
                    .map(|t| t.accounts.iter().map(|a| a.name.clone()).collect())
                    .unwrap_or_default();
                let (f, t, a, au) = (
                    self.acc(&from, fx),
                    self.acc(&to, fx),
                    self.rw_s(amount, fx),
                    self.acc(auth, fx),
                );
                let transfer = format!(
                    "anchor_spl::token::Transfer {{ from: {f}.to_account_info(), to: {t}.to_account_info(), authority: {au}.to_account_info() }}"
                );
                match account {
                    Some(acct) if acct.signer => {
                        format!("anchor_spl::token::transfer(CpiContext::new(anchor_spl::token::ID, {transfer}), {a})?")
                    }
                    Some(acct) if acct.seeds.is_some() => {
                        let seeds = signer_seeds(acct.seeds.as_deref().unwrap_or_default(), &names);
                        format!(
                            "anchor_spl::token::transfer(CpiContext::new_with_signer(anchor_spl::token::ID, {transfer}, \
                             &[&[{seeds}, &[ctx.bumps.{auth_name}]]]), {a})?"
                        )
                    }
                    _ => {
                        self.err_at(
                            auth.first().map(|t| t.span()).unwrap_or(span),
                            auth_name.len().max(1),
                            format!("`{auth_name}` can't sign for this transfer."),
                            "it isn't a signer, and it has no `seeds` to sign with",
                        );
                        "()".into()
                    }
                }
            }
            "mint" | "burn" => {
                let example = if name == "mint" {
                    "mint!(mint => account, amount, authority)"
                } else {
                    "burn!(account => mint, amount, authority)"
                };
                let first = args.first().cloned().unwrap_or_default();
                let (Some((a, b)), Some(amount), Some(auth)) = (split_arrow(&first), args.get(1), args.get(2)) else {
                    return Some(self.shape(span, name, example));
                };
                let (a, b, auth) = (self.acc(&a, fx), self.acc(&b, fx), self.acc(auth, fx));
                let amount = self.rw_s(amount, fx);
                if name == "mint" {
                    format!(
                        "anchor_spl::token::mint_to(CpiContext::new(anchor_spl::token::ID, anchor_spl::token::MintTo {{ \
                         mint: {a}.to_account_info(), to: {b}.to_account_info(), authority: {auth}.to_account_info() }}), {amount})?"
                    )
                } else {
                    format!(
                        "anchor_spl::token::burn(CpiContext::new(anchor_spl::token::ID, anchor_spl::token::Burn {{ \
                         mint: {b}.to_account_info(), from: {a}.to_account_info(), authority: {auth}.to_account_info() }}), {amount})?"
                    )
                }
            }
            "revoke_mint" | "revoke_freeze" => {
                if args.len() != 2 {
                    return Some(self.shape(span, name, &format!("{name}!(mint, authority)")));
                }
                let m = self.acc(&args[0], fx);
                let a = self.acc(&args[1], fx);
                let kind = if name == "revoke_mint" {
                    "MintTokens"
                } else {
                    "FreezeAccount"
                };
                format!(
                    "anchor_spl::token::set_authority(CpiContext::new(anchor_spl::token::ID, anchor_spl::token::SetAuthority {{ \
                     current_authority: {a}.to_account_info(), account_or_mint: {m}.to_account_info() }}), \
                     anchor_spl::token::spl_token::instruction::AuthorityType::{kind}, None)?"
                )
            }
            "close" => {
                let last = args.last().cloned().unwrap_or_default();
                let Some((last_acc, dest)) = split_arrow(&last) else {
                    return Some(self.shape(span, name, "close!(account => destination)"));
                };
                let d = self.acc(&dest, fx);
                let mut targets: Vec<Vec<TokenTree>> = args[..args.len() - 1].to_vec();
                targets.push(last_acc);
                let mut s = String::from("{ ");
                for t in targets {
                    let a = self.acc(&t, fx);
                    s.push_str(&format!("{a}.close({d}.to_account_info())?; "));
                }
                s.push('}');
                s
            }
            "declare_id" | "panic_handler" => {
                self.err_at(
                    span,
                    name.len() + 1,
                    format!("`{name}!` goes at the top of the file."),
                    "not inside a fn",
                );
                "()".into()
            }
            _ => return None,
        };
        Some(sourcemap::place(toks_of(&s), span, &args_t))
    }

    /// A macro call that isn't written the way it reads.
    fn shape(&mut self, span: Span, name: &str, example: &str) -> Vec<TokenTree> {
        self.err_at(
            span,
            name.len() + 1,
            format!("`{name}!` is missing something."),
            format!("it reads like `{example}`"),
        );
        toks_of("()")
    }
}

/// prettyplease 0.3 prints the tokens of an attribute with a space after every `=`, so
/// `#[account(constraint = a == b)]` comes out as `a = = b`, which Anchor can't parse. `= =` and
/// `= >` are never Rust, so they are joined back everywhere outside strings, chars and comments.
/// Whether field attributes include `#[owed]`.
fn is_owed(attrs: &[TokenTree]) -> bool {
    attrs.chunks(2).any(|a| match a.get(1) {
        Some(TokenTree::Group(g)) => {
            let t = inner(g);
            t.len() == 1 && is_ident(t.first(), "owed")
        }
        _ => false,
    })
}

fn rejoin_eq(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        match c {
            // a string: copied as it is, escapes included
            '"' => {
                while let Some(n) = chars.next() {
                    out.push(n);
                    match n {
                        '\\' => out.extend(chars.next()),
                        '"' => break,
                        _ => {}
                    }
                }
            }
            // a char literal ('"', '\'') is copied; a lifetime ('info) has no closing quote
            '\'' => {
                let mut look = chars.clone();
                match (look.next(), look.next()) {
                    (Some('\\'), _) => {
                        out.extend(chars.next());
                        out.extend(chars.next());
                        out.extend(chars.next());
                    }
                    (Some(x), Some('\'')) => {
                        out.push(x);
                        out.push('\'');
                        chars.next();
                        chars.next();
                    }
                    _ => {}
                }
            }
            // a comment: the rest of the line is the user's words
            '/' if chars.peek() == Some(&'/') => {
                while let Some(&n) = chars.peek() {
                    if n == '\n' {
                        break;
                    }
                    out.push(n);
                    chars.next();
                }
            }
            '=' => {
                let mut look = chars.clone();
                if look.next() == Some(' ') && matches!(look.next(), Some('=') | Some('>')) {
                    chars.next();
                }
            }
            // and it breaks a long attribute inside an empty call: `key(\n\n)` back to `key()`
            '(' => {
                let mut look = chars.clone();
                let mut n = 0;
                while matches!(look.peek(), Some(c) if c.is_whitespace()) {
                    look.next();
                    n += 1;
                }
                if n > 0 && look.peek() == Some(&')') {
                    (0..n).for_each(|_| {
                        chars.next();
                    });
                }
            }
            _ => {}
        }
    }
    out
}

/// A PDA's `seeds = [...]` from its `accounts`, rewritten to run inside the instruction: an account
/// of the same block (`caller.key()`) becomes `ctx.accounts.caller.key()`.
fn signer_seeds(seeds: &[TokenTree], fields: &[String]) -> String {
    let mut out = vec![];
    for (i, t) in seeds.iter().enumerate() {
        let after_dot = i > 0 && is_punct(seeds.get(i - 1), '.');
        if let TokenTree::Ident(id) = t {
            if !after_dot && fields.iter().any(|a| id == a) {
                out.push(format!("ctx.accounts.{id}"));
                continue;
            }
        }
        out.push(t.to_string());
    }
    out.join(" ")
}

impl FnCx {
    fn item() -> Self {
        FnCx {
            table: String::new(),
            instruction: false,
            strip_logs: false,
            moves_money: false,
        }
    }
}

fn take_attrs(f: &[TokenTree]) -> (Vec<TokenTree>, Vec<TokenTree>) {
    let mut i = 0;
    let mut attrs = vec![];
    while is_punct(f.get(i), '#') && group_of(f.get(i + 1), Delimiter::Bracket).is_some() {
        attrs.push(f[i].clone());
        attrs.push(f[i + 1].clone());
        i += 2;
    }
    (attrs, f[i..].to_vec())
}

fn strip_vis(f: &[TokenTree]) -> Vec<TokenTree> {
    if is_ident(f.first(), "pub") {
        if group_of(f.get(1), Delimiter::Parenthesis).is_some() {
            return f[2..].to_vec();
        }
        return f[1..].to_vec();
    }
    f.to_vec()
}

fn ty_mentions(t: &[TokenTree], name: &str) -> bool {
    any_ident(t, &|s| s == name).is_some()
}

/// `Account<Feed>` -> `Account<'info, Feed>`, `Signer` -> `Signer<'info>`.
fn inject_info(t: &[TokenTree]) -> String {
    let mut out: Vec<TokenTree> = vec![];
    let mut i = 0;
    while i < t.len() {
        let tt = &t[i];
        out.push(tt.clone());
        if let TokenTree::Ident(id) = tt {
            let s = id.to_string();
            let after_path = is_punct(t.get(i + 1), ':');
            if INFO_TYPES.contains(&s.as_str()) && !after_path {
                if is_punct(t.get(i + 1), '<') {
                    out.push(t[i + 1].clone());
                    i += 2;
                    if !is_punct(t.get(i), '\'') {
                        out.extend(toks_of("'info,"));
                    }
                    continue;
                } else {
                    out.extend(toks_of("<'info>"));
                }
            }
        }
        if let TokenTree::Group(g) = tt {
            out.pop();
            let s = inject_info(&inner(g));
            let mut ng = Group::new(g.delimiter(), s.parse().unwrap_or_default());
            ng.set_span(g.span());
            out.push(TokenTree::Group(ng));
        }
        i += 1;
    }
    to_s(&out)
}
