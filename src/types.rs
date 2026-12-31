//! What a type written in the program is, before Rust reads it: through `type` aliases, `use .. as ..`, paths,
//! parentheses and lifetimes. The checks on accounts go by these names, so every way to write one has to be the same.
use crate::body;
use proc_macro2::{Delimiter, Group, Ident, TokenTree};
use std::collections::{HashMap, HashSet};

/// How many aliases deep a type is read, and how many tokens long.
const DEEP: usize = 16;
const LONG: usize = 4096;
/// How many tokens are looked at to read one: `type Two<T> = (T, T)` inside itself doubles each time.
const MANY: usize = 1 << 16;

/// Anchor's types that hold data of the program's: the last type between their `<` and `>`.
const HOLDS: [&str; 5] = [
    "Account",
    "InterfaceAccount",
    "AccountLoader",
    "LazyAccount",
    "Migration",
];

/// Anchor's other account types. What is between their `<` and `>` is not data.
const OTHER: [&str; 8] = [
    "Signer",
    "Program",
    "Interface",
    "SystemAccount",
    "UncheckedAccount",
    "AccountInfo",
    "Sysvar",
    "ProgramData",
];

#[derive(Default)]
pub struct Types {
    /// `type A = B;` and `use b as A;`, wherever they are. More than one, and it could be any of them.
    aliases: HashMap<String, Vec<Alias>>,
    /// The structs written as plain Rust, by the fields in them.
    structs: HashMap<String, Vec<Group>>,
    /// The structs without names for their fields: `struct Guard<'a>(&'a mut Loan);`.
    tuples: HashMap<String, Vec<Group>>,
    /// Every name inside each `struct`, `enum` and `union`, with what it is written for.
    within: HashMap<String, HashSet<String>>,
    /// The program's `account`s.
    accounts: HashSet<String>,
}

/// `type Held<'info, T> = Account<'info, T>;`
struct Alias {
    /// What it is given, lifetimes left out, each with what it is when it isn't given. Nothing for a `use .. as`, whose
    /// `<..>` is the other type's.
    takes: Option<Vec<(String, Vec<TokenTree>)>>,
    to: Vec<TokenTree>,
}

/// What one type comes to.
pub struct Real {
    /// The type with every alias read, and no paths or parentheses.
    pub ty: Vec<TokenTree>,
    /// A name in it that is given to more than one thing.
    pub torn: Option<String>,
    /// Not all of it could be read: it is too deep, or a macro or a trait says what it is.
    pub lost: bool,
    steps: usize,
}

/// What an account of some type holds.
pub enum Holds {
    /// This, one of the program's own or another crate's.
    Data(String),
    /// Nothing the checks look at: a signer, a program.
    Nothing,
    /// It is a list of accounts itself.
    Accounts(String),
}

fn is(t: Option<&TokenTree>, c: char) -> bool {
    matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

/// The name, without the `r#` it may be written with.
pub fn plain(i: &Ident) -> String {
    let s = i.to_string();
    s.strip_prefix("r#").map(str::to_string).unwrap_or(s)
}

fn word(t: Option<&TokenTree>) -> Option<String> {
    match t {
        Some(TokenTree::Ident(i)) => Some(plain(i)),
        _ => None,
    }
}

fn inner(g: &Group) -> Vec<TokenTree> {
    g.stream().into_iter().collect()
}

/// The names in a type, lifetimes left out.
pub fn names(ty: &[TokenTree]) -> Vec<String> {
    (ty.iter().enumerate())
        .filter(|(i, _)| !is(i.checked_sub(1).and_then(|i| ty.get(i)), '\''))
        .filter_map(|(_, t)| word(Some(t)))
        .collect()
}

/// Where the `<` that `tokens` start with is closed.
fn closed(tokens: &[TokenTree]) -> Option<usize> {
    let mut deep = 0;
    tokens.iter().enumerate().position(|(i, t)| {
        if is(Some(t), '<') {
            deep += 1;
        } else if is(Some(t), '>') && !is(i.checked_sub(1).and_then(|i| tokens.get(i)), '-') {
            deep -= 1;
        }
        deep == 0
    })
}

/// What is between a `<` and its `>`, cut at each comma, lifetimes left out.
fn given(tokens: &[TokenTree]) -> Vec<Vec<TokenTree>> {
    let mut all = vec![vec![]];
    let mut deep = 0;
    for (i, t) in tokens.iter().enumerate() {
        if is(Some(t), '<') {
            deep += 1;
        } else if is(Some(t), '>') && !is(i.checked_sub(1).and_then(|i| tokens.get(i)), '-') {
            deep -= 1;
        } else if deep == 0 && is(Some(t), ',') {
            all.push(vec![]);
            continue;
        }
        all.last_mut().expect("there is always one").push(t.clone());
    }
    all.retain(|a| !a.is_empty() && !is(a.first(), '\''));
    all
}

/// `to`, with each name that is given put in its place.
pub fn filled(to: &[TokenTree], names: &HashMap<&str, &[TokenTree]>) -> Vec<TokenTree> {
    let mut out = vec![];
    for (i, t) in to.iter().enumerate() {
        let life = is(i.checked_sub(1).and_then(|i| to.get(i)), '\'');
        match (t, word(Some(t)).and_then(|w| names.get(w.as_str()))) {
            (_, Some(new)) if !life => out.extend(new.iter().cloned()),
            (TokenTree::Group(g), _) => {
                let new = Group::new(g.delimiter(), filled(&inner(g), names).into_iter().collect());
                out.push(TokenTree::Group(new));
            }
            _ => out.push(t.clone()),
        }
    }
    out
}

impl Types {
    /// Reads what `tokens` declare, in modules, functions and macros too.
    pub fn learn(&mut self, tokens: &[TokenTree]) {
        for (i, t) in tokens.iter().enumerate() {
            if let TokenTree::Group(g) = t {
                self.learn(&inner(g));
                continue;
            }
            let (Some(kw), after) = (word(Some(t)), &tokens[i + 1..]) else {
                continue;
            };
            let to_end = || after.iter().take_while(|t| !is(Some(t), ';'));
            if let (true, Some(name)) = (["struct", "enum", "union"].contains(&kw.as_str()), word(after.first())) {
                let brace = |t: &&TokenTree| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace);
                let to = to_end().position(|t| brace(&t)).map_or(to_end().count(), |n| n + 1);
                let all = self.within.entry(name).or_default();
                body::words(after[1..to.max(1)].iter().cloned().collect(), all);
            }
            match kw.as_str() {
                "use" => self.brought(&to_end().cloned().collect::<Vec<_>>()),
                "type" => {
                    let all: Vec<TokenTree> = to_end().cloned().collect();
                    if let (Some(name), Some(at)) = (word(all.first()), equals(&all)) {
                        let takes = match closed(&all[1..at]) {
                            Some(end) if is(all.get(1), '<') => given(&all[2..1 + end]),
                            _ => vec![],
                        };
                        let one = |t: Vec<TokenTree>| {
                            let name = t.iter().find_map(|t| word(Some(t)).filter(|w| w != "const"))?;
                            Some((name, equals(&t).map(|n| t[n + 1..].to_vec()).unwrap_or_default()))
                        };
                        let takes = Some(takes.into_iter().filter_map(one).collect());
                        self.alias(name, takes, all[at + 1..].to_vec());
                    }
                }
                "struct" => {
                    let body = to_end().find_map(|t| match t {
                        TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => Some(g.clone()),
                        _ => None,
                    });
                    match (word(after.first()), body) {
                        (Some(name), Some(g)) => self.structs.entry(name).or_default().push(g),
                        (Some(name), None) => {
                            let list = to_end().find_map(|t| match t {
                                TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis => Some(g.clone()),
                                _ => None,
                            });
                            self.tuples.entry(name).or_default().extend(list);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    /// Where a `mod` is made the program by Anchor's own `#[program]`, whatever that is called here.
    pub fn programs(&self, tokens: &[TokenTree]) -> Option<Ident> {
        (tokens.iter().enumerate()).find_map(|(i, t)| {
            let TokenTree::Group(g) = t else { return None };
            let marks = g.delimiter() == Delimiter::Bracket && is(i.checked_sub(1).and_then(|i| tokens.get(i)), '#');
            if !marks {
                return self.programs(&inner(g));
            }
            // past any other attribute and `pub(crate)`, to the word the item starts with
            let item = tokens[i + 1..].iter().find_map(|t| match t {
                TokenTree::Ident(w) if w != "pub" => Some(w.clone()),
                _ => None,
            });
            let says = names(&self.real(&inner(g), &[]).ty);
            item.filter(|w| w == "mod" && says.iter().any(|n| n == "program"))
        })
    }

    /// One of the program's `account`s.
    pub fn account(&mut self, name: &str) {
        self.accounts.insert(name.to_string());
    }

    fn alias(&mut self, name: String, takes: Option<Vec<(String, Vec<TokenTree>)>>, to: Vec<TokenTree>) {
        let new = Alias { takes, to };
        let text = |a: &Alias| {
            let of = |t: &[TokenTree]| t.iter().map(|t| t.to_string()).collect::<Vec<_>>();
            let takes = a
                .takes
                .iter()
                .flatten()
                .map(|(n, t)| (n.clone(), of(t)))
                .collect::<Vec<_>>();
            (takes, of(&a.to))
        };
        let all = self.aliases.entry(name).or_default();
        if !all.iter().any(|a| text(a) == text(&new)) {
            all.push(new);
        }
    }

    /// `use state::{Loan as Debt, Vault};`
    fn brought(&mut self, list: &[TokenTree]) {
        for (i, t) in list.iter().enumerate() {
            match t {
                TokenTree::Group(g) => self.brought(&inner(g)),
                TokenTree::Ident(a) if a == "as" && i > 0 => {
                    if let (Some(name), Some(TokenTree::Ident(from))) = (word(list.get(i + 1)), list.get(i - 1)) {
                        if plain(from) != name {
                            self.alias(name, None, vec![list[i - 1].clone()]);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// What `ty` is. A name in `stays` is left as it is.
    pub fn real(&self, ty: &[TokenTree], stays: &[&str]) -> Real {
        let mut out = Real {
            ty: vec![],
            torn: None,
            lost: false,
            steps: 0,
        };
        self.walk(ty, stays, 0, &mut out);
        out
    }

    fn walk(&self, ty: &[TokenTree], stays: &[&str], depth: usize, out: &mut Real) {
        let mut i = 0;
        while i < ty.len() {
            out.steps += 1;
            if out.ty.len() >= LONG || out.steps >= MANY {
                out.lost = true;
                return;
            }
            let path = is(ty.get(i + 1), ':') && is(ty.get(i + 2), ':');
            match &ty[i] {
                TokenTree::Group(g) if matches!(g.delimiter(), Delimiter::Parenthesis | Delimiter::None) => {
                    self.walk(&inner(g), stays, depth, out);
                }
                TokenTree::Punct(p) if p.as_char() == '\'' => {
                    out.ty.extend(ty[i..].iter().take(2).cloned());
                    i += 1;
                }
                // the `::` in front of a path, or of a `<`
                TokenTree::Punct(p) if p.as_char() == ':' && is(ty.get(i + 1), ':') => i += 1,
                // `state::Loan` is the name at its end
                TokenTree::Ident(_) if path && matches!(ty.get(i + 3), Some(TokenTree::Ident(_))) => i += 2,
                TokenTree::Ident(id) => {
                    let name = plain(id);
                    let all = self.aliases.get(&name).filter(|_| !stays.contains(&name.as_str()));
                    let ways = all.map_or(0, Vec::len)
                        + self.structs.get(&name).map_or(0, Vec::len)
                        + usize::from(self.accounts.contains(&name));
                    if ways > 1 && !stays.contains(&name.as_str()) {
                        out.torn.get_or_insert(name.clone());
                    }
                    // `<Loan as Held>::Account`
                    out.lost |= name == "as" || (all.is_some() && depth >= DEEP);
                    match all {
                        Some(all) if depth < DEEP => {
                            let from = i + if path { 3 } else { 1 };
                            let end = Some(from)
                                .filter(|n| is(ty.get(*n), '<'))
                                .and_then(|n| closed(&ty[n..]));
                            let args = end.map(|n| given(&ty[from + 1..from + n])).unwrap_or_default();
                            for a in all {
                                let takes = a.takes.iter().flatten().enumerate();
                                let names = takes.map(|(n, (name, or))| {
                                    let new = args.get(n).map_or(or.as_slice(), |a| a.as_slice());
                                    (name.as_str(), new)
                                });
                                let names: HashMap<&str, &[TokenTree]> = names.collect();
                                // what isn't given and can't be left out is for Rust to find
                                out.lost |= names.values().any(|n| n.is_empty());
                                self.walk(&filled(&a.to, &names), stays, depth + 1, out);
                            }
                            if let (Some(n), true) = (end, all.iter().all(|a| a.takes.is_some())) {
                                i = from + n;
                            }
                        }
                        _ => out.ty.push(TokenTree::Ident(Ident::new(&name, id.span()))),
                    }
                }
                t => {
                    out.lost |= is(Some(t), '!');
                    out.ty.push(t.clone());
                }
            }
            i += 1;
        }
    }

    /// What an account of this type holds. `lists`: the program's own lists of accounts.
    pub fn holds(&self, real: &[TokenTree], lists: &HashSet<String>) -> Holds {
        let names = names(real);
        let mut heads = names.iter().skip_while(|n| *n == "Option" || *n == "Box");
        let Some(head) = heads.next() else {
            return Holds::Nothing;
        };
        if HOLDS.contains(&head.as_str()) {
            let mine = names
                .iter()
                .rev()
                .find(|n| self.accounts.contains(*n) || self.structs.contains_key(*n));
            return match mine.or(names.last().filter(|n| *n != head)) {
                Some(data) => Holds::Data(data.clone()),
                None => Holds::Nothing,
            };
        }
        if OTHER.contains(&head.as_str()) {
            return Holds::Nothing;
        }
        if lists.contains(head) || self.within.contains_key(head) {
            return Holds::Accounts(head.clone());
        }
        // another crate's own way to write `Account<Loan>`
        match names.iter().rev().find(|n| self.accounts.contains(*n)) {
            Some(data) => Holds::Data(data.clone()),
            None => Holds::Nothing,
        }
    }

    /// Every name a value of this type has in it somewhere, through the program's own types.
    pub fn deep(&self, ty: &[TokenTree]) -> HashSet<String> {
        let mut next = names(&self.real(ty, &[]).ty);
        let mut all = HashSet::new();
        while let Some(n) = next.pop() {
            if !all.insert(n.clone()) {
                continue;
            }
            for w in self.within.get(&n).into_iter().flatten() {
                next.push(w.clone());
                for a in self.aliases.get(w).into_iter().flatten() {
                    next.extend(names(&self.real(&a.to, &[]).ty));
                }
            }
        }
        all
    }

    /// The type of one field of a struct of the program's, when that struct is all `ty` is, `Self` in it read as what it
    /// stands for.
    pub fn field(&self, ty: &[TokenTree], name: &str) -> Option<Vec<TokenTree>> {
        let real = self.real(ty, &[]);
        let mut heads = names(&real.ty).into_iter().skip_while(|n| n == "mut" || n == "Box");
        let head = heads.next().filter(|_| real.torn.is_none())?;
        let at = name.parse::<usize>().ok();
        let list = match at {
            Some(_) => self.tuples.get(&head)?,
            None => self.structs.get(&head)?,
        };
        let [g] = list.as_slice() else { return None };
        let fields: syn::Fields = match at {
            Some(_) => syn::parse2::<syn::ItemStruct>(quote::quote!(struct A #g;)).ok()?.fields,
            None => syn::parse2::<syn::ItemStruct>(quote::quote!(struct A #g)).ok()?.fields,
        };
        let mut all = fields.into_iter().enumerate();
        let (_, f) = all.find(|(n, f)| at == Some(*n) || f.ident.as_ref().is_some_and(|i| plain(i) == name))?;
        Some(quote::ToTokens::to_token_stream(&f.ty).into_iter().collect())
    }

    /// Whether `name` is a `type` that is given others: `type Res<T> = Result<T, Error>;`.
    pub fn takes(&self, name: &str) -> bool {
        let takes = |a: &Alias| a.takes.as_ref().is_some_and(|t| !t.is_empty());
        self.aliases.get(name).is_some_and(|all| all.iter().any(takes))
    }

    /// Whether the program says what this name is.
    pub fn known(&self, name: &str) -> bool {
        self.within.contains_key(name) || self.accounts.contains(name)
    }

    /// The fields of one of the program's plain structs.
    pub fn fields(&self, name: &str) -> Option<&Group> {
        self.structs.get(name)?.first()
    }
}

/// Where the `=` of `type A<T = u8> = B` is.
fn equals(all: &[TokenTree]) -> Option<usize> {
    let mut deep = 0;
    all.iter().enumerate().position(|(i, t)| {
        match t {
            TokenTree::Punct(p) if p.as_char() == '<' => deep += 1,
            TokenTree::Punct(p) if p.as_char() == '>' && !is(i.checked_sub(1).and_then(|i| all.get(i)), '-') => {
                deep -= 1;
            }
            _ => {}
        }
        deep == 0 && is(Some(t), '=')
    })
}
