//! What a type written in the program is, before Rust reads it: through `type` aliases, `use .. as ..`, paths,
//! parentheses and lifetimes. The checks on accounts go by these names, so every way to write one has to be the same.
use crate::body;
use proc_macro2::{Delimiter, Group, Ident, TokenTree};
use std::collections::{HashMap, HashSet};

/// How many aliases deep a type is read, and how many tokens long.
const DEEP: usize = 16;
const LONG: usize = 4096;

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
    aliases: HashMap<String, Vec<Vec<TokenTree>>>,
    /// The structs written as plain Rust, by the fields in them.
    structs: HashMap<String, Vec<Group>>,
    /// The structs without names for their fields: `struct Guard<'a>(&'a mut Loan);`.
    tuples: HashMap<String, Vec<Group>>,
    /// Every name inside each `struct`, `enum` and `union`, with what it is written for.
    within: HashMap<String, HashSet<String>>,
    /// The program's `account`s.
    accounts: HashSet<String>,
}

/// What one type comes to.
pub struct Real {
    /// The type with every alias read, and no paths or parentheses.
    pub ty: Vec<TokenTree>,
    /// A name in it that is given to more than one thing.
    pub torn: Option<String>,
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
                        self.alias(name, all[at + 1..].to_vec());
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

    fn alias(&mut self, name: String, ty: Vec<TokenTree>) {
        let text = |t: &[TokenTree]| t.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        let all = self.aliases.entry(name).or_default();
        if !all.iter().any(|t| text(t) == text(&ty)) {
            all.push(ty);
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
                            self.alias(name, vec![list[i - 1].clone()]);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// What `ty` is. A name in `stays` is left as it is.
    pub fn real(&self, ty: &[TokenTree], stays: &[&str]) -> Real {
        let mut out = Real { ty: vec![], torn: None };
        self.walk(ty, stays, 0, &mut out);
        out
    }

    fn walk(&self, ty: &[TokenTree], stays: &[&str], depth: usize, out: &mut Real) {
        let mut i = 0;
        while i < ty.len() && out.ty.len() < LONG {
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
                    match all {
                        Some(all) if depth < DEEP => all.iter().for_each(|t| self.walk(t, stays, depth + 1, out)),
                        _ => out.ty.push(TokenTree::Ident(Ident::new(&name, id.span()))),
                    }
                }
                t => out.ty.push(t.clone()),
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
        if !OTHER.contains(&head.as_str()) && (lists.contains(head) || self.structs.contains_key(head)) {
            return Holds::Accounts(head.clone());
        }
        Holds::Nothing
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
                for t in self.aliases.get(w).into_iter().flatten() {
                    next.extend(names(&self.real(t, &[]).ty));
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
