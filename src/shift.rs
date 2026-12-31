//! SHI012: a left shift that can lose the top of a number.
//!
//! `x << n` throws away every bit it pushes past the top, and no overflow check sees it: Rust's
//! `overflow-checks` and `checked_shl` look at `n` and never at `x`. This follows how large each
//! value can be (its type, a cast, a mask, a bound the code checks first) and refuses a shift
//! unless the value is a constant or nothing can be lost.

use crate::body::{
    self, again, bare, bound, leaves, macro_args, macro_name, name_of, never, path_of, type_args, type_name, written,
    Func, Home,
};
use crate::diag::Diag;
use crate::types::{self, Types};
use proc_macro2::{Span, TokenStream, TokenTree};
use quote::ToTokens;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use syn::spanned::Spanned;
use syn::{BinOp, Block, Expr, Item, Lit, Member, Pat, Stmt, Type, UnOp};

/// What a type is given, as it is written, without lifetimes: `u8` of `Byte<'a, u8>`.
fn args(t: &Type) -> Vec<String> {
    let Type::Path(p) = t else { return vec![] };
    let Some(syn::PathArguments::AngleBracketed(a)) = p.path.segments.last().map(|s| &s.arguments) else {
        return vec![];
    };
    let some = a
        .args
        .iter()
        .filter(|a| !matches!(a, syn::GenericArgument::Lifetime(_)));
    some.map(text).collect()
}

/// Whether a pattern is for what went wrong: `Err(e)`.
fn says_err(p: &Pat) -> bool {
    match p {
        Pat::Paren(p) => says_err(&p.pat),
        Pat::Reference(r) => says_err(&r.pat),
        Pat::Or(o) => o.cases.iter().all(says_err),
        Pat::TupleStruct(t) => t.path.segments.last().is_some_and(|s| s.ident == "Err"),
        _ => false,
    }
}

/// Whether a block comes to `None`, so what is in the other `Option` is all there can be.
fn nothing(b: &Block) -> bool {
    matches!(b.stmts.last(), Some(Stmt::Expr(e, None)) if path_of(e).as_slice() == ["None"])
}

/// What the program declares, as far as the size of a number goes.
pub struct World<'a> {
    pub declared: Declared,
    /// `unit USDC = 6;`: each is a `u64`
    pub units: &'a HashMap<String, u8>,
    /// `accounts` name -> account name -> its type
    pub tables: HashMap<String, HashMap<String, Type>>,
    /// fn name -> each function called that
    pub returns: HashMap<String, Vec<&'a Func>>,
    /// The macros the program writes itself. What one of these does is in its body, whatever its name says.
    pub macros: Vec<MacroDef>,
    /// How many names deep a constant or an alias has been followed: one written in a circle stops.
    pub depth: Cell<u32>,
    /// How many loops deep it is in finding out what one gives, and how many it has walked for that.
    pub loops: Cell<(u32, u32)>,
    /// What each name for a type stands for.
    pub types: &'a Types,
    /// The other names a `use` gives things.
    pub uses: &'a body::Macros,
}

/// One of the program's functions, told apart by where it is.
#[derive(Clone, Copy)]
struct One<'a>(&'a Func);

impl PartialEq for One<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

/// The types and constants a program declares, by name, those in its modules too. Two of one name can be
/// told apart only by where they are used, which this doesn't follow: where they differ, it is `None`, unknown.
#[derive(Default)]
pub struct Declared {
    /// account or struct -> field -> its type
    fields: HashMap<String, HashMap<String, Option<Type>>>,
    /// enum -> what is in its variants: `Value.0` of `Value(u8)`
    cases: HashMap<String, HashMap<String, Option<Type>>>,
    /// struct, or `enum.Variant` -> how many it holds, for a pattern with `..` in it
    holds: HashMap<String, Option<usize>>,
    /// struct or enum -> what it is given: `T` of `struct Byte<T>`
    params: HashMap<String, Option<Vec<String>>>,
    /// And what each of those is when it is left out: `u8` of `struct Byte<T = u8>`.
    defaults: HashMap<String, Option<Vec<Option<TokenStream>>>>,
    aliases: HashMap<String, Option<Type>>,
    consts: HashMap<String, Option<(Type, Expr)>>,
    /// The traits the program writes, and for each type the ones it has an `impl` of.
    traits: HashSet<String>,
    enums: HashSet<String>,
    /// The names of `static mut`s, which anything can write.
    changing: HashSet<String>,
    /// The variants of every `enum` the program writes.
    variants: HashSet<String>,
    impls: HashMap<String, HashSet<String>>,
    /// type -> what each `impl .. for` it says a name of the trait's is: `Item` with `type Item = u8;`
    items: HashMap<String, HashMap<String, Option<Type>>>,
}

/// Traits from outside whose methods take no part in arithmetic, so a type with one still means its own methods.
const PLAIN: [&str; 14] = [
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Display",
    "Drop",
    "Eq",
    "From",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
    "TryFrom",
    "Space",
];

/// Keep `new` under `name`, or nothing when something else already has it.
fn keep<T>(all: &mut HashMap<String, Option<T>>, name: &str, new: T, text: impl Fn(&T) -> String) {
    match all.get_mut(name) {
        Some(old) => *old = old.take().filter(|o| text(o) == text(&new)),
        None => {
            all.insert(name.to_string(), Some(new));
        }
    }
}

fn text(t: &impl ToTokens) -> String {
    t.to_token_stream().to_string()
}

impl Declared {
    /// What a constant is set to.
    pub fn constant(&self, name: &str) -> Option<&Expr> {
        self.consts.get(name)?.as_ref().map(|(_, value)| value)
    }

    pub fn field(&mut self, data: &str, name: &str, ty: Type) {
        keep(self.fields.entry(data.to_string()).or_default(), name, ty, text);
    }

    fn given(&mut self, data: &str, to: &syn::Generics) {
        keep(&mut self.params, data, body::generics(to), |p| p.join(","));
        let unsaid = |p: &syn::GenericParam| match p {
            syn::GenericParam::Type(t) => Some(t.default.as_ref().map(|(_, d)| d.to_token_stream())),
            syn::GenericParam::Const(c) => Some(c.default.as_ref().map(|(_, d)| d.to_token_stream())),
            syn::GenericParam::Lifetime(_) => None,
        };
        let all = to.params.iter().filter_map(unsaid).collect();
        keep(&mut self.defaults, data, all, |d: &Vec<Option<TokenStream>>| {
            let each = d
                .iter()
                .map(|d| d.as_ref().map_or(String::new(), TokenStream::to_string));
            each.collect::<Vec<_>>().join(",")
        });
    }

    /// `_` for each type `data` is given: which ones isn't known.
    fn unknown(&self, data: &str) -> Vec<String> {
        let params = self.params.get(data).and_then(Option::as_ref);
        vec!["_".to_string(); params.map_or(0, Vec::len)]
    }

    /// What `data` is given where a type is written, with what is left out as the program says it is then: `Byte` is
    /// `Byte<u8>` with `struct Byte<T = u8>`. Only for a type somebody wrote. One that isn't known has `_` in it.
    fn whole(&self, data: &str, mut given: Vec<String>) -> Vec<String> {
        let all =
            (self.params.get(data).and_then(Option::as_ref)).zip(self.defaults.get(data).and_then(Option::as_ref));
        let Some((params, defaults)) = all.filter(|(p, d)| p.len() == d.len()) else {
            return given;
        };
        while given.len() < params.len() {
            let Some(unsaid) = defaults[given.len()].clone() else {
                break;
            };
            // `B = A` is what `A` is here
            let before: Vec<Vec<TokenTree>> = (given.iter())
                .map(|g| g.parse::<TokenStream>().map_or(vec![], |t| t.into_iter().collect()))
                .collect();
            let names = params.iter().map(String::as_str).zip(before.iter().map(Vec::as_slice));
            let unsaid = types::filled(&unsaid.into_iter().collect::<Vec<_>>(), &names.collect());
            given.push(unsaid.into_iter().collect::<TokenStream>().to_string());
        }
        given
    }

    pub fn alias(&mut self, name: &str, ty: Type) {
        keep(&mut self.aliases, name, ty, text);
    }

    /// A plain Rust item, and what a module has in it.
    pub fn item(&mut self, item: &Item) {
        match item {
            Item::Const(c) => {
                let new = (again(&*c.ty), again(&*c.expr));
                keep(&mut self.consts, &c.ident.to_string(), new, |(t, e)| text(t) + &text(e));
            }
            Item::Static(c) if matches!(c.mutability, syn::StaticMutability::Mut(_)) => {
                self.changing.insert(c.ident.to_string());
            }
            // one nobody can write to is as good as a constant
            Item::Static(c) if matches!(c.mutability, syn::StaticMutability::None) => {
                let new = (again(&*c.ty), again(&*c.expr));
                keep(&mut self.consts, &c.ident.to_string(), new, |(t, e)| text(t) + &text(e));
            }
            Item::Struct(s) => {
                let data = s.ident.to_string();
                self.fields.entry(data.clone()).or_default();
                self.given(&data, &s.generics);
                keep(&mut self.holds, &data, s.fields.len(), usize::to_string);
                for (i, f) in s.fields.iter().enumerate() {
                    // `struct Byte(u8)` calls its fields 0, 1 and so on
                    let name = f.ident.as_ref().map_or(i.to_string(), |n| n.to_string());
                    self.field(&data, &name, again(&f.ty));
                }
            }
            Item::Enum(e) => {
                self.enums.insert(e.ident.to_string());
                self.variants.extend(e.variants.iter().map(|v| v.ident.to_string()));
                // what is in a variant is kept as `Value.0`, which no field is called
                let data = e.ident.to_string();
                self.given(&data, &e.generics);
                for v in &e.variants {
                    keep(
                        &mut self.holds,
                        &format!("{data}.{}", v.ident),
                        v.fields.len(),
                        usize::to_string,
                    );
                    for (i, f) in v.fields.iter().enumerate() {
                        let name = f.ident.as_ref().map_or(i.to_string(), |n| n.to_string());
                        keep(
                            self.cases.entry(data.clone()).or_default(),
                            &format!("{}.{name}", v.ident),
                            again(&f.ty),
                            text,
                        );
                    }
                }
            }
            Item::Type(t) => self.alias(&t.ident.to_string(), again(&*t.ty)),
            Item::Trait(t) => {
                self.traits.insert(t.ident.to_string());
            }
            Item::Impl(i) => {
                let of = i.trait_.as_ref().and_then(|(path, _)| path.segments.last());
                if let (Some(of), Some(ty)) = (of.map(|s| s.ident.to_string()), type_name(&i.self_ty)) {
                    let items = self.items.entry(ty.clone()).or_default();
                    let mut names = body::generics(&i.generics);
                    names.push("Self".into());
                    for t in &i.items {
                        let syn::ImplItem::Type(t) = t else { continue };
                        let name = t.ident.to_string();
                        // `type Item = T;` is another one each time
                        match mentions_any(&t.ty, &names) {
                            true => drop(items.insert(name, None)),
                            false => keep(items, &name, again(&t.ty), text),
                        }
                    }
                    self.impls.entry(ty).or_default().insert(of);
                }
            }
            Item::Mod(m) => m.content.iter().flat_map(|c| &c.1).for_each(|i| self.item(i)),
            _ => {}
        }
    }
}

/// More names than this between a constant and its value, and the value is unknown.
const DEEP: u32 = 8;

/// A `char` is a number of up to 21 bits, and no other type is that wide.
const CHAR: u32 = 21;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Int {
    signed: bool,
    width: u32,
}

impl Int {
    fn named(s: &str) -> Option<Int> {
        let (signed, width) = match s {
            // `as u64` makes it 0 or 1
            "bool" => (false, 1),
            "char" => (false, CHAR),
            "u8" => (false, 8),
            "u16" => (false, 16),
            "u32" => (false, 32),
            // a Solana program's pointers are 64 bits
            "u64" | "usize" => (false, 64),
            "u128" => (false, 128),
            "i8" => (true, 8),
            "i16" => (true, 16),
            "i32" => (true, 32),
            "i64" | "isize" => (true, 64),
            "i128" => (true, 128),
            _ => return None,
        };
        Some(Int { signed, width })
    }

    /// Its largest value.
    fn max(self) -> u128 {
        if self.width == CHAR {
            return char::MAX.into();
        }
        u128::MAX >> (128 - self.width + u32::from(self.signed))
    }
}

/// How large a value can be.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Size {
    /// 0 to this.
    UpTo(u128),
    /// Anything a signed number of this many bits holds.
    Signed(u32),
}

/// The methods of a number that give one of the same type, and could give any of it.
#[rustfmt::skip]
const SAME: [&str; 62] = [
    "checked_abs", "checked_add_signed", "checked_add_unsigned", "checked_div_euclid", "checked_isqrt", "checked_neg",
    "checked_next_multiple_of", "checked_next_power_of_two", "checked_pow", "checked_shl", "checked_sub_signed",
    "checked_sub_unsigned", "div_ceil", "div_euclid", "isolate_highest_one", "isolate_lowest_one", "isqrt", "neg",
    "next_multiple_of", "next_power_of_two", "not", "pow", "reverse_bits", "rotate_left", "rotate_right",
    "saturating_abs", "saturating_add_signed", "saturating_add_unsigned", "saturating_neg", "saturating_pow",
    "saturating_sub_signed", "saturating_sub_unsigned", "signum", "strict_abs", "strict_add_signed",
    "strict_add_unsigned", "strict_div_euclid", "strict_neg", "strict_pow", "strict_shl", "strict_sub_signed",
    "strict_sub_unsigned", "swap_bytes", "to_ascii_lowercase", "to_ascii_uppercase", "to_be", "to_le",
    "unbounded_shl", "unbounded_shr", "wrapping_abs", "wrapping_add", "wrapping_add_signed", "wrapping_add_unsigned",
    "wrapping_div_euclid", "wrapping_mul", "wrapping_neg", "wrapping_pow", "wrapping_shl", "wrapping_shr",
    "wrapping_sub", "wrapping_sub_signed", "wrapping_sub_unsigned",
];

/// Those that say beside it whether it went round.
#[rustfmt::skip]
const WITH: [&str; 18] = [
    "borrowing_sub", "carrying_add", "overflowing_abs", "overflowing_add", "overflowing_add_signed",
    "overflowing_add_unsigned", "overflowing_div", "overflowing_div_euclid", "overflowing_mul", "overflowing_neg",
    "overflowing_pow", "overflowing_rem", "overflowing_rem_euclid", "overflowing_shl", "overflowing_shr",
    "overflowing_sub", "overflowing_sub_signed", "overflowing_sub_unsigned",
];

/// Those that answer yes or no.
#[rustfmt::skip]
const ASKS: [&str; 16] = [
    "eq_ignore_ascii_case", "is_ascii", "is_ascii_alphabetic", "is_ascii_alphanumeric", "is_ascii_control",
    "is_ascii_digit", "is_ascii_graphic", "is_ascii_hexdigit", "is_ascii_lowercase", "is_ascii_punctuation",
    "is_ascii_uppercase", "is_ascii_whitespace", "is_multiple_of", "is_negative", "is_positive", "is_power_of_two",
];

/// The rest that Rust's own numbers have, and that [`Walk::number`] answers one by one.
#[rustfmt::skip]
const APART: [&str; 18] = [
    "bit_width", "carrying_mul", "carrying_mul_add", "cast_signed", "cast_unsigned", "checked_signed_diff",
    "highest_one", "lowest_one", "strict_add", "strict_div", "strict_mul", "strict_rem", "strict_rem_euclid",
    "strict_shr", "strict_sub", "wrapping_rem_euclid", "checked_rem_euclid", "abs_diff",
];

/// Whether every number has it from Rust itself. None of them writes the number it is called on.
pub fn of_numbers(name: &str) -> bool {
    [&SAME[..], &WITH, &ASKS, &APART].iter().any(|l| l.contains(&name))
}

/// `u16::from_be_bytes(b)`: what makes one of a type out of something else.
const MAKES: [&str; 10] = [
    "default",
    "from_be",
    "from_be_bytes",
    "from_le",
    "from_le_bytes",
    "from_ne_bytes",
    "from_str",
    "from_str_radix",
    "max_value",
    "min_value",
];

/// What gives one piece of a list after another, each a list of the same.
#[rustfmt::skip]
const PIECES: [&str; 20] = [
    "array_chunks", "array_windows", "chunk_by", "chunk_by_mut", "chunks", "chunks_exact", "chunks_exact_mut",
    "chunks_mut", "rchunks", "rchunks_exact", "rchunks_exact_mut", "rchunks_mut", "rsplit", "rsplit_mut", "rsplitn",
    "split", "split_inclusive", "split_mut", "splitn", "windows",
];

/// What gives a list of the same: all of it, or some.
#[rustfmt::skip]
const SOME_OF_IT: [&str; 22] = [
    "as_array", "as_mut", "as_mut_array", "as_mut_slice", "as_ref", "as_slice", "each_mut", "each_ref", "first_chunk",
    "first_chunk_mut", "into_boxed_slice", "into_vec", "last_chunk", "last_chunk_mut", "leak", "make_contiguous",
    "repeat", "split_off", "strip_prefix", "strip_suffix", "to_owned", "to_vec",
];

/// What gives a list in two, both of them lists of the same.
#[rustfmt::skip]
const IN_TWO: [&str; 9] = [
    "as_slices", "split_at", "split_at_checked", "split_at_mut", "split_at_mut_checked", "split_first_chunk",
    "split_first_chunk_mut", "split_last_chunk", "split_last_chunk_mut",
];

/// The types that hold many of one type, and those that hold a value for each key.
const LISTS: [&str; 6] = ["Vec", "VecDeque", "BTreeSet", "BinaryHeap", "HashSet", "LinkedList"];
const MAPS: [&str; 2] = ["BTreeMap", "HashMap"];

/// The types of one number, or of anything, that is their only field: `Wrapping(x).0`.
const AROUND: [&str; 3] = ["Reverse", "Saturating", "Wrapping"];

/// The traits of what gives one after another, and the types some of them have: `vec::IntoIter<u8>`.
const GOES_OVER: [&str; 4] = ["DoubleEndedIterator", "ExactSizeIterator", "IntoIterator", "Iterator"];

/// The traits that lead to one other thing: `impl AsRef<[u8]>`.
const LEADS_TO: [&str; 2] = ["AsRef", "Deref"];
const ITERATORS: [&str; 3] = ["IntoIter", "Iter", "IterMut"];

/// The types that let what is in them be written through a `&`, and what gives it back. It is never known better than
/// by its type: `RefCell<u8>`.
const CELLS: [&str; 6] = ["Cell", "Mutex", "OnceCell", "OnceLock", "RefCell", "RwLock"];
#[rustfmt::skip]
const GIVES_BACK: [&str; 16] = [
    "borrow", "borrow_mut", "get", "get_mut", "into_inner", "lock", "read", "replace", "take", "try_borrow",
    "try_borrow_mut", "try_lock", "try_read", "try_write", "wait", "write",
];

/// What `NonZeroU8` holds.
fn nonzero(name: &str) -> Option<Int> {
    let of = name.strip_prefix("NonZero")?;
    Int::named(&of.to_lowercase()).filter(|_| of.starts_with(char::is_uppercase))
}

/// Whether a value is reached through a `&mut`, so that it can be written under a name that can't. It takes no part in
/// what a value is known to be: two that differ only here are the same.
#[derive(Clone, Copy, Debug, Default)]
struct Loose(bool);

impl PartialEq for Loose {
    fn eq(&self, _: &Loose) -> bool {
        true
    }
}

/// What is known about one value.
#[derive(Clone, Debug, Default, PartialEq)]
struct Known {
    int: Option<Int>,
    size: Option<Size>,
    /// Its exact value, when it is a constant this can work out.
    exact: Option<u128>,
    /// The same on every run: nothing a caller sends changes it.
    constant: bool,
    /// Never written again, so a bound checked once holds from there on.
    fixed: bool,
    loose: Loose,
    /// The account or struct it is, for its fields.
    data: Option<String>,
    /// What its type is given, as it is written: `u8` of `Byte<u8>`.
    given: Vec<String>,
    /// What one element is, for an array or a slice.
    item: Option<Box<Known>>,
    /// What a key is and what is kept under it, for a map. Apart from `item`, so that no map is taken for a list.
    map: Option<Box<(Known, Known)>>,
    /// What went into it, for what `collect` gives: its elements once it is written to be a `Vec`, and until then it
    /// may be anything.
    from: Option<Box<Known>>,
    /// A range, whose numbers may be unknown: `..2`.
    range: bool,
    /// What each part is, for a tuple.
    parts: Vec<Known>,
    /// What calling it gives, for a closure or a pointer to a function.
    gives: Option<Box<Known>>,
    /// What `Err` holds, for a `Result`. The rest is what `Ok` holds, and that is never taken for this. Kept only while
    /// it is sure to be of the outermost `Result`: what is taken out of one, or made by a method, has none.
    err: Option<Box<Known>>,
    /// Made empty, `Vec::new()`, so what is put in it later says what it holds.
    holds: Holds,
}

/// Whether it is a list or a set, or a map. That alone says nothing of a value in it, so one that is all unknown is the
/// same with it or without.
#[derive(Clone, Copy, Debug, Default)]
enum Holds {
    #[default]
    Unsaid,
    Each,
    Pairs,
    /// `None`
    One,
}

impl PartialEq for Holds {
    fn eq(&self, _: &Holds) -> bool {
        true
    }
}

/// What a type is given in two values of it, each as the one that says: `Byte { v: x }` or `Byte { v: 3 }`. Two that
/// say something else say nothing.
fn alike(one: Vec<String>, other: &[String]) -> Vec<String> {
    let both = one.into_iter().zip(other).map(|(a, b)| match (a.as_str(), b.as_str()) {
        ("_", _) => b.clone(),
        (_, "_") => a,
        _ if a == *b => a,
        _ => "_".to_string(),
    });
    both.collect()
}

/// Whether any of these names is in a type.
fn mentions_any<'n>(t: &Type, names: impl IntoIterator<Item = &'n String>) -> bool {
    let mut all = HashSet::new();
    body::words(t.to_token_stream(), &mut all);
    names.into_iter().any(|n| all.contains(n))
}

impl Known {
    /// Its type, as it would be written.
    fn written(&self) -> Option<TokenStream> {
        if let Some(name) = &self.data {
            let of = match self.given.is_empty() {
                true => name.clone(),
                false => format!("{name}<{}>", self.given.join(",")),
            };
            return of.parse().ok();
        }
        if let Some(i) = self.int {
            let name = format!("{}{}", if i.signed { 'i' } else { 'u' }, i.width);
            return name.parse().ok().filter(|_| Int::named(&name) == Some(i));
        }
        if !self.parts.is_empty() {
            let parts = self
                .parts
                .iter()
                .map(|p| p.written().unwrap_or_else(|| quote::quote!(_)));
            return Some(quote::quote!((#(#parts,)*)));
        }
        if let Some(pair) = &self.map {
            let [key, value] = [&pair.0, &pair.1].map(|k| k.written().unwrap_or_else(|| quote::quote!(_)));
            return Some(quote::quote!(HashMap<#key, #value>));
        }
        let one = self.item.as_ref()?.written()?;
        Some(quote::quote!(Vec<#one>))
    }

    fn of(int: Int) -> Known {
        let size = if int.signed {
            Size::Signed(int.width)
        } else {
            Size::UpTo(int.max())
        };
        Known {
            int: Some(int),
            size: Some(size),
            ..Known::default()
        }
    }

    /// A map from keys like the one to values like the other.
    fn pairs(key: Known, value: Known) -> Known {
        let pair = Some(Box::new((key, value)));
        Known {
            map: pair.filter(|p| **p != Default::default()),
            ..Known::default()
        }
    }

    /// One of a map as going over it gives it: `(key, value)`.
    fn pair(&self) -> Option<Known> {
        let (key, value) = self.map.as_deref()?.clone();
        Some(Known {
            parts: vec![key, value],
            ..Known::default()
        })
    }

    /// The key and the value of a map, or of what one is made from: a list of pairs.
    fn both(&self) -> [Known; 2] {
        let from = || self.item.as_ref().or(self.from.as_ref()).map(|i| (**i).clone());
        match self.pair().or_else(from).map(|p| p.parts).as_deref() {
            Some([key, value]) => [key.clone(), value.clone()],
            _ => Default::default(),
        }
    }

    fn exactly(v: u128, int: Option<Int>) -> Known {
        Known {
            int,
            size: Some(Size::UpTo(v)),
            exact: Some(v),
            constant: true,
            ..Known::default()
        }
    }

    /// Whether it is one value that something is known of, and not a list.
    fn single(&self) -> bool {
        self.int.is_some() || self.size.is_some() || self.data.is_some() || !self.parts.is_empty()
    }

    /// The same behind a `&mut`.
    fn behind(self) -> Known {
        Known {
            loose: Loose(true),
            ..self
        }
    }

    /// What a method that ends in `_mut` gives: one `&mut`, or a few of them, as `split_first_mut` does.
    fn each_behind(mut self) -> Known {
        self.parts = self.parts.into_iter().map(Known::behind).collect();
        self.behind()
    }

    /// A part of something behind a `&mut` is behind it too: `let [a, b] = pair;`.
    fn part_of(mut self, all: &Known) -> Known {
        self.loose = Loose(self.loose.0 || all.loose.0);
        self
    }

    /// A copy of it, or what is behind the reference.
    fn copy(mut self) -> Known {
        self.loose = Loose(false);
        self
    }

    /// What was in it, or what a method made of it: no longer the `Result` it was.
    fn taken_out(mut self) -> Known {
        self.err = None;
        self
    }

    /// What its `Err` holds.
    fn error(&self) -> Known {
        let err = self.err.as_deref().cloned().unwrap_or_default();
        err.part_of(self)
    }

    /// All that is left once it can be written again: its type.
    fn widest(&self) -> Known {
        Known {
            data: self.data.clone(),
            given: self.given.clone(),
            item: self.item.as_ref().map(|i| Box::new(i.widest())),
            map: self.map.as_ref().map(|p| Box::new((p.0.widest(), p.1.widest()))),
            parts: self.parts.iter().map(Known::widest).collect(),
            gives: self.gives.as_ref().map(|g| Box::new(g.widest())),
            err: self.err.as_ref().map(|e| Box::new(e.widest())),
            holds: self.holds,
            range: self.range,
            loose: self.loose,
            ..self.int.map(Known::of).unwrap_or_default()
        }
    }

    /// One or the other, whichever branch ran.
    fn or(self, other: Known) -> Known {
        let number = match (self.max(), other.max(), self.int.or(other.int)) {
            (Some(a), Some(b), int) => Known::at_most(int, Some(a.max(b))),
            (_, _, int @ Some(_)) if self.size.is_some() && other.size.is_some() => {
                Known::within(int, self.bits().max(other.bits()))
            }
            _ => Known::default(),
        };
        let parts = match self.parts.len() == other.parts.len() {
            true => (self.parts.into_iter().zip(other.parts))
                .map(|(a, b)| a.or(b))
                .collect(),
            false => vec![],
        };
        Known {
            data: self.data.filter(|d| Some(d) == other.data.as_ref()),
            given: alike(self.given, &other.given),
            item: self.item.zip(other.item).map(|(a, b)| Box::new(a.or(*b))),
            map: (self.map.zip(other.map)).map(|(a, b)| Box::new((a.0.or(b.0), a.1.or(b.1)))),
            parts,
            gives: self.gives.zip(other.gives).map(|(a, b)| Box::new(a.or(*b))),
            err: self.err.zip(other.err).map(|(a, b)| Box::new(a.or(*b))),
            range: self.range && other.range,
            loose: Loose(self.loose.0 || other.loose.0),
            ..number
        }
    }

    /// How many bits it takes as a signed number, whichever way its sign goes.
    fn bits(&self) -> Option<u32> {
        Some(match self.size? {
            Size::UpTo(m) => (128 - m.leading_zeros()).max(1) + 1,
            Size::Signed(n) => n,
        })
    }

    /// A signed number of this many bits. More than the type holds stops the program, so the type is the limit.
    fn within(int: Option<Int>, bits: Option<u32>) -> Known {
        match (int, bits) {
            // a number with no type written on it yet, `-100`, has none here either
            (_, Some(n)) if int.is_none_or(|i| i.signed && n < i.width) => Known {
                int,
                size: Some(Size::Signed(n.max(2))),
                ..Known::default()
            },
            _ => int.map(Known::of).unwrap_or_default(),
        }
    }

    fn max(&self) -> Option<u128> {
        match self.size {
            Some(Size::UpTo(m)) => Some(m),
            _ => None,
        }
    }

    /// Its type, and at most `max`.
    fn at_most(int: Option<Int>, max: Option<u128>) -> Known {
        let Some(m) = max else {
            return int.map(Known::of).unwrap_or_default();
        };
        // more than the type holds stops the program (`overflow-checks`), so the type is the limit
        let m = int.map_or(m, |i| m.min(i.max()));
        Known {
            int,
            size: Some(Size::UpTo(m)),
            ..Known::default()
        }
    }
}

/// Whether there is a `return` in it, so that its last value isn't all it can give.
fn returns(tokens: proc_macro2::TokenStream) -> bool {
    tokens.into_iter().any(|t| match t {
        proc_macro2::TokenTree::Ident(i) => i == "return",
        proc_macro2::TokenTree::Group(g) => returns(g.stream()),
        _ => false,
    })
}

/// A block that ends in `return b;`, as one that ends in `b`.
fn last_given(block: &syn::ExprBlock) -> syn::ExprBlock {
    let mut block: syn::ExprBlock = body::again(block);
    if let Some(syn::Stmt::Expr(Expr::Return(_), _)) = block.block.stmts.last() {
        if let Some(syn::Stmt::Expr(Expr::Return(r), _)) = block.block.stmts.pop() {
            block.block.stmts.extend(r.expr.map(|e| syn::Stmt::Expr(*e, None)));
        }
    }
    block
}

/// A `bool`: 0 or 1 once it is cast.
fn yes_or_no() -> Known {
    Int::named("bool").map(Known::of).unwrap_or_default()
}

/// How a shift is written, and so what stops the program.
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// `<<` and `checked_shl`: a shift as wide as the type fails.
    Stops,
    /// `wrapping_shl`, `overflowing_shl`, `unchecked_shl`: it goes on with some other shift.
    GoesOn,
}

fn shl_method(name: &str) -> Option<How> {
    match name {
        // `Shl::shl(x, 64)` and `x.shl(64)` are `x << 64`
        "shl" | "shl_assign" | "checked_shl" | "strict_shl" => Some(How::Stops),
        "wrapping_shl" | "overflowing_shl" | "unchecked_shl" | "unbounded_shl" => Some(How::GoesOn),
        _ => None,
    }
}

/// A macro written in the program: `macro_rules! name { .. }`, or one called where an item goes.
pub struct MacroDef {
    /// Its name, or none for a call.
    pub name: Option<String>,
    pub tokens: TokenStream,
    pub home: Home,
}

/// Every macro an item writes or calls outside a function's body.
pub fn macros(item: &Item, module: &[String], out: &mut Vec<MacroDef>) {
    let mut add = |name: Option<String>, m: &syn::Macro| {
        out.push(MacroDef {
            name,
            tokens: m.tokens.clone(),
            home: Home {
                ty: None,
                module: module.to_vec(),
            },
        })
    };
    match item {
        Item::Macro(m) => add(m.ident.as_ref().map(|i| i.to_string()), &m.mac),
        Item::Impl(i) => i.items.iter().for_each(|i| {
            if let syn::ImplItem::Macro(m) = i {
                add(None, &m.mac)
            }
        }),
        Item::Trait(t) => t.items.iter().for_each(|i| {
            if let syn::TraitItem::Macro(m) = i {
                add(None, &m.mac)
            }
        }),
        Item::Mod(m) => {
            let inside = [module, &[m.ident.to_string()]].concat();
            m.content
                .iter()
                .flat_map(|c| &c.1)
                .for_each(|i| macros(i, &inside, out));
        }
        _ => {}
    }
}

/// Whether `<<` or one of its methods is anywhere in here, and where.
fn shift_in(tokens: &TokenStream) -> Option<Span> {
    let all: Vec<TokenTree> = tokens.clone().into_iter().collect();
    let less = |t: Option<&TokenTree>| matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == '<');
    all.iter().enumerate().find_map(|(i, t)| match t {
        TokenTree::Group(g) => shift_in(&g.stream()),
        TokenTree::Ident(n) => shl_method(&n.to_string()).map(|_| n.span()),
        TokenTree::Punct(p) => {
            let joint = p.spacing() == proc_macro2::Spacing::Joint;
            (p.as_char() == '<' && joint && less(all.get(i + 1))).then(|| p.span())
        }
        _ => None,
    })
}

/// A macro's body with each `$name` a name nothing is known about, and `$(..)` once.
fn plain(tokens: TokenStream) -> TokenStream {
    let mut out: Vec<TokenTree> = vec![];
    let mut all = tokens.into_iter().peekable();
    while let Some(t) = all.next() {
        match t {
            TokenTree::Punct(p) if p.as_char() == '$' => match all.next() {
                Some(TokenTree::Ident(i)) if i == "crate" => out.push(TokenTree::Ident(i)),
                Some(TokenTree::Ident(i)) => out.push(TokenTree::Ident(proc_macro2::Ident::new(
                    &format!("unknown_{i}"),
                    i.span(),
                ))),
                Some(TokenTree::Group(g)) => {
                    out.extend(plain(g.stream()));
                    // `,*`, `;+`, `*`
                    while let Some(TokenTree::Punct(p)) = all.next() {
                        if matches!(p.as_char(), '*' | '+' | '?') {
                            break;
                        }
                    }
                }
                other => out.extend(other),
            },
            TokenTree::Group(g) => {
                let mut inner = proc_macro2::Group::new(g.delimiter(), plain(g.stream()));
                inner.set_span(g.span());
                out.push(TokenTree::Group(inner));
            }
            t => out.push(t),
        }
    }
    out.into_iter().collect()
}

/// A number as it is written.
fn literal(l: &Lit) -> Known {
    match l {
        Lit::Int(i) => match i.base10_parse::<u128>() {
            Ok(v) => Known::exactly(v, Int::named(i.suffix())),
            Err(_) => Known::default(),
        },
        Lit::Byte(b) => Known::exactly(b.value().into(), Int::named("u8")),
        Lit::Bool(b) => Known::exactly(b.value.into(), Int::named("bool")),
        Lit::Char(c) => Known::exactly(c.value().into(), Int::named("char")),
        _ => Known::default(),
    }
}

struct Walk<'w> {
    world: &'w World<'w>,
    accounts: HashMap<String, Known>,
    scopes: Vec<HashMap<String, Known>>,
    out: Vec<Diag>,
    /// Where the function it walks is written.
    home: Home,
    /// The loops and named blocks it is in, the innermost last.
    inside: Vec<Inside>,
    /// It is in what a macro is given, where `b = x` may only name an argument: `msg!("{b}", b = x)`.
    given: bool,
}

/// A loop or a named block, and the type of what a `break` takes out of it.
struct Inside {
    name: Option<String>,
    looped: bool,
    gives: Known,
}

/// What Solana's and Anchor's own types hold, as far as a program reads them.
pub const BUILT_IN: [(&str, &str, &str); 6] = [
    ("Clock", "slot", "u64"),
    ("Clock", "epoch", "u64"),
    ("Clock", "unix_timestamp", "i64"),
    ("TokenAccount", "amount", "u64"),
    ("Mint", "supply", "u64"),
    ("Mint", "decimals", "u8"),
];

/// SHI012 over every function.
pub fn check(funcs: &[Func], world: &World) -> Vec<Diag> {
    let mut out = vec![];
    let walk = |home: &Home| Walk {
        world,
        accounts: HashMap::new(),
        scopes: vec![HashMap::new()],
        out: vec![],
        home: home.clone(),
        inside: vec![],
        given: false,
    };
    for m in &world.macros {
        let mut w = walk(&m.home);
        w.defined(m.name.is_some(), &m.tokens);
        out.append(&mut w.out);
    }
    for f in funcs {
        let mut w = walk(&f.home);
        if let Some(table) = f.table.as_ref().and_then(|t| world.tables.get(t)) {
            w.accounts = table.iter().map(|(name, t)| (name.clone(), w.typed(t))).collect();
        }
        let mine = f.mine(&HashMap::new());
        if let Some(s) = &f.self_ty {
            let unsaid = || Known {
                data: Some(s.clone()),
                given: world.declared.unknown(s),
                ..Known::default()
            };
            // of `impl Byte<u8>` its `T` is a `u8`, and of `impl<T> Byte<T>` anything
            let me = mine.as_ref().map(|t| w.typed(t));
            let me = me.filter(|k| k.data.as_ref() == Some(s)).unwrap_or_else(unsaid);
            w.scopes[0].insert("self".into(), me);
        }
        for (p, t) in &f.params {
            // `other: &Self`
            let known = match mine.as_ref().filter(|_| mentions_any(t, [&"Self".to_string()])) {
                Some(me) => w.typed_with(t, &HashMap::from([("Self".to_string(), me.to_token_stream())])),
                None => w.handed(t, &f.bounds),
            };
            w.bind(p, known);
        }
        w.block(&f.block);
        out.append(&mut w.out);
    }
    out
}

/// `a` as a multiple of some whole number: `8 * i` is one of 8, `56 - 8 * i` too.
fn step(e: &Expr) -> u128 {
    fn gcd(a: u128, b: u128) -> u128 {
        if b == 0 {
            a
        } else {
            gcd(b, a % b)
        }
    }
    match bare(e) {
        Expr::Lit(l) => match &l.lit {
            Lit::Int(i) => i.base10_parse().unwrap_or(1),
            _ => 1,
        },
        Expr::Cast(c) => step(&c.expr),
        Expr::Binary(b) => match b.op {
            BinOp::Mul(_) => step(&b.left).saturating_mul(step(&b.right)),
            BinOp::Add(_) | BinOp::Sub(_) => gcd(step(&b.left), step(&b.right)),
            _ => 1,
        },
        _ => 1,
    }
}

/// Which of the `all` there are each pattern is for. Those after a `..` are counted from the end.
fn places(patterns: &syn::punctuated::Punctuated<Pat, syn::Token![,]>, all: Option<usize>) -> Vec<Option<usize>> {
    let rest = patterns.iter().position(|p| matches!(p, Pat::Rest(_)));
    (0..patterns.len())
        .map(|i| place(i, patterns.len(), rest, all))
        .collect()
}

/// Which of the `all` there are the one at `i` is for, of `len` with a `..` at `rest`.
fn place(i: usize, len: usize, rest: Option<usize>, all: Option<usize>) -> Option<usize> {
    match rest {
        Some(r) if i == r => None,
        Some(r) if i > r => (all? + i).checked_sub(len),
        _ => Some(i),
    }
}

impl Walk<'_> {
    fn bind(&mut self, p: &Pat, known: Known) {
        match p {
            Pat::Ident(i) if i.subpat.is_none() => {
                let known = if i.mutability.is_some() {
                    known.widest()
                } else {
                    Known {
                        fixed: !known.loose.0,
                        ..known
                    }
                };
                self.scopes.last_mut().unwrap().insert(i.ident.to_string(), known);
            }
            // n @ 0..=255
            Pat::Ident(i) => {
                let sub = i.subpat.as_ref().map(|(_, p)| &**p);
                let known = match (sub.and_then(|p| self.at_most(p)), known.max()) {
                    (Some(m), Some(now)) => Known {
                        size: Some(Size::UpTo(now.min(m))),
                        ..known
                    },
                    _ => known,
                };
                if let Some(p) = sub {
                    self.bind(p, known.clone());
                }
                let known = if i.mutability.is_some() {
                    known.widest()
                } else {
                    Known {
                        fixed: !known.loose.0,
                        ..known
                    }
                };
                self.scopes.last_mut().unwrap().insert(i.ident.to_string(), known);
            }
            Pat::Type(t) => {
                let said = self.typed_as(&t.ty, &known);
                let known = match (said.int, known.size) {
                    // a value that fits what is written: keep how large it can be
                    (Some(_), Some(_)) => Known {
                        int: said.int,
                        err: said.err.clone(),
                        ..known
                    }
                    .part_of(&said),
                    (None, _) if said == Known::default() => known,
                    _ => said,
                };
                self.bind(&t.pat, known);
            }
            Pat::Paren(x) => self.bind(&x.pat, known),
            Pat::Reference(r) => self.bind(&r.pat, known.copy()),
            // Byte(x, y)
            Pat::TupleStruct(t) if self.is_of(&t.path, &known) => {
                let all = known.data.as_ref().and_then(|d| self.world.declared.holds.get(d));
                for (p, i) in t.elems.iter().zip(places(&t.elems, all.copied().flatten())) {
                    let part = i.map(|i| self.field(&known, &i.to_string()).part_of(&known));
                    self.bind(p, part.unwrap_or_default());
                }
            }
            // Byte::Value(x)
            Pat::TupleStruct(t) if self.case(&t.path, &known).is_some() => {
                let (of, case) = self.case(&t.path, &known).expect("just seen");
                let name = format!("{}.{case}", of.data.as_deref().unwrap_or_default());
                let all = self.world.declared.holds.get(&name).copied().flatten();
                for (p, i) in t.elems.iter().zip(places(&t.elems, all)) {
                    let part = i.map(|i| self.field(&of, &format!("{case}.{i}")).part_of(&known));
                    self.bind(p, part.unwrap_or_default());
                }
            }
            // Some(x), Ok(x): a value and an `Option` of it are not told apart
            Pat::TupleStruct(t) if t.elems.len() == 1 => {
                let case = t.path.segments.last().map(|s| s.ident.to_string());
                let inside = match case.as_deref() {
                    Some("Some") => known,
                    Some("Ok") => known.taken_out(),
                    Some("Err") => known.error(),
                    _ => Known::default(),
                };
                self.bind(&t.elems[0], inside);
            }
            Pat::Tuple(t) if !known.parts.is_empty() => {
                for (p, i) in t.elems.iter().zip(places(&t.elems, Some(known.parts.len()))) {
                    let part = i.and_then(|i| known.parts.get(i)).cloned();
                    self.bind(p, part.unwrap_or_default().part_of(&known));
                }
            }
            // Byte::A(v) | Byte::B(v): each gives the same names, and which of them it was isn't known
            Pat::Or(o) => {
                let mut all: Option<HashMap<String, Known>> = None;
                for p in &o.cases {
                    let mut here = self.aside();
                    here.bind(p, known.clone());
                    let now = here.scopes.pop().unwrap_or_default();
                    all = Some(match all {
                        None => now,
                        Some(all) => (all.into_iter())
                            .map(|(n, a)| {
                                let b = now.get(&n).cloned().unwrap_or_default();
                                let fixed = a.fixed && b.fixed;
                                (n, if a == b { a } else { Known { fixed, ..a.or(b) } })
                            })
                            .collect(),
                    });
                }
                self.scopes.last_mut().unwrap().extend(all.unwrap_or_default());
            }
            // [a, b, rest @ ..]: what is in the list, and `rest` is a list of the same
            Pat::Slice(l) => {
                for p in &l.elems {
                    match p {
                        Pat::Rest(_) => {}
                        Pat::Ident(i) if i.subpat.as_ref().is_some_and(|(_, p)| matches!(**p, Pat::Rest(_))) => {
                            let rest = known.widest();
                            self.scopes.last_mut().unwrap().insert(i.ident.to_string(), rest);
                        }
                        p => {
                            let one = known.item.as_deref().cloned().unwrap_or_default();
                            self.bind(p, one.part_of(&known))
                        }
                    }
                }
            }
            // Byte { v }: each name has its field's type
            Pat::Struct(s) if self.case(&s.path, &known).is_some() => {
                let (of, case) = self.case(&s.path, &known).expect("just seen");
                for f in &s.fields {
                    let name = f.member.to_token_stream();
                    self.bind(&f.pat, self.field(&of, &format!("{case}.{name}")).part_of(&known));
                }
            }
            Pat::Struct(s) if self.is_of(&s.path, &known) => {
                for f in &s.fields {
                    let name = match &f.member {
                        Member::Named(m) => m.to_string(),
                        Member::Unnamed(i) => i.index.to_string(),
                    };
                    self.bind(&f.pat, self.field(&known, &name).part_of(&known));
                }
            }
            _ => {
                let mut names = vec![];
                bound(p, &mut names);
                let scope = self.scopes.last_mut().unwrap();
                scope.extend(names.into_iter().map(|(n, _)| (n, Known::default())));
            }
        }
    }

    /// The largest number this pattern lets through, when it says.
    fn at_most(&self, p: &Pat) -> Option<u128> {
        match p {
            Pat::Paren(p) => self.at_most(&p.pat),
            Pat::Lit(l) => literal(&l.lit).exact,
            Pat::Or(o) => o
                .cases
                .iter()
                .map(|p| self.at_most(p))
                .reduce(|a, b| Some(a?.max(b?)))?,
            Pat::Range(r) => {
                let end = self.known(r.end.as_deref()?).exact?;
                match r.limits {
                    syn::RangeLimits::HalfOpen(_) => end.checked_sub(1),
                    syn::RangeLimits::Closed(_) => Some(end),
                }
            }
            Pat::Ident(i) => self.at_most(&i.subpat.as_ref()?.1),
            _ => None,
        }
    }

    /// What is true in one arm of a `match` on `on`: the names it binds, and how large a value gets there.
    /// `aloud`: with what is wrong in its guard said.
    fn arm(&mut self, a: &syn::Arm, on: &Expr, known: &Known, aloud: bool) {
        let (pat, guard) = match &a.pat {
            Pat::Guard(g) => (&*g.pat, Some(&*g.guard)),
            p => (p, None),
        };
        if let Some(m) = self.at_most(pat) {
            self.cap(on, m);
        }
        let known = match says_err(pat) {
            true => self.held(on, pat),
            false => known.clone(),
        };
        self.bind(pat, known);
        if let Some(g) = guard {
            if aloud {
                self.expr(g);
            } else {
                self.lets(g);
            }
            self.narrow(g, true);
        }
    }

    /// The same place, to find out what is true there without saying anything about it.
    fn aside(&self) -> Walk<'_> {
        Walk {
            world: self.world,
            accounts: self.accounts.clone(),
            scopes: self.scopes.iter().cloned().chain([HashMap::new()]).collect(),
            out: vec![],
            home: self.home.clone(),
            inside: vec![],
            given: self.given,
        }
    }

    /// The smaller of two, or the larger.
    fn between(&self, a: &Known, b: &Known, least: bool) -> Known {
        match (a.max(), b.max()) {
            (Some(x), Some(y)) => Known::at_most(a.int.or(b.int), Some(if least { x.min(y) } else { x.max(y) })),
            _ if a.size.is_some() && b.size.is_some() => Known::within(a.int.or(b.int), a.bits().max(b.bits())),
            _ => a.widest(),
        }
    }

    /// The `enum` a pattern's path is of, and which variant it names: by the path, or by what the value is.
    fn case(&self, path: &syn::Path, known: &Known) -> Option<(Known, String)> {
        let cases = &self.world.declared.cases;
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let (last, before) = names.split_last()?;
        let of = match before.last() {
            Some(s) if s == "Self" => self.home.ty.clone(),
            Some(s) => Some(s.clone()),
            None => known.data.clone(),
        };
        let of = match of.filter(|o| cases.contains_key(o)) {
            Some(of) => of,
            // `B::Value(x)`, with another name for the enum
            None => known.data.clone().filter(|o| cases.contains_key(o))?,
        };
        let value = match known.data.as_ref() == Some(&of) {
            true => known.clone(),
            false => Known {
                data: Some(of),
                ..Known::default()
            },
        };
        Some((value, last.clone()))
    }

    /// Whether a pattern's path names the type this value is known to have, and not a variant of an `enum`.
    fn is_of(&self, path: &syn::Path, known: &Known) -> bool {
        let last = path.segments.last().map(|s| s.ident.to_string());
        let mine = last.as_deref() == Some("Self") && self.home.ty == known.data;
        known.data.is_some() && (last == known.data || mine)
    }

    fn typed(&self, t: &Type) -> Known {
        match t {
            Type::Reference(r) if r.mutability.is_some() => return self.typed(&r.elem).behind(),
            Type::Reference(r) => return self.typed(&r.elem).copy(),
            Type::Paren(p) => return self.typed(&p.elem),
            Type::Tuple(t) => {
                return Known {
                    parts: t.elems.iter().map(|t| self.typed(t)).collect(),
                    ..Known::default()
                }
            }
            Type::Array(syn::TypeArray { elem, .. }) | Type::Slice(syn::TypeSlice { elem, .. }) => {
                return Known {
                    item: Some(Box::new(self.typed(elem))),
                    ..Known::default()
                }
            }
            // fn(u8) -> u8, &dyn Fn(u8) -> u8, impl Fn(u8) -> u8
            Type::FnPtr(f) => return self.gives(&f.output),
            Type::ImplTrait(syn::TypeImplTrait { bounds, .. })
            | Type::TraitObject(syn::TypeTraitObject { bounds, .. }) => {
                return self.promised(bounds);
            }
            _ => {}
        }
        if let Some(k) = self.item_of(t) {
            return k;
        }
        let Some(name) = self.type_name(t) else {
            return Known::default();
        };
        // `Res<u8>`, with `type Res<T> = Result<T, Error>;`
        if self.world.types.takes(&name) {
            let real = self
                .world
                .types
                .real(&t.to_token_stream().into_iter().collect::<Vec<_>>(), &[]);
            let whole = real.torn.is_none() && !real.lost;
            return match syn::parse2::<Type>(real.ty.into_iter().collect()) {
                Ok(t) if whole => self.deeper(|| self.typed(&t)).unwrap_or_default(),
                _ => Known::default(),
            };
        }
        if let Some(mut k) = self.named_type(&name) {
            if k.data.as_ref() == Some(&name) {
                k.given = self.world.declared.whole(&name, args(t));
            }
            return k;
        }
        match (name.as_str(), type_args(t).last()) {
            // a range gives one after another, and `Pubkey` is 32 bytes to whoever reads it
            (list, Some(_)) if LISTS.contains(&list) => Self::many(self.typed(type_args(t)[0])),
            (map, Some(_)) if MAPS.contains(&map) => match type_args(t).as_slice() {
                [key, value, ..] => Known::pairs(self.typed(key), self.typed(value)),
                _ => Known::default(),
            },
            ("Range" | "RangeInclusive" | "RangeFrom" | "RangeTo", Some(inner)) => Known {
                range: true,
                ..Self::many(self.typed(inner))
            },
            // a number that is never 0 is known as the number it is
            ("NonZero", Some(inner)) => self.typed(inner),
            (name, None) if nonzero(name).is_some() => nonzero(name).map(Known::of).unwrap_or_default(),
            (name, Some(inner)) if AROUND.contains(&name) => Known {
                parts: vec![self.typed(inner)],
                ..Known::default()
            },
            (name, Some(inner)) if CELLS.contains(&name) => Known {
                data: Some(name.to_string()),
                parts: vec![self.typed(inner)],
                ..Known::default()
            },
            // over a map it gives pairs, which only two types say
            ("IterMut", Some(inner)) if type_args(t).len() == 1 => Self::many(self.typed(inner).behind()),
            (all, Some(inner)) if ITERATORS.contains(&all) && type_args(t).len() == 1 => Self::many(self.typed(inner)),
            ("Pubkey", None) => Self::many(Int::named("u8").map(Known::of).unwrap_or_default()),
            (
                "Option" | "Result" | "Box" | "Rc" | "Arc" | "Account" | "AccountLoader" | "InterfaceAccount"
                | "Sysvar" | "Cow" | "Ref" | "RefMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard",
                Some(_),
            ) => {
                let args = type_args(t);
                if name != "Result" {
                    return self.typed(args[args.len() - 1]);
                }
                Known {
                    err: args.get(1).map(|e| Box::new(self.typed(e))),
                    ..self.typed(args[0])
                }
            }
            _ => Known::default(),
        }
    }

    /// What a function is handed: by its type, or by what a type it leaves to its caller has to be.
    fn handed(&self, t: &Type, bounds: &[(String, syn::TypeParamBound)]) -> Known {
        match t {
            Type::Reference(r) if r.mutability.is_some() => self.handed(&r.elem, bounds).behind(),
            Type::Reference(r) => self.handed(&r.elem, bounds).copy(),
            Type::Path(p) if p.path.get_ident().is_some_and(|i| bounds.iter().any(|(n, _)| i == n)) => {
                self.promised(bounds.iter().filter(|(n, _)| p.path.is_ident(n)).map(|(_, b)| b))
            }
            _ => self.typed(t),
        }
    }

    /// What a trait says of whatever has it: what a function gives, or what an iterator gives one after another.
    fn promised<'b>(&self, bounds: impl IntoIterator<Item = &'b syn::TypeParamBound>) -> Known {
        let one = bounds.into_iter().find_map(|b| {
            let syn::TypeParamBound::Trait(t) = b else {
                return None;
            };
            let last = t.path.segments.last()?;
            match &last.arguments {
                syn::PathArguments::Parenthesized(a)
                    if ["Fn", "FnMut", "FnOnce"].contains(&&*last.ident.to_string()) =>
                {
                    Some(self.gives(&a.output))
                }
                syn::PathArguments::AngleBracketed(a) if GOES_OVER.contains(&&*last.ident.to_string()) => {
                    let item = a.args.iter().find_map(|a| match a {
                        syn::GenericArgument::AssocType(a) if a.ident == "Item" => Some(&a.ty),
                        _ => None,
                    });
                    item.map(|t| Self::many(self.typed(t)))
                }
                // `x.as_ref()` of an `impl AsRef<[u8]>` is a `[u8]`, and `*x` of an `impl Deref<Target = u8>` is a `u8`
                syn::PathArguments::AngleBracketed(a) if LEADS_TO.contains(&&*last.ident.to_string()) => {
                    a.args.iter().find_map(|a| match a {
                        syn::GenericArgument::AssocType(a) if a.ident == "Target" => Some(self.typed(&a.ty)),
                        syn::GenericArgument::Type(t) => Some(self.typed(t)),
                        _ => None,
                    })
                }
                _ => None,
            }
        });
        one.unwrap_or_default()
    }

    /// Something that gives this when it is called.
    fn gives(&self, output: &syn::ReturnType) -> Known {
        Known {
            gives: match output {
                syn::ReturnType::Type(_, t) => Some(Box::new(self.typed(t))),
                syn::ReturnType::Default => None,
            },
            ..Known::default()
        }
    }

    /// What a type says, with each `_` in it as it is in the value: `Vec<_>`.
    fn typed_as(&self, t: &Type, value: &Known) -> Known {
        let one = || {
            value
                .item
                .as_ref()
                .or(value.from.as_ref())
                .map(|i| (**i).clone().taken_out())
                .unwrap_or_default()
        };
        match t {
            Type::Infer(_) => value.clone(),
            Type::Paren(p) => self.typed_as(&p.elem, value),
            Type::Reference(r) if r.mutability.is_some() => self.typed_as(&r.elem, value).behind(),
            Type::Reference(r) => self.typed_as(&r.elem, value),
            Type::Tuple(t) if t.elems.len() == value.parts.len() => Known {
                parts: (t.elems.iter().zip(&value.parts))
                    .map(|(t, k)| self.typed_as(t, k))
                    .collect(),
                ..Known::default()
            },
            Type::Array(syn::TypeArray { elem, .. }) | Type::Slice(syn::TypeSlice { elem, .. }) => {
                Self::many(self.typed_as(elem, &one()))
            }
            _ => match (self.type_name(t).as_deref(), type_args(t).as_slice()) {
                (Some(list), [inner, ..]) if LISTS.contains(&list) && self.named_type(list).is_none() => Known {
                    holds: Holds::Each,
                    ..Self::many(self.typed_as(inner, &one()))
                },
                (Some(map), [key, of, ..]) if MAPS.contains(&map) && self.named_type(map).is_none() => {
                    let [k, v] = value.both();
                    Known {
                        holds: Holds::Pairs,
                        ..Known::pairs(self.typed_as(key, &k), self.typed_as(of, &v))
                    }
                }
                (Some("Option" | "Box" | "Rc" | "Arc"), [inner, ..]) => self.typed_as(inner, value),
                (Some("Result"), [inner, rest @ ..]) => Known {
                    err: rest.first().map(|e| Box::new(self.typed_as(e, &value.error()))),
                    ..self.typed_as(inner, &value.clone().taken_out())
                },
                _ => self.typed(t),
            },
        }
    }

    /// The type a call is given between `::<` and `>`: `bytes.collect::<Vec<u8>>()`.
    fn asked(&self, m: &syn::ExprMethodCall, value: &Known) -> Known {
        let first = m.turbofish.as_ref().and_then(|t| {
            t.args.iter().find_map(|a| match a {
                syn::GenericArgument::Type(t) => Some(t),
                _ => None,
            })
        });
        first.map(|t| self.typed_as(t, value)).unwrap_or_default()
    }

    /// What Rust calls it, where a `use` gives a name of its library another: `Vec` for `Bytes`, after
    /// `use std::vec::Vec as Bytes`. Not where the program has something else by either name.
    fn library(&self, name: &str) -> Option<String> {
        let own = |n: &str| self.world.types.takes(n) || self.world.returns.contains_key(n);
        if own(name) || self.named_type(name).is_some() {
            return None;
        }
        let real = self.world.uses.standard(&[name.to_string()])?.pop()?;
        let free = !own(&real) && (Int::named(&real).is_some() || self.named_type(&real).is_none());
        (free && real != name).then_some(real)
    }

    /// The last name of a path type, as Rust has it.
    fn type_name(&self, t: &Type) -> Option<String> {
        let name = type_name(t)?;
        Some(self.library(&name).unwrap_or(name))
    }

    /// A path, starting with what Rust calls it.
    fn real(&self, mut path: Vec<String>) -> Vec<String> {
        if let Some(name) = path.first().filter(|_| path.len() > 1).and_then(|n| self.library(n)) {
            path[0] = name;
        }
        path
    }

    fn named_type(&self, name: &str) -> Option<Known> {
        if let Some(i) = Int::named(name) {
            return Some(Known::of(i));
        }
        if name == "Bps" || self.world.units.contains_key(name) {
            return Int::named("u64").map(Known::of);
        }
        let declared = &self.world.declared;
        if declared.fields.contains_key(name) || declared.cases.contains_key(name) {
            return Some(Known {
                data: Some(name.to_string()),
                given: declared.unknown(name),
                ..Known::default()
            });
        }
        let alias = self.world.declared.aliases.get(name)?.as_ref()?;
        self.deeper(|| self.typed(alias))
    }

    /// What `Self::Item`, `Byte::Item` or `<Byte as Packs>::Item` is, by the `impl` that says so. It is never some other
    /// type of the program's called `Item`.
    fn item_of(&self, t: &Type) -> Option<Known> {
        let Type::Path(p) = t else { return None };
        let name = p.path.segments.last()?.ident.to_string();
        let of = match (&p.qself, p.path.segments.len()) {
            (Some(q), _) => type_name(&q.ty)?,
            (None, 2) => p.path.segments[0].ident.to_string(),
            _ => return None,
        };
        // a module is in small letters, whatever name it was brought in under: `use std::primitive as P;`
        let real = self
            .world
            .uses
            .standard(std::slice::from_ref(&of))
            .and_then(|p| p.last().cloned());
        if p.qself.is_none() && !real.as_ref().unwrap_or(&of).starts_with(char::is_uppercase) {
            return None;
        }
        let of = if of == "Self" { self.home.ty.clone()? } else { of };
        let to = self.world.declared.items.get(&of).and_then(|i| i.get(&name));
        let to = to.and_then(Option::as_ref);
        Some(to.and_then(|t| self.deeper(|| self.typed(t))).unwrap_or_default())
    }

    /// `f`, unless it is already too many names deep.
    fn deeper(&self, f: impl FnOnce() -> Known) -> Option<Known> {
        let depth = &self.world.depth;
        if depth.get() >= DEEP {
            return None;
        }
        depth.set(depth.get() + 1);
        let k = f();
        depth.set(depth.get() - 1);
        Some(k)
    }

    fn local(&self, name: &str) -> Option<&Known> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    fn field(&self, base: &Known, name: &str) -> Known {
        let declared = &self.world.declared;
        let find = |d: &String| {
            let all = if name.contains('.') {
                &declared.cases
            } else {
                &declared.fields
            };
            Some((all.get(d)?.get(name)?.as_ref()?, declared.params.get(d)))
        };
        let Some((ty, params)) = base.data.as_ref().and_then(find) else {
            return Known::default();
        };
        let params = params.and_then(Option::as_ref).filter(|p| !p.is_empty());
        let Some(params) = params else {
            return self.typed(ty);
        };
        // `v: T` in a `Byte<u8>` is a `u8`
        let known = params.len() == base.given.len();
        let given = params.iter().enumerate().map(|(i, p)| {
            let new = base.given.get(i).filter(|_| known).and_then(|g| g.parse().ok());
            (p.clone(), new.unwrap_or_else(|| quote::quote!(_)))
        });
        self.typed_with(ty, &given.collect())
    }

    /// `a.b` where `a` is an account of the instruction, as `get!(a.b)` reads it.
    fn account_field(&self, e: &Expr) -> Known {
        match bare(e) {
            Expr::Field(f) => {
                let base = name_of(&f.base).and_then(|n| self.accounts.get(&n).cloned());
                match (&f.member, base) {
                    (Member::Named(m), Some(b)) => self.field(&b, &m.to_string()),
                    _ => Known::default(),
                }
            }
            Expr::Path(_) => name_of(e)
                .and_then(|n| self.accounts.get(&n).cloned())
                .unwrap_or_default(),
            _ => Known::default(),
        }
    }

    /// One element of what is gone over, with its place in front when `enumerate` counts them.
    fn element(&self, over: &Expr) -> Known {
        let (item, counted) = self.each(over);
        if !counted {
            return item;
        }
        let place = Int::named("usize").map(Known::of).unwrap_or_default();
        Known {
            parts: vec![place, item],
            ..Known::default()
        }
    }

    /// One of what a `for` goes over. Over a `&mut` to a list, each is behind it too.
    fn gone_over(&self, over: &Expr) -> Known {
        let one = self.element(over);
        match bare(over) {
            Expr::MethodCall(_) => one,
            _ => one.part_of(&self.known(over)),
        }
    }

    /// What a closure is called with by the method it is handed to, as its argument number `place`.
    fn called_with(&self, m: &syn::ExprMethodCall, place: usize) -> Vec<Known> {
        let name = m.method.to_string();
        let recv = self.known(&m.receiver);
        if self.own(&name, recv.int.is_some()) {
            return vec![];
        }
        let one = || self.one(&m.receiver);
        match name.as_str() {
            "retain" if recv.map.is_some() => {
                let [key, value] = recv.widest().both();
                vec![key, value.behind()]
            }
            "and_modify" => vec![recv.widest().behind()],
            // of a `Result`: what went wrong
            "map_or_else" if place == 0 => vec![recv.error().widest()],
            "unwrap_or_else" | "or_else" | "map_err" | "is_err_and" | "inspect_err" => vec![recv.error().widest()],
            "map" | "for_each" | "filter" | "any" | "all" | "inspect" | "map_or" | "map_or_else" | "and_then"
            | "is_some_and" | "is_ok_and" | "filter_map" | "find_map" | "flat_map" | "find" | "rfind" | "position"
            | "rposition" | "take_while" | "skip_while" | "min_by_key" | "max_by_key" | "map_while"
            | "map_or_default" | "is_none_or" | "next_if" | "retain" => vec![one()],
            // what it is handed can be written
            "retain_mut" | "pop_if" | "take_if" => vec![one().widest().behind()],
            "min_by" | "max_by" => vec![one(), one()],
            // the first is what the last round gave
            "reduce" => vec![one().widest(), one()],
            "try_for_each" | "partition" => vec![one()],
            "scan" if place == 1 => vec![
                m.args
                    .first()
                    .map(|a| self.known(a).widest())
                    .unwrap_or_default()
                    .behind(),
                one(),
            ],
            "fold" | "try_fold" | "rfold" | "try_rfold" => vec![
                m.args.first().map(|a| self.known(a).widest()).unwrap_or_default(),
                one(),
            ],
            _ => vec![],
        }
    }

    /// One element of what a loop goes over, and whether `enumerate` counts them.
    fn each(&self, e: &Expr) -> (Known, bool) {
        if let Expr::MethodCall(m) = bare(e) {
            match m.method.to_string().as_str() {
                own if self.own(own, false) => return (Known::default(), false),
                // what it goes over can be written on the way
                "iter_mut" => return (self.element(&m.receiver).widest().behind(), false),
                "into_iter" => return (self.gone_over(&m.receiver), false),
                "keys" | "into_keys" | "values" | "into_values" | "values_mut" => {
                    let [key, value] = self.known(&m.receiver).both();
                    let one = match m.method.to_string().as_str() {
                        "keys" | "into_keys" => key,
                        "values_mut" => value.widest().behind(),
                        _ => value,
                    };
                    return (one, false);
                }
                "range_mut" => return (self.element(&m.receiver).widest().behind(), false),
                "copied" | "cloned" => {
                    let (one, counted) = self.each(&m.receiver);
                    return (one.copy(), counted);
                }
                "iter" | "rev" | "skip" | "take" | "filter" | "step_by" | "peekable" | "skip_while" | "take_while"
                | "fuse" | "drain" | "range" | "inspect" | "cycle" | "by_ref" => return self.each(&m.receiver),
                // each one is a list of the same
                name if PIECES.contains(&name) => {
                    let one = self.known(&m.receiver).widest();
                    return (if name.ends_with("_mut") { one.behind() } else { one }, false);
                }
                "zip" if m.args.len() == 1 => {
                    let parts = vec![self.element(&m.receiver), self.element(&m.args[0])];
                    let both = Known {
                        parts,
                        ..Known::default()
                    };
                    return (both, false);
                }
                "bytes" => return (Int::named("u8").map(Known::of).unwrap_or_default(), false),
                "chars" => return (Int::named("char").map(Known::of).unwrap_or_default(), false),
                "chain" if m.args.len() == 1 => {
                    return (self.element(&m.receiver).or(self.element(&m.args[0])), false);
                }
                "flat_map" if m.args.len() == 1 => {
                    return (self.mapped(m).item.map(|i| *i).unwrap_or_default(), false);
                }
                "flatten" if m.args.is_empty() => {
                    let one = self.element(&m.receiver);
                    let within = one.item.as_ref().map(|i| (**i).clone());
                    return (within.unwrap_or_else(|| one.taken_out()), false);
                }
                _ if self.maps(m) => return (self.mapped(m), false),
                "enumerate" => return (self.each(&m.receiver).0, true),
                _ => {}
            }
        }
        let all = self.known(e);
        if let Some(pair) = all.pair() {
            return (pair, false);
        }
        match all.item {
            Some(one) => (*one, false),
            // nothing goes over a number, so it is an `Option` of one
            None if all.int.is_some() => (all.taken_out(), false),
            None => (Known::default(), false),
        }
    }

    /// What a block comes to: its last value, with the names it gave on the way and what it made sure of.
    fn last(&self, b: &Block) -> Known {
        let Some((Stmt::Expr(end, None), before)) = b.stmts.split_last() else {
            return Known::default();
        };
        if before.is_empty() {
            return self.known(end);
        }
        let mut here = self.aside();
        here.constants(b);
        for s in before {
            match s {
                Stmt::Local(l) => here.local_is(l),
                Stmt::Macro(m) => here.required(&m.mac),
                Stmt::Expr(Expr::Macro(m), _) => here.required(&m.mac),
                Stmt::Expr(Expr::Assign(a), _) => here.assigned(a),
                Stmt::Expr(Expr::MethodCall(m), _) => here.filled(m),
                Stmt::Expr(Expr::If(i), _) if i.else_branch.is_none() && leaves(&i.then_branch) => {
                    here.narrow(&i.cond, false);
                }
                _ => {}
            }
        }
        here.known(end)
    }

    /// The type of what a `break` takes out of a loop or a named block. Rust has them all be of one type, so the first
    /// one that is known says it. How large the value is isn't followed.
    fn taken_from(&self, label: Option<&syn::Label>, looped: bool, b: &Block) -> Known {
        // each one inside another is walked twice as often, so after this many the rest are left unknown
        let (deep, so_far) = self.world.loops.get();
        if so_far >= 64 {
            return Known::default();
        }
        self.world.loops.set((deep + 1, so_far + 1));
        let mut here = self.aside();
        here.enter(label, looped, |me| me.block(b));
        let walked = self.world.loops.get().1;
        self.world.loops.set((deep, if deep == 0 { 0 } else { walked }));
        here.inside.pop().map(|i| i.gives).unwrap_or_default()
    }

    /// Walks a loop or a named block, and leaves what a `break` takes out of it at the end of `inside`.
    fn enter(&mut self, label: Option<&syn::Label>, looped: bool, walk: impl FnOnce(&mut Self)) {
        let depth = self.inside.len();
        self.inside.push(Inside {
            name: label.map(|l| l.name.ident.to_string()),
            looped,
            gives: Known::default(),
        });
        walk(self);
        self.inside.truncate(depth + 1);
    }

    /// The names a `let` gives.
    fn local_is(&mut self, l: &syn::Local) {
        let known = l.init.as_ref().map(|i| self.held(&i.expr, &l.pat)).unwrap_or_default();
        self.bind(&l.pat, known);
    }

    /// `b = x`, `(b, c) = x`: a name is of one type for as long as it lives, so what is put in it later says what
    /// `let b;` left out.
    fn assigned(&mut self, a: &syn::ExprAssign) {
        if !self.given {
            self.put(&a.left, self.known(&a.right));
        }
    }

    /// What `to` is, from a value put in it. How large that value is isn't kept: another branch may put a larger one.
    fn put(&mut self, to: &Expr, value: Known) {
        match bare(to) {
            Expr::Path(p) => {
                let Some(name) = p.path.get_ident().map(ToString::to_string) else {
                    return;
                };
                let Some(now) = self.scopes.iter_mut().rev().find_map(|s| s.get_mut(&name)) else {
                    return;
                };
                let fixed = now.fixed;
                let holds = match now.holds {
                    Holds::Unsaid => value.holds,
                    Holds::One if !matches!(value.holds, Holds::Unsaid) => value.holds,
                    said => said,
                };
                now.fixed = false;
                if *now == Known::default() {
                    *now = value.widest();
                }
                now.fixed = fixed && !now.loose.0;
                now.holds = holds;
            }
            Expr::Tuple(t) if !value.parts.is_empty() => {
                let rest = t.elems.iter().position(|e| matches!(e, Expr::Range(_)));
                for (i, e) in t.elems.iter().enumerate() {
                    if let Some(part) = place(i, t.elems.len(), rest, Some(value.parts.len())) {
                        self.put(e, value.parts.get(part).cloned().unwrap_or_default().part_of(&value));
                    }
                }
            }
            Expr::Array(l) => {
                for e in &l.elems {
                    self.put(e, value.item.as_deref().cloned().unwrap_or_default().part_of(&value));
                }
            }
            _ => {}
        }
    }

    /// `bs.push(x)`, `m.insert(k, v)`: a list or a map made empty holds what is put in it, all of one type. How large
    /// that is isn't kept: the next may be larger.
    fn filled(&mut self, m: &syn::ExprMethodCall) {
        let name = m.method.to_string();
        let Some(list) = name_of(&m.receiver).filter(|_| matches!(bare(&m.receiver), Expr::Path(_))) else {
            return;
        };
        let holds = self.local(&list).map(|k| k.holds).unwrap_or_default();
        if self.given || self.own(&name, false) {
            return;
        }
        let args: Vec<&Expr> = m.args.iter().collect();
        let (key, one) = match (holds, name.as_str(), args.as_slice()) {
            (Holds::Pairs, "insert", [k, v]) => (self.known(k), self.known(v)),
            (Holds::Each, "push" | "push_back" | "push_front" | "insert", [x])
            | (Holds::Each, "insert" | "resize", [_, x]) => (Known::default(), self.known(x)),
            (Holds::Each, "extend_from_slice" | "append", [x]) => {
                (Known::default(), self.known(x).item.map(|i| *i).unwrap_or_default())
            }
            (Holds::Each, "extend", [x]) => (Known::default(), self.gone_over(x).copy()),
            (Holds::Pairs, "extend", [x]) => {
                let [k, v] = self.known(x).both();
                (k.copy(), v.copy())
            }
            (Holds::One, _, _) => match self.put_in(m) {
                Some(one) => (Known::default(), one),
                None => return,
            },
            _ => return,
        };
        let Some(now) = self.scopes.iter_mut().rev().find_map(|s| s.get_mut(&list)) else {
            return;
        };
        let first = |was: Known, new: Known| if was == Known::default() { new.widest() } else { was };
        match holds {
            Holds::Each if now.item.is_none() => now.item = Self::many(one.widest()).item,
            Holds::Pairs => {
                let [k, v] = now.both();
                now.map = Known::pairs(first(k, key), first(v, one)).map;
            }
            Holds::One if *now == Known::default() => {
                *now = Known {
                    loose: now.loose,
                    holds: now.holds,
                    ..one.widest()
                }
            }
            _ => {}
        }
    }

    /// What a method puts in an `Option`.
    fn put_in(&self, m: &syn::ExprMethodCall) -> Option<Known> {
        let one = m.args.first().filter(|_| m.args.len() == 1)?;
        match m.method.to_string().as_str() {
            "insert" | "get_or_insert" | "replace" => Some(self.known(one).widest()),
            "get_or_insert_with" => Some(self.unasked(one).widest()),
            _ => None,
        }
    }

    /// Whether it gives one value after another, which [`Reader::each`] can follow: `bytes.iter()`.
    fn goes_over(&self, m: &syn::ExprMethodCall) -> bool {
        let name = m.method.to_string();
        let fits = match name.as_str() {
            "iter" | "iter_mut" | "into_iter" | "rev" | "peekable" | "enumerate" | "bytes" | "chars" | "fuse"
            | "keys" | "into_keys" | "values" | "into_values" | "values_mut" => m.args.is_empty(),
            "drain" => m.args.len() <= 1,
            // of an `Option` in another it is what is in both
            "flatten" => m.args.is_empty() && !self.known(&m.receiver).single(),
            // two `Option`s make one of both
            "zip" => m.args.len() == 1 && self.known(&m.receiver).int.is_none(),
            "skip" | "take" | "step_by" | "skip_while" | "take_while" | "chain" | "flat_map" | "range"
            | "range_mut" => m.args.len() == 1,
            name => PIECES.contains(&name),
        };
        fits && !self.own(&name, false)
    }

    /// Whether it takes one out of a list or an iterator. `max` with nothing in it is of a list, not of two numbers.
    fn picks(&self, m: &syn::ExprMethodCall) -> bool {
        let name = m.method.to_string();
        let fits = match name.as_str() {
            "min" | "max" | "first" | "last" | "first_mut" | "last_mut" | "pop" | "next" | "next_back" | "peek"
            | "peek_mut" | "pop_front" | "pop_back" | "front" | "back" | "front_mut" | "back_mut" | "pop_first"
            | "pop_last" | "first_key_value" | "last_key_value" => m.args.is_empty(),
            "find" | "rfind" | "min_by" | "max_by" | "min_by_key" | "max_by_key" | "nth" | "nth_back" | "remove"
            | "swap_remove" | "get_key_value" | "remove_entry" | "pop_if" | "next_if" | "next_if_eq" => {
                m.args.len() == 1
            }
            "get" | "get_mut" => m.args.first().is_some_and(|a| !self.spans(a)),
            _ => false,
        };
        fits && !self.own(&name, false)
    }

    /// Whether it is a range, so that `get` gives a list and not one of it: `0..8`, or a name for one.
    fn spans(&self, e: &Expr) -> bool {
        let known = self.known(e);
        known.range || known.item.is_some()
    }

    /// What a method gives, from what it is called on. On its own because it is long, and `known` goes deep.
    fn called_on(&self, m: &syn::ExprMethodCall) -> Known {
        let name = m.method.to_string();
        let recv = self.known(&m.receiver);
        match name.as_str() {
            own if self.own(own, recv.int.is_some()) => self.method_gives(&recv, m),
            "err" | "unwrap_err" | "expect_err" | "into_err" => self.error_of(&m.receiver),
            // still the `Result` it was
            "as_ref" | "as_mut" | "clone" | "copied" | "cloned" | "to_owned" | "inspect" | "inspect_err" => Known {
                err: recv.err.clone(),
                ..self.made_from(m, recv)
            },
            _ => self.made_from(m, recv).taken_out(),
        }
    }

    /// What one of Rust's own methods makes of what it is called on.
    fn made_from(&self, m: &syn::ExprMethodCall, recv: Known) -> Known {
        let arg = m.args.first().map(|a| self.known(a)).unwrap_or_default();
        if let Some(pair) = &recv.map {
            match m.method.to_string().as_str() {
                "get" | "get_mut" | "remove" | "insert" => return pair.1.widest(),
                "entry" => return pair.1.widest().behind(),
                _ => {}
            }
        }
        if let (Some(of), [held]) = (&recv.data, recv.parts.as_slice()) {
            let name = m.method.to_string();
            if CELLS.contains(&of.as_str()) && GIVES_BACK.contains(&name.as_str()) {
                return held.widest();
            }
        }
        // the first thing put in it says what it is
        if let (Holds::One, true) = (recv.holds, recv == Known::default()) {
            if let Some(one) = self.put_in(m) {
                return one;
            }
        }
        let place = || Int::named("usize").map(Known::of).unwrap_or_default();
        match m.method.to_string().as_str() {
            // what is kept under a key, by its `entry`
            "or_insert" | "or_insert_with" | "or_insert_with_key" | "or_default" | "and_modify" => recv.widest(),
            "filter" | "inspect" | "inspect_err" | "by_ref" | "cycle" | "unwrap" | "expect" | "ok_or"
            | "ok_or_else" | "map_err" | "unwrap_or_default" => recv,
            "clone" | "copied" | "cloned" | "to_owned" => recv.copy(),
            "collect" | "partition" => {
                let all = Known {
                    from: recv.item,
                    ..Known::default()
                };
                let given = match m.turbofish {
                    Some(_) => self.asked(m, &all),
                    None => all,
                };
                match m.method == "collect" {
                    true => given,
                    false => Known {
                        parts: vec![given; 2],
                        ..Known::default()
                    },
                }
            }
            // of an `Option` of a pair, which is taken for the pair
            "unzip" if recv.parts.len() == 2 => recv.widest(),
            // of pairs: one list of what is first in each, and one of what is second
            "unzip" => {
                let written: Vec<&Type> = (m.turbofish.iter().flat_map(|t| &t.args))
                    .filter_map(|a| match a {
                        syn::GenericArgument::Type(t) => Some(t),
                        _ => None,
                    })
                    .collect();
                let parts = recv.both().into_iter().enumerate().map(|(i, one)| {
                    let all = Known {
                        from: Some(Box::new(one)),
                        ..Known::default()
                    };
                    match written.get(i + 2) {
                        Some(t) => self.typed_as(t, &all),
                        None => all,
                    }
                });
                Known {
                    parts: parts.collect(),
                    ..Known::default()
                }
            }
            // the number they give is not one of those gone over
            "sum" | "product" | "parse" => self.asked(m, &Known::default()),
            "into" => Known {
                size: recv.size,
                ..Known::default()
            },
            // of a `NonZeroU8`
            "get" if m.args.is_empty() && recv.int.is_some() => recv,
            "map_or" if m.args.len() == 2 => self.between(&arg, &self.mapped(m), false),
            "get" | "get_mut" if m.args.first().is_some_and(|a| self.spans(a)) => recv.widest(),
            // a part of the list, or all of it, is a list of the same
            name if recv.item.is_some() && SOME_OF_IT.contains(&name) => recv.widest(),
            name if recv.item.is_some() && IN_TWO.contains(&name) => Known {
                parts: vec![recv.widest(), recv.widest()],
                ..Known::default()
            },
            "split_first" | "split_last" | "split_first_mut" | "split_last_mut" => Known {
                parts: vec![
                    recv.item.as_deref().map(Known::widest).unwrap_or_default(),
                    recv.widest(),
                ],
                ..Known::default()
            },
            "as_chunks" | "as_chunks_mut" => Known {
                parts: vec![Self::many(recv.widest()), recv.widest()],
                ..Known::default()
            },
            "as_rchunks" | "as_rchunks_mut" => Known {
                parts: vec![recv.widest(), Self::many(recv.widest())],
                ..Known::default()
            },
            "concat" | "as_flattened" if m.args.is_empty() => recv.item.map(|i| i.widest()).unwrap_or_default(),
            // of an `Option`: both, or neither
            "zip" if recv.int.is_some() => Known {
                parts: vec![recv, arg],
                ..Known::default()
            },
            // of an `Option` or a `Result`: what is in it, or was
            "as_ref" | "as_deref" | "ok" | "flatten" | "transpose" | "unwrap_unchecked"
                if recv.single() || recv.map.is_some() =>
            {
                recv
            }
            "as_mut"
            | "as_deref_mut"
            | "take"
            | "replace"
            | "insert"
            | "get_or_insert"
            | "get_or_insert_with"
            | "or_else"
            | "unwrap_or_else"
            | "take_if"
            | "get_or_insert_default"
                if recv.single() || recv.item.is_some() || recv.map.is_some() =>
            {
                recv.widest()
            }
            "and" if m.args.len() == 1 => arg,
            // `yes.then_some(x)`, `yes.then(|| x)`
            "then_some" if recv.int == yes_or_no().int => arg.taken_out(),
            "then" if recv.int == yes_or_no().int && m.args.len() == 1 => self.unasked(&m.args[0]).taken_out(),
            // both are of one type, and `None` says nothing
            "or" | "xor" => match recv.clone().or(arg) {
                both if both == Known::default() => recv.widest(),
                both => both,
            },
            "map_or_default" if m.args.len() == 1 => self.mapped(m).widest(),
            "map_or_else" if m.args.len() == 2 => self.unasked(&m.args[0]).or(self.mapped(m)),
            "to_le_bytes" | "to_be_bytes" | "to_ne_bytes" | "to_bytes" | "as_bytes" | "into_bytes" => Known {
                item: recv.item.or(Int::named("u8").map(|i| Box::new(Known::of(i)))),
                ..Known::default()
            },
            // of an `Option`: a list with one in it, or none
            "as_slice" | "as_mut_slice" if recv.int.is_some() => Self::many(recv.widest()),
            // of a `char`: in base 36 at most
            "to_digit" if recv.int == Int::named("char") => Known::at_most(Int::named("u32"), Some(35)),
            "lamports" => Int::named("u64").map(Known::of).unwrap_or_default(),
            // how many there are, or which of them it is
            "count" if m.args.is_empty() && (recv.item.is_some() || recv.map.is_some()) => place(),
            "position" | "rposition" if recv.item.is_some() || recv.map.is_some() => place(),
            "partition_point" if recv.item.is_some() => place(),
            "binary_search" | "binary_search_by" | "binary_search_by_key" if recv.item.is_some() => place(),
            "len" => place(),
            "is_some_and" | "is_none_or" | "is_ok_and" | "is_some" | "is_none" | "is_ok" | "is_err" | "is_empty"
            | "contains" => yes_or_no(),
            "unwrap_or" => self.between(&recv, &arg, false),
            name => self.number(name, &recv, &arg, &|| m.args.get(1).map(|b| self.known(b))),
        }
    }

    /// What Rust's own methods on numbers give, called as `x.f(y)` or as `u8::f(x, y)`. Not one that isn't here: it
    /// may come from a trait, and give a wider number.
    fn number(&self, name: &str, recv: &Known, arg: &Known, next: &dyn Fn() -> Option<Known>) -> Known {
        let plain = recv.int.is_some_and(|i| !i.signed);
        let other = |signed: bool| {
            let int = recv.int.map(|i| Int { signed, ..i });
            int.map(Known::of).unwrap_or_default()
        };
        // `32` of a `u32`: no bit has a higher number, and no power fits more often
        let place = || {
            let last = recv.int.map_or(127, |i| i.width - 1);
            Known::at_most(Int::named("u32"), Some(last.into()))
        };
        // `x.add(y)`, once `core::ops::Add` is brought in, and not `pointer.add(n)`
        let sign = match name {
            "add" => Some('+'),
            "sub" => Some('-'),
            "mul" => Some('*'),
            "div" => Some('/'),
            "rem" => Some('%'),
            "shr" => Some('>'),
            "bitand" => Some('&'),
            "bitor" => Some('|'),
            "bitxor" => Some('^'),
            _ => None,
        };
        if let Some(op) = sign.filter(|_| recv.int.is_some()) {
            return self.math(op, recv, arg);
        }
        match name {
            "checked_add" | "saturating_add" | "strict_add" => self.math('+', recv, arg),
            "checked_sub" | "saturating_sub" | "strict_sub" => self.math('-', recv, arg),
            "checked_mul" | "saturating_mul" | "strict_mul" => self.math('*', recv, arg),
            "checked_div" | "saturating_div" | "wrapping_div" | "strict_div" => self.math('/', recv, arg),
            "checked_rem"
            | "wrapping_rem"
            | "strict_rem"
            | "rem_euclid"
            | "checked_rem_euclid"
            | "wrapping_rem_euclid"
            | "strict_rem_euclid" => self.math('%', recv, arg),
            "checked_shr" | "strict_shr" => self.math('>', recv, arg),
            // further than the type is wide goes round to a shorter one
            "wrapping_shr" if (arg.exact).is_some_and(|n| recv.int.is_some_and(|i| n < u128::from(i.width))) => {
                self.math('>', recv, arg)
            }
            "clone" | "to_owned" => recv.clone(),
            "min" => self.between(recv, arg, true),
            "max" => self.between(recv, arg, false),
            "clamp" => match (arg.size, next()) {
                (Some(Size::UpTo(_)), Some(most)) => Known::at_most(recv.int, most.max()),
                (Some(_), Some(most)) if recv.int.is_some_and(|i| i.signed) && most.size.is_some() => {
                    Known::within(recv.int, arg.bits().max(most.bits()))
                }
                _ => recv.widest(),
            },
            "abs" | "unsigned_abs" => {
                let int = match name == "abs" {
                    true => recv.int,
                    false => recv.int.and_then(|i| Int::named(&format!("u{}", i.width))),
                };
                let most = match recv.size {
                    Some(Size::Signed(n)) => Some(1 << (n - 1)),
                    _ => recv.max(),
                };
                Known::at_most(int, most)
            }
            // no more than the bits there are, or than the ones a number this small can have set
            "leading_zeros" | "trailing_zeros" | "count_zeros" | "leading_ones" | "trailing_ones" | "count_ones" => {
                let ones = name.ends_with("_ones");
                let set = recv.max().filter(|_| ones && recv.int.is_some_and(|i| !i.signed));
                let width = recv.int.map_or(128, |i| i.width);
                let most = set.map_or(width, |m| width.min(128 - m.leading_zeros()));
                Known::at_most(Int::named("u32"), Some(u128::from(most)))
            }
            "to_le_bytes" | "to_be_bytes" | "to_ne_bytes" => Known {
                item: Int::named("u8").map(|i| Box::new(Known::of(i))),
                ..Known::default()
            },
            "isqrt" if plain => Known::at_most(recv.int, recv.max().map(|m| m.isqrt())),
            // by one at the least
            "div_ceil" | "div_euclid" | "checked_div_euclid" | "wrapping_div_euclid" | "strict_div_euclid" if plain => {
                Known::at_most(recv.int, recv.max())
            }
            "midpoint" => self.between(recv, arg, false),
            "abs_diff" if plain => self.between(recv, arg, false),
            "abs_diff" | "cast_unsigned" => other(false),
            "cast_signed" | "checked_signed_diff" => other(true),
            "ilog" | "ilog2" | "ilog10" | "checked_ilog" | "checked_ilog2" | "checked_ilog10" | "highest_one"
            | "lowest_one" => place(),
            "bit_width" => Known::at_most(Int::named("u32"), Some(recv.int.map_or(128, |i| i.width).into())),
            _ if SAME.contains(&name) => recv.widest(),
            // and whether it went round
            _ if WITH.contains(&name) => Known {
                parts: vec![recv.widest(), yes_or_no()],
                ..Known::default()
            },
            "carrying_mul" | "carrying_mul_add" => Known {
                parts: vec![recv.widest(); 2],
                ..Known::default()
            },
            _ if ASKS.contains(&name) => yes_or_no(),
            _ => Known::default(),
        }
    }

    /// Whether it makes one of all there are, two at a time.
    fn folds(&self, m: &syn::ExprMethodCall) -> bool {
        let name = m.method.to_string();
        matches!(
            (name.as_str(), m.args.len()),
            ("reduce", 1) | ("fold" | "try_fold" | "rfold" | "try_rfold", 2)
        ) && !self.own(&name, false)
    }

    /// `reduce` gives one of the type it goes over, and `fold` one of the type it starts with.
    fn folded(&self, m: &syn::ExprMethodCall) -> Known {
        match m.args.len() {
            1 => self.element(&m.receiver).widest(),
            _ => match (self.known(&m.args[0]).widest(), bare(&m.args[1])) {
                // `fold(0, |sum: u8, b| ..)`
                (start, Expr::Closure(c)) if start == Known::default() => match c.inputs.iter().collect::<Vec<_>>()[..]
                {
                    [Pat::Type(t), ..] => self.typed(&t.ty),
                    // `fold(0, |_, b| b)` gives what each round gives
                    [sum, each] => {
                        let mut here = self.aside();
                        here.bind(sum, start);
                        here.bind(each, self.one(&m.receiver));
                        here.made_by(c).widest()
                    }
                    _ => start,
                },
                (start, _) => start,
            },
        }
    }

    /// Whether it gives what a function makes of each: `bytes.iter().map(|b| b >> 4)`, and of an `Option` too.
    fn maps(&self, m: &syn::ExprMethodCall) -> bool {
        let name = m.method.to_string();
        matches!(
            (name.as_str(), m.args.len()),
            ("map" | "filter_map" | "map_while" | "and_then", 1) | ("scan", 2)
        ) && !self.own(&name, false)
    }

    /// What the function handed to it, last of all, makes of one.
    fn mapped(&self, m: &syn::ExprMethodCall) -> Known {
        let one = self.one(&m.receiver);
        match m.method == "scan" {
            true => self.makes(m, vec![self.known(&m.args[0]).widest().behind(), one]),
            false => self.makes(m, vec![one]),
        }
    }

    /// What the function handed to a method, last of all, makes of these.
    fn makes(&self, m: &syn::ExprMethodCall, with: Vec<Known>) -> Known {
        match m.args.last().map(bare) {
            Some(Expr::Closure(c)) => {
                if c.inputs.len() != with.len() {
                    return Known::default();
                }
                let mut here = self.aside();
                c.inputs.iter().zip(with).for_each(|(p, k)| here.bind(p, k));
                here.made_by(c)
            }
            // `.map(u64::from)`, `.map(byte)`
            Some(f @ Expr::Path(_)) => self.calling(f, with.len(), &|i| with.get(i).cloned().unwrap_or_default()),
            _ => Known::default(),
        }
    }

    /// What the `Err` of this holds, asked only where Rust takes it for a `Result`: it is one, and so is what `map`
    /// or `and_then` was called on, whose error goes through unchanged. Anywhere else an `Option` around a `Result`
    /// would look the same.
    fn error_of(&self, e: &Expr) -> Known {
        let Expr::MethodCall(m) = bare(e) else {
            return self.known(e).error();
        };
        let name = m.method.to_string();
        if self.own(&name, false) {
            return self.known(e).error();
        }
        match (name.as_str(), m.args.first()) {
            ("map" | "inspect" | "inspect_err", Some(_)) => self.error_of(&m.receiver),
            ("and_then" | "and", Some(_)) => self.error_of(&m.receiver).widest(),
            ("map_err", Some(_)) => self.makes(m, vec![self.error_of(&m.receiver).widest()]).taken_out(),
            // where it is, or where it would go: a place both ways
            (n, Some(_)) if n.starts_with("binary_search") => self.known(e).taken_out(),
            ("ok_or", Some(e)) => self.known(e).taken_out(),
            ("ok_or_else", Some(f)) => self.unasked(f).taken_out(),
            _ => self.known(e).error(),
        }
    }

    /// What a pattern is held against. `Err(e)` says it is a `Result`.
    fn held(&self, e: &Expr, p: &Pat) -> Known {
        let known = self.known(e);
        match says_err(p) {
            true => Known {
                err: Some(Box::new(self.error_of(e))),
                ..known
            },
            false => known,
        }
    }

    /// What a closure gives, once the names of what it is handed are known. One with a `return` in it can give any
    /// number of the type it gives last.
    fn made_by(&self, c: &syn::ExprClosure) -> Known {
        let early = returns(c.body.to_token_stream());
        let body = match (early, &*c.body) {
            (true, Expr::Block(b)) => self.known(&Expr::Block(last_given(b))).widest(),
            (true, _) => Known::default(),
            (false, body) => self.known(body),
        };
        match &c.output {
            syn::ReturnType::Type(_, t) if body.size.is_none() => self.typed(t),
            _ => body,
        }
    }

    /// What a function gives when nothing is known of what it is handed: `|| 0`, `|v: u8| v >> 1`.
    fn unasked(&self, f: &Expr) -> Known {
        match bare(f) {
            Expr::Closure(c) => {
                let mut here = self.aside();
                c.inputs.iter().for_each(|p| here.bind(p, Known::default()));
                here.made_by(c)
            }
            Expr::Path(_) => self.calling(f, 0, &|_| Known::default()),
            _ => Known::default(),
        }
    }

    /// One of what a method hands to a closure. An `Option` and what is in it are not told apart.
    fn one(&self, over: &Expr) -> Known {
        if let Expr::MethodCall(m) = bare(over) {
            if self.goes_over(m) || self.maps(m) {
                return self.element(over);
            }
        }
        let all = self.known(over);
        match all.item {
            Some(one) if *one != Known::default() => *one,
            _ => all.widest().taken_out(),
        }
    }

    /// Something that holds or gives values like this one.
    fn many(one: Known) -> Known {
        Known {
            item: Some(Box::new(one)).filter(|i| **i != Known::default()),
            ..Known::default()
        }
    }

    fn is_none(&self, p: &syn::Path) -> bool {
        let own = |n: &str| self.world.declared.variants.contains(n);
        p.is_ident("None") && !own("None") && self.local("None").is_none()
    }

    fn known(&self, e: &Expr) -> Known {
        match e {
            Expr::Lit(l) => literal(&l.lit),
            Expr::Paren(p) => self.known(&p.expr),
            Expr::Group(g) => self.known(&g.expr),
            // what `&mut` points at can be written again
            Expr::Reference(r) if r.mutability.is_some() => self.known(&r.expr).widest().behind(),
            Expr::Reference(r) => self.known(&r.expr).copy(),
            Expr::Try(t) => self.known(&t.expr).taken_out(),
            Expr::Unary(u) => {
                let k = self.known(&u.expr);
                match (&u.op, k.int, k.exact) {
                    (UnOp::Deref(_), ..) => k.copy(),
                    (UnOp::Not(_), Some(i), Some(v)) if !i.signed => Known::exactly(!v & i.max(), Some(i)),
                    // the lowest number of a type has no opposite in it, so one more bit
                    (UnOp::Neg(_), int, _) => Known {
                        constant: k.constant,
                        ..Known::within(int, k.bits().map(|n| n + u32::from(k.max().is_none())))
                    },
                    // `!x` is `-x - 1`
                    (UnOp::Not(_), int @ Some(_), _) => Known {
                        constant: k.constant,
                        ..Known::within(int, k.bits())
                    },
                    _ => Known {
                        constant: k.constant,
                        ..k.widest()
                    },
                }
            }
            Expr::Path(p) if self.is_none(&p.path) => Known {
                holds: Holds::One,
                ..Known::default()
            },
            Expr::Path(p) => self.path(&p.path),
            Expr::Cast(c) => {
                let Some(to) = self.typed(&c.ty).int else {
                    return Known::default();
                };
                self.cast(self.known(&c.expr), to)
            }
            Expr::Field(f) => {
                let m = match &f.member {
                    Member::Named(m) => m,
                    Member::Unnamed(i) => {
                        let base = self.known(&f.base);
                        let own = self.field(&base, &i.index.to_string());
                        return base.parts.into_iter().nth(i.index as usize).unwrap_or(own);
                    }
                };
                // ctx.accounts.pool
                if let Expr::Field(up) = bare(&f.base) {
                    let accounts = matches!(&up.member, Member::Named(a) if a == "accounts");
                    if accounts && name_of(&up.base).as_deref() == Some("ctx") {
                        return self.accounts.get(&m.to_string()).cloned().unwrap_or_default();
                    }
                }
                let base = self.known(&f.base);
                // of a range: a number of the type it goes over, and `end` is not one of those it gives
                match base.item {
                    Some(each) if base.range && (m == "start" || m == "end") => each.widest(),
                    _ => self.field(&base, &m.to_string()),
                }
            }
            Expr::Tuple(t) => Known {
                parts: t.elems.iter().map(|e| self.known(e)).collect(),
                ..Known::default()
            },
            Expr::Repeat(r) => Known {
                item: Some(Box::new(self.known(&r.expr))),
                ..Known::default()
            },
            Expr::Array(a) => {
                let each: Vec<Known> = a.elems.iter().map(|e| self.known(e)).collect();
                let same = each.windows(2).all(|w| w[0] == w[1]);
                let item = match same {
                    true => each.into_iter().next(),
                    false => each.into_iter().reduce(Known::or),
                };
                Known {
                    item: item.map(Box::new),
                    ..Known::default()
                }
            }
            Expr::Block(b) if b.label.is_none() => self.last(&b.block),
            // `'a: { .. }` comes to its last value or to what a `break 'a` takes out, and both are of one type
            Expr::Block(b) => match self.last(&b.block).widest() {
                end if end == Known::default() => self.taken_from(b.label.as_ref(), false, &b.block),
                end => end,
            },
            Expr::Loop(l) => self.taken_from(l.label.as_ref(), true, &l.body),
            Expr::Unsafe(u) => self.last(&u.block),
            Expr::Const(c) => self.last(&c.block),
            Expr::If(i) => {
                let Some((_, other)) = &i.else_branch else {
                    return Known::default();
                };
                let gone = |s: &syn::Stmt| matches!(s, syn::Stmt::Expr(e, _) if never(e));
                let (mut yes, mut no) = (self.aside(), self.aside());
                yes.lets(&i.cond);
                yes.narrow(&i.cond, true);
                no.narrow(&i.cond, false);
                match &**other {
                    other if leaves(&i.then_branch) || i.then_branch.stmts.iter().any(gone) => no.known(other),
                    other if never(other) => yes.last(&i.then_branch),
                    Expr::Block(b) if leaves(&b.block) || nothing(&b.block) => yes.last(&i.then_branch),
                    other if nothing(&i.then_branch) => no.known(other),
                    other => yes.last(&i.then_branch).or(no.known(other)),
                }
            }
            Expr::Match(m) => {
                let on = self.known(&m.expr);
                let none =
                    |e: &Expr| path_of(e).as_slice() == ["None"] || matches!(e, Expr::Block(b) if nothing(&b.block));
                let arms = (m.arms.iter()).filter(|a| !never(&a.body) && !none(&a.body));
                let known = arms.map(|a| {
                    let mut here = self.aside();
                    here.arm(a, &m.expr, &on, false);
                    here.known(&a.body)
                });
                known.reduce(Known::or).unwrap_or_default()
            }
            // called later, when what it reads may be some other value of the same type
            Expr::Closure(_) => Known {
                gives: Some(Box::new(self.unasked(e).widest())),
                ..Known::default()
            },
            // `bytes[1..]` is still a list, and so is `bytes[r]` with a range in `r`
            Expr::Index(i) => match self.known(&i.expr) {
                Known { map: Some(pair), .. } => pair.1,
                list if self.spans(&i.index) => list.widest(),
                list => list.item.map(|i| *i).unwrap_or_default(),
            },
            // Byte { v: x }: its type is written on it
            Expr::Struct(s) => {
                let field = |name: &str| {
                    let own = s.fields.iter().find(|f| match &f.member {
                        Member::Named(m) => m == name,
                        Member::Unnamed(i) => i.index.to_string() == name,
                    });
                    own.map(|f| self.known(&f.expr))
                };
                self.made(&s.path, &field)
            }
            Expr::Macro(m) => match macro_name(&m.mac).as_str() {
                "get" => macro_args(&m.mac)
                    .first()
                    .map(|a| self.account_field(a))
                    .unwrap_or_default(),
                "bps" | "lamports" | "bonding_curve" => Int::named("u64").map(Known::of).unwrap_or_default(),
                "or_fail" => macro_args(&m.mac).first().map(|a| self.known(a)).unwrap_or_default(),
                "matches" => yes_or_no(),
                "vec" => {
                    let list = proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, m.mac.tokens.clone());
                    let list = syn::parse2(proc_macro2::TokenTree::Group(list).into());
                    let list = list.map(|e: Expr| self.known(&e)).unwrap_or_default();
                    Known {
                        holds: Holds::Each,
                        ..list
                    }
                }
                _ => Known::default(),
            },
            Expr::Binary(b) => {
                let (l, r) = (self.known(&b.left), self.known(&b.right));
                match b.op {
                    BinOp::Add(_) => self.math('+', &l, &r),
                    BinOp::Sub(_) => self.math('-', &l, &r),
                    BinOp::Mul(_) => self.math('*', &l, &r),
                    BinOp::Div(_) => self.math('/', &l, &r),
                    BinOp::Rem(_) => self.math('%', &l, &r),
                    BinOp::BitAnd(_) => self.math('&', &l, &r),
                    BinOp::BitOr(_) => self.math('|', &l, &r),
                    BinOp::BitXor(_) => self.math('^', &l, &r),
                    BinOp::Shl(_) => self.math('<', &l, &r),
                    BinOp::Shr(_) => self.math('>', &l, &r),
                    BinOp::And(_) | BinOp::Or(_) => yes_or_no(),
                    BinOp::Eq(_) | BinOp::Ne(_) => yes_or_no(),
                    BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_) => yes_or_no(),
                    _ => Known::default(),
                }
            }
            // one of what a list or an iterator has, which is read once: `bytes.iter().max()`
            Expr::MethodCall(m) if self.picks(m) => {
                let one = match m.method.to_string().as_str() {
                    // read once: in `m.get(a).get(b).get(c)` twice at each step would be eight times. Under a key is a
                    // value, and not the pair of them
                    "get" | "get_mut" | "remove" => match self.known(&m.receiver) {
                        Known { map: Some(pair), .. } => pair.1.taken_out(),
                        list => list.item.map(|i| *i).unwrap_or_default(),
                    },
                    _ => self.element(&m.receiver),
                };
                match m.method.to_string().as_str() {
                    name if name.ends_with("_mut") => one.widest().behind(),
                    // of a set it only says whether it was there, and no type holds less than that
                    "remove" => one.widest(),
                    _ => one,
                }
            }
            Expr::MethodCall(m) if m.method == "find_map" && m.args.len() == 1 && !self.own("find_map", false) => {
                self.mapped(m)
            }
            Expr::MethodCall(m) if self.folds(m) => self.folded(m),
            // named first and gone over later: `let all = bytes.iter();`
            Expr::MethodCall(m) if self.goes_over(m) => Self::many(self.element(e)),
            // an iterator gives one of these after another, and an `Option` is one
            Expr::MethodCall(m) if self.maps(m) => {
                let one = self.mapped(m).taken_out();
                match bare(&m.receiver) {
                    Expr::MethodCall(m) if self.goes_over(m) => Self::many(one),
                    _ => Known {
                        item: one.item.clone().or_else(|| Self::many(one.clone()).item),
                        ..one
                    },
                }
            }
            // `0..8`: each is at most 7
            Expr::Range(r) => {
                let end = r.end.as_ref().map(|x| self.known(x)).unwrap_or_default();
                let start = r.start.as_ref().map(|x| self.known(x)).unwrap_or_default();
                let open = matches!(r.limits, syn::RangeLimits::HalfOpen(_));
                let each = match (start.max(), end.max()) {
                    (Some(_), Some(m)) => {
                        Known::at_most(end.int.or(start.int), Some(m.saturating_sub(u128::from(open))))
                    }
                    _ if start.size.is_some() && end.size.is_some() => {
                        Known::within(end.int.or(start.int), start.bits().max(end.bits()))
                    }
                    _ => Known::default(),
                };
                Known {
                    range: true,
                    ..Self::many(each)
                }
            }
            Expr::MethodCall(m) => {
                let known = self.called_on(m);
                match m.method.to_string().as_str() {
                    // what was in it, and not where it was
                    "take" | "replace" => known.copy(),
                    "as_mut" | "as_deref_mut" | "insert" | "leak" | "make_contiguous" => known.behind(),
                    name if name.starts_with("get_or_insert") || name.contains("_mut") => known.each_behind(),
                    _ => known,
                }
            }
            Expr::Call(c) => {
                let arg = |i: usize| match c.args.get(i).map(|a| (bare(a), self.known(a))) {
                    // a function handed on by its name: `from_fn(byte)`
                    Some((f @ Expr::Path(_), known)) if known == Known::default() => Known {
                        gives: Some(Box::new(self.unasked(f).widest())).filter(|g| **g != Known::default()),
                        ..known
                    },
                    Some((_, known)) => known,
                    None => Known::default(),
                };
                self.calling(&c.func, c.args.len(), &arg)
            }
            _ => Known::default(),
        }
    }

    /// What a function gives, called by its name, or handed to a method that calls it: `.map(byte)`.
    fn calling(&self, func: &Expr, args: usize, arg: &dyn Fn(usize) -> Known) -> Known {
        let path = path_of(func);
        let segs: Vec<&str> = path.iter().map(|s| s.as_str()).collect();
        let local = matches!(segs[..], [name] if self.scopes.iter().any(|s| s.contains_key(name)));
        if let Some(known) = self.standard(func, &path, args, arg).filter(|_| !local) {
            return known;
        }
        let path = self.real(path.clone());
        let segs: Vec<&str> = path.iter().map(|s| s.as_str()).collect();
        match segs.as_slice() {
            // a closure or a pointer, kept under the name of a function or not: `f(x)`, `(ops.0)(x)`, `all[i](x)`
            _ if local => self.called_later(func),
            [] => self.called_later(func),
            ["Some"] => arg(0),
            ["Ok"] => arg(0).taken_out(),
            // a box is what is in it: `Box::new(x)`, `Box::<u8>::new(x)`
            [.., of @ ("Box" | "Rc" | "Arc"), name @ ("new" | "from" | "clone")]
                if args == 1 && self.named_type(of).is_none() =>
            {
                match *name {
                    "clone" => arg(0).copy(),
                    _ => arg(0),
                }
            }
            // Cell::new(x)
            [.., of, "new" | "from"] if args == 1 && CELLS.contains(of) && self.named_type(of).is_none() => Known {
                data: Some(of.to_string()),
                parts: vec![arg(0).widest()],
                ..Known::default()
            },
            // Vec::<u8>::new()
            [.., of, "new" | "with_capacity" | "from" | "from_iter"]
                if (LISTS.contains(of) || MAPS.contains(of)) && self.named_type(of).is_none() =>
            {
                self.listed(func, MAPS.contains(of), &arg(0))
            }
            // NonZeroU8::new(x), NonZero::new(x), and `NonZeroU8::get` handed to a method by its name
            [.., of, name @ ("new" | "new_unchecked" | "get")]
                if args == 1 && (*of == "NonZero" || nonzero(of).is_some()) && self.named_type(of).is_none() =>
            {
                match (nonzero(of), arg(0)) {
                    (Some(to), known) => self.converted(known, to),
                    (None, known) if known.int.is_some() => match *name {
                        "get" => known.copy(),
                        _ => known.taken_out(),
                    },
                    _ => Known::default(),
                }
            }
            // u64::min(x, 255), and `min` that came in with `use core::cmp::*`
            [of @ .., name @ ("min" | "max")]
                if args == 2
                    && match of.last() {
                        Some(ty) => Int::named(ty).is_some() && !self.own(name, true),
                        None => !self.world.returns.contains_key(*name) && !self.world.uses.foreign(name),
                    } =>
            {
                self.between(&arg(0), &arg(1), *name == "min")
            }
            [ty, "get"] if self.world.declared.fields.contains_key(*ty) => self.named_type(ty).unwrap_or_default(),
            [ty, "from" | "try_from"] => match self.named_type(ty).and_then(|k| k.int) {
                Some(to) => self.converted(arg(0), to),
                // a function of that name in a module or on a type of the program's own
                None => self.call_gives(func, arg),
            },
            [ty, name] if Int::named(ty).is_some() && !self.own(name, true) => {
                let of = Int::named(ty).map(Known::of).unwrap_or_default();
                if MAKES.contains(name) {
                    return of;
                }
                let at = |i: usize| (i < args).then(|| arg(i));
                // `u64::pow(2, 10)`: a number with no type yet has this one
                let on = match (at(0), of.int) {
                    (Some(k), Some(to)) if k.int.is_none_or(|i| i == to) => self.cast(k, to),
                    _ => of,
                };
                self.number(name, &on, &at(1).unwrap_or_default(), &|| at(2))
            }
            // Value::Byte(x)
            [.., of, variant]
                if self.world.declared.holds.contains_key(&format!("{of}.{variant}"))
                    || (*of == "Self" && self.world.declared.variants.contains(*variant)) =>
            {
                match bare(func) {
                    Expr::Path(p) => self.made(&p.path, &|name| name.parse().ok().filter(|i| *i < args).map(arg)),
                    _ => Known::default(),
                }
            }
            // Wrapping(x)
            [.., of]
                if args == 1
                    && AROUND.contains(of)
                    && self.named_type(of).is_none()
                    && !self.world.declared.variants.contains(*of)
                    && !self.world.returns.contains_key(*of) =>
            {
                Known {
                    parts: vec![arg(0)],
                    ..Known::default()
                }
            }
            // Byte(x)
            [ty] if self.world.declared.fields.contains_key(*ty) && !self.world.returns.contains_key(*ty) => {
                match bare(func) {
                    Expr::Path(p) => self.made(&p.path, &|name| name.parse().ok().filter(|i| *i < args).map(arg)),
                    _ => Known::default(),
                }
            }
            _ => self.call_gives(func, arg),
        }
    }

    /// What a function of Rust's own library gives, where it gives what it is handed, or many of that.
    fn standard(&self, func: &Expr, path: &[String], args: usize, arg: &dyn Fn(usize) -> Known) -> Option<Known> {
        if path.last().is_none_or(|name| self.world.returns.contains_key(name)) {
            return None;
        }
        let path = self.world.uses.standard(path)?;
        let segs: Vec<&str> = path.iter().map(|s| s.as_str()).collect();
        let made = |i: usize| arg(i).gives.map(|g| *g).unwrap_or_default();
        Some(match (segs.as_slice(), args) {
            (["cmp", name @ ("min" | "max")], 2) => self.between(&arg(0), &arg(1), *name == "min"),
            (["cmp", "min_by" | "max_by" | "min_by_key" | "max_by_key"], 3) => self.between(&arg(0), &arg(1), false),
            (["mem", "take"], 1) | (["mem", "replace"], 2) => arg(0).widest(),
            (["convert", "identity"] | ["hint", "black_box"], 1) => arg(0),
            (["array" | "slice", "from_ref"], 1) => Self::many(arg(0).copy()),
            // `from_fn::<u8, 8, _>(..)` says what each is
            (["array", "from_fn"], 1) => {
                let written = match bare(func) {
                    Expr::Path(p) => body::args_of(&p.path),
                    _ => vec![],
                };
                let each = written.first().and_then(|t| syn::parse_str::<Type>(t).ok());
                Self::many(each.map_or_else(|| made(0), |t| self.typed_as(&t, &made(0))))
            }
            (["iter", "repeat"], 1) | (["iter", "repeat_n"], 2) => Self::many(arg(0).copy()),
            (["iter", "once"], 1) => Self::many(arg(0)),
            (["iter", "repeat_with" | "once_with"], 1) => Self::many(made(0)),
            // an `Option` and what is in it are not told apart
            (["iter", "from_fn"], 1) => Self::many(made(0).taken_out()),
            (["iter", "successors"], 2) => Self::many(arg(0).widest().taken_out()),
            (["iter", "zip"], 2) => {
                let each = |i: usize| arg(i).item.map(|k| *k).unwrap_or_default();
                Self::many(Known {
                    parts: vec![each(0), each(1)],
                    ..Known::default()
                })
            }
            _ => return None,
        })
    }

    /// What a closure or a pointer to a function gives.
    fn called_later(&self, f: &Expr) -> Known {
        self.known(f).gives.map(|g| *g).unwrap_or_default()
    }

    /// The list `Vec::<u8>::new()` makes, or the map `HashMap::<u8, u8>::new()` does, by the types written in it.
    fn listed(&self, func: &Expr, map: bool, value: &Known) -> Known {
        let Expr::Path(p) = bare(func) else {
            return Known::default();
        };
        let written: Option<Vec<&Type>> = match p.path.segments.iter().rev().nth(1).map(|s| &s.arguments) {
            Some(syn::PathArguments::AngleBracketed(a)) => Some(
                (a.args.iter())
                    .filter_map(|a| match a {
                        syn::GenericArgument::Type(t) => Some(t),
                        _ => None,
                    })
                    .collect(),
            ),
            _ => None,
        };
        let one = || value.item.as_deref().cloned().unwrap_or_default();
        let made = match (map, written.as_deref()) {
            (true, Some([key, of, ..])) => {
                let [k, v] = value.both();
                Known::pairs(self.typed_as(key, &k), self.typed_as(of, &v))
            }
            (false, Some([t, ..])) => Self::many(self.typed_as(t, &one())),
            (_, Some(_)) => Known::default(),
            // `Vec::from(bytes)` holds what it is made from
            (true, None) => {
                let [k, v] = value.both();
                Known::pairs(k, v)
            }
            (false, None) => Self::many(one()),
        };
        Known {
            holds: if map { Holds::Pairs } else { Holds::Each },
            ..made
        }
    }

    /// What a literal of this name is: one of the program's structs, unless a variant of an `enum` has the name too, or
    /// an `enum`, when its name is there: `Value::Byte(x)`. A `Byte { v: x }` of a `struct Byte<T>` is given what its
    /// fields are, unless that is written: `Byte::<u8> { v: x }`.
    fn made(&self, path: &syn::Path, field: &dyn Fn(&str) -> Option<Known>) -> Known {
        let declared = &self.world.declared;
        let real = |s: &syn::PathSegment| match s.ident == "Self" {
            true => self.home.ty.clone(),
            false => Some(s.ident.to_string()),
        };
        let mut from_last = path.segments.iter().rev();
        let Some(last) = from_last.next() else {
            return Known::default();
        };
        let of = from_last.next().and_then(real).filter(|of| {
            let variant = last.ident.to_string();
            declared.holds.contains_key(&format!("{of}.{variant}")) && !self.world.returns.contains_key(&variant)
        });
        let own = |n: &String| declared.fields.contains_key(n) && !declared.variants.contains(n);
        // the fields of a variant are kept as `Byte.0`
        let (data, fields, before) = match of {
            Some(of) => (of.clone(), declared.cases.get(&of), format!("{}.", last.ident)),
            None => match real(last).filter(own) {
                Some(data) => (data.clone(), declared.fields.get(&data), String::new()),
                None => return Known::default(),
            },
        };
        let params = declared.params.get(&data).and_then(Option::as_ref);
        // `Value::<u8>::Byte(x)` or `Value::Byte::<u8>(x)`
        let mut given = body::args_of(path);
        if given.is_empty() && !before.is_empty() {
            let mut of = again(path);
            of.segments.pop();
            of.segments.pop_punct();
            given = body::args_of(&of);
        }
        if let Some(params) = params.filter(|p| !p.is_empty() && p.len() != given.len()) {
            let mut all = HashMap::new();
            for (name, ty) in fields.into_iter().flatten() {
                let (Some(name), Some(ty)) = (name.strip_prefix(&before), ty) else {
                    continue;
                };
                if mentions_any(ty, params) {
                    self.stands(ty, &field(name).unwrap_or_default(), params, &mut all);
                }
            }
            let one = |p: &String| all.get(p).map_or("_".to_string(), TokenStream::to_string);
            given = params.iter().map(one).collect();
        }
        Known {
            data: Some(data),
            given,
            ..Known::default()
        }
    }

    /// Whether the program has a method called `name` that can be the one meant. On a number, one it wrote for a type
    /// of its own can't be. One from a trait may.
    fn own(&self, name: &str, number: bool) -> bool {
        let declared = &self.world.declared;
        let fits = |t: &String| !number || !(declared.fields.contains_key(t) || declared.enums.contains(t));
        self.world
            .returns
            .get(name)
            .is_some_and(|all| all.iter().any(|f| f.home.ty.as_ref().is_some_and(fits)))
    }

    /// What one of the program's own methods gives. A name is not enough: `.sum()` is the program's only on a value
    /// known to be of a type with a `sum` of its own, and not on one that may have it from elsewhere. One written on
    /// another of the program's types is not meant. Which of the rest is, a trait's among them, isn't followed, so
    /// all of those have to give the same.
    fn method_gives(&self, on: &Known, m: &syn::ExprMethodCall) -> Known {
        let all = self
            .world
            .returns
            .get(&m.method.to_string())
            .map(|v| v.as_slice())
            .unwrap_or_default();
        let Some(ty) = on.data.as_ref() else {
            return Known::default();
        };
        let declared = &self.world.declared;
        let elsewhere = declared
            .impls
            .get(ty)
            .is_some_and(|of| (of.iter()).any(|t| !declared.traits.contains(t) && !PLAIN.contains(&t.as_str())));
        if elsewhere || !all.iter().any(|f| f.home.ty.as_ref() == Some(ty)) {
            return Known::default();
        }
        let meant = |f: &&Func| (f.home.ty.as_ref()).is_some_and(|t| t == ty || !declared.fields.contains_key(t));
        let written = m.turbofish.as_ref().map_or(vec![], |t| {
            let each = t
                .args
                .iter()
                .filter(|a| !matches!(a, syn::GenericArgument::Lifetime(_)));
            each.map(text).collect()
        });
        let arg = |i: usize| m.args.get(i).map(|a| self.known(a)).unwrap_or_default();
        let all = all.iter().copied().filter(meant);
        self.same(all.map(|f| (f, self.given_to(f, &written, &on.given, &arg))))
    }

    /// The program's functions a path may name, whatever a `use` calls them.
    fn meant(&self, path: &[String]) -> Vec<&Func> {
        let of = |name: &str| -> Vec<(One, Home)> {
            (self.world.returns.get(name).into_iter().flatten())
                .map(|f| (One(f), f.home.clone()))
                .collect()
        };
        // `use other::small;` next to a `small` in some module
        if matches!(path, [name] if self.world.uses.foreign(name)) {
            return vec![];
        }
        let (found, _) = self.world.uses.meant(path, &self.home, &of);
        found.into_iter().map(|f| f.0).collect()
    }

    /// What a call by this path gives.
    fn call_gives(&self, func: &Expr, arg: &dyn Fn(usize) -> Known) -> Known {
        let path = path_of(func);
        let written = match bare(func) {
            Expr::Path(p) => body::args_of(&p.path),
            _ => vec![],
        };
        let found = self.meant(&path).into_iter();
        self.same(found.map(|f| (f, self.given_to(f, &written, &[], arg))))
    }

    /// What each type a function is given stands for in a call: as `first::<u8>(x)` says, as the value it is called
    /// on has it, or as what it is handed has it. `_` where none of them says.
    fn given_to(
        &self,
        f: &Func,
        written: &[String],
        on: &[String],
        arg: &dyn Fn(usize) -> Known,
    ) -> HashMap<String, TokenStream> {
        let mut all = HashMap::new();
        let read = |s: &String| s.parse::<TokenStream>().ok();
        for (name, new) in f.generics.iter().zip(written) {
            all.extend(read(new).map(|t| (name.clone(), t)));
        }
        if f.on.len() == on.len() {
            for (mine, new) in f.on.iter().zip(on) {
                if f.generics.contains(mine) {
                    all.entry(mine.clone()).or_insert(read(new).unwrap_or_default());
                } else if let (Ok(mine), Ok(new)) = (syn::parse_str::<Type>(mine), syn::parse_str::<Type>(new)) {
                    // `impl<T> Byte<Option<T>>`, on a `Byte<Option<u8>>`
                    if mentions_any(&mine, &f.generics) {
                        self.stands(&mine, &self.typed(&new), &f.generics, &mut all);
                    }
                }
            }
        }
        let left = |all: &HashMap<_, _>| f.generics.iter().any(|g| !all.contains_key(g));
        // a method called by its path is handed what it is called on too
        for (i, (_, t)) in f
            .params
            .iter()
            .enumerate()
            .filter(|_| f.self_ty.is_none() || !on.is_empty())
        {
            if left(&all) && mentions_any(t, &f.generics) {
                self.stands(t, &arg(i), &f.generics, &mut all);
            }
        }
        for g in &f.generics {
            all.entry(g.clone()).or_insert_with(|| quote::quote!(_));
        }
        all
    }

    /// What the names in a param's type stand for when it is handed this value.
    fn stands(&self, t: &Type, value: &Known, names: &[String], all: &mut HashMap<String, TokenStream>) {
        let one = || value.item.as_deref().cloned().unwrap_or_default();
        match t {
            Type::Reference(r) => return self.stands(&r.elem, value, names, all),
            Type::Paren(p) => return self.stands(&p.elem, value, names, all),
            Type::Array(syn::TypeArray { elem, .. }) | Type::Slice(syn::TypeSlice { elem, .. }) => {
                return self.stands(elem, &one(), names, all)
            }
            Type::Tuple(t) if t.elems.len() == value.parts.len() => {
                for (t, v) in t.elems.iter().zip(&value.parts) {
                    self.stands(t, v, names, all);
                }
                return;
            }
            _ => {}
        }
        match (self.type_name(t), type_args(t).as_slice()) {
            // a `Byte<T>` of the program's own, handed a `Byte<u8>`
            (Some(n), args)
                if !args.is_empty() && value.data.as_ref() == Some(&n) && args.len() == value.given.len() =>
            {
                for (mine, new) in args.iter().zip(&value.given) {
                    let Ok(new) = syn::parse_str::<Type>(new) else { continue };
                    match type_name(mine).filter(|n| names.contains(n)) {
                        Some(_) if mentions_any(&new, [&"_".to_string()]) => {}
                        Some(name) => {
                            all.entry(name).or_insert_with(|| new.to_token_stream());
                        }
                        None => self.stands(mine, &self.typed(&new), names, all),
                    }
                }
            }
            (Some(n), []) if names.contains(&n) => {
                if let Some(t) = value.written() {
                    all.entry(n).or_insert(t);
                }
            }
            (Some(n), [inner, ..]) if LISTS.contains(&n.as_str()) => self.stands(inner, &one(), names, all),
            (Some(n), [key, of, ..]) if MAPS.contains(&n.as_str()) => {
                let [k, v] = value.both();
                self.stands(key, &k, names, all);
                self.stands(of, &v, names, all);
            }
            (Some(n), [inner, ..]) if ["Option", "Box", "Rc", "Arc"].contains(&n.as_str()) => {
                self.stands(inner, value, names, all)
            }
            _ => {}
        }
    }

    /// What they all return. Two that differ could be either, so nothing is known, and a shift of it is refused.
    fn same<'t>(&self, mut all: impl Iterator<Item = (&'t Func, HashMap<String, TokenStream>)>) -> Known {
        let known = |(f, mut given): (&Func, HashMap<String, TokenStream>)| {
            let Some(t) = &f.output else {
                return Known::default();
            };
            if let Some(me) = &f.home.ty {
                // of the `impl` it is written in, not of the code that calls it
                let wide = || {
                    let me = proc_macro2::Ident::new(me, Span::call_site());
                    match vec![quote::quote!(_); self.world.declared.unknown(&me.to_string()).len()] {
                        none if none.is_empty() => quote::quote!(#me),
                        unknown => quote::quote!(#me<#(#unknown),*>),
                    }
                };
                let me = f.mine(&given).map_or_else(wide, |t| t.to_token_stream());
                given.insert("Self".into(), me);
            }
            match given.is_empty() || !mentions_any(t, given.keys()) {
                true => self.typed(t),
                false => self.typed_with(t, &given),
            }
        };
        let first = all.next().map(known).unwrap_or_default();
        if all.all(|t| known(t) == first) {
            first
        } else {
            Known::default()
        }
    }

    /// A type with what each of these names stands for in its place.
    fn typed_with(&self, t: &Type, given: &HashMap<String, TokenStream>) -> Known {
        let given: Vec<(&str, Vec<TokenTree>)> = (given.iter())
            .map(|(n, t)| (n.as_str(), t.clone().into_iter().collect()))
            .collect();
        let names = given.iter().map(|(n, t)| (*n, t.as_slice())).collect();
        let t = types::filled(&t.to_token_stream().into_iter().collect::<Vec<_>>(), &names);
        match syn::parse2::<Type>(t.into_iter().collect()) {
            Ok(t) => self.deeper(|| self.typed(&t)).unwrap_or_default(),
            Err(_) => Known::default(),
        }
    }

    /// `i128::from(x)`, `u64::try_from(x)`: one that doesn't fit is an error, so what comes out is what went in.
    fn converted(&self, from: Known, to: Int) -> Known {
        let size = match from.size {
            Some(Size::UpTo(m)) => Size::UpTo(m.min(to.max())),
            Some(Size::Signed(n)) if to.signed => Size::Signed(n.min(to.width)),
            // a negative one doesn't fit
            Some(Size::Signed(n)) => Size::UpTo(to.max().min(u128::MAX >> (129 - n))),
            None => Known::of(to).size.unwrap(),
        };
        Known {
            int: Some(to),
            size: Some(size),
            ..Known::default()
        }
    }

    fn path(&self, p: &syn::Path) -> Known {
        let segs = self.real(body::names_in(p));
        if let [name] = segs.as_slice() {
            if let Some(k) = self.local(name) {
                return k.clone();
            }
        }
        if let [ty, what] = segs.as_slice() {
            match (Int::named(ty), what.as_str()) {
                (Some(i), "MAX") => return Known::exactly(i.max(), Some(i)),
                (Some(i), "BITS") => return Known::exactly(i.width.into(), Int::named("u32")),
                _ => {}
            }
        }
        let last = segs.last().map(|s| s.as_str()).unwrap_or_default();
        if self.world.declared.changing.contains(last) {
            return Known::default();
        }
        if let Some(d) = last.strip_suffix("_DECIMALS").and_then(|u| self.world.units.get(u)) {
            return Known::exactly((*d).into(), Int::named("u8"));
        }
        if let Some(Some((ty, value))) = self.world.declared.consts.get(last) {
            let said = self.typed(ty);
            let int = said.int;
            // worked out with no locals in reach, as Rust does
            let alone = Walk {
                world: self.world,
                accounts: HashMap::new(),
                scopes: vec![],
                out: vec![],
                home: Home::default(),
                inside: vec![],
                given: false,
            };
            return match self.deeper(|| alone.known(value)).and_then(|k| k.exact) {
                Some(v) => Known::exactly(v, int),
                None if int.is_none() => said,
                None => Known { constant: true, ..said },
            };
        }
        // `Value::Nothing`, which is as much a `Value` as the others
        if segs.len() > 1 {
            let whole = self.made(p, &|_| None);
            if whole.data.is_some() {
                return whole;
            }
        }
        let shouted = last.chars().any(|c| c.is_ascii_uppercase()) && !last.chars().any(|c| c.is_ascii_lowercase());
        Known {
            constant: shouted,
            ..Known::default()
        }
    }

    fn cast(&self, from: Known, to: Int) -> Known {
        let size = match from.size {
            Some(Size::UpTo(m)) if m <= to.max() => Size::UpTo(m),
            Some(Size::Signed(n)) if to.signed && n <= to.width => Size::Signed(n),
            _ => Known::of(to).size.unwrap(),
        };
        Known {
            int: Some(to),
            size: Some(size),
            exact: from.exact.filter(|v| *v <= to.max()),
            constant: from.constant,
            ..Known::default()
        }
    }

    /// One operator. `<` is `<<` and `>` is `>>`.
    fn math(&self, op: char, l: &Known, r: &Known) -> Known {
        let shift = matches!(op, '<' | '>');
        let int = if shift { l.int } else { l.int.or(r.int) };
        let constant = l.constant && r.constant;
        if let (Some(a), Some(b), true) = (l.exact, r.exact, constant) {
            let s = u32::try_from(b).unwrap_or(u32::MAX);
            let v = match op {
                '+' => a.checked_add(b),
                '-' => a.checked_sub(b),
                '*' => a.checked_mul(b),
                '/' => a.checked_div(b),
                '%' => a.checked_rem(b),
                '&' => Some(a & b),
                '|' => Some(a | b),
                '^' => Some(a ^ b),
                '<' => a.checked_shl(s).map(|v| int.map_or(v, |i| v & i.max())),
                _ => a.checked_shr(s),
            };
            if let Some(v) = v.filter(|v| int.is_none_or(|i| *v <= i.max())) {
                return Known::exactly(v, int);
            }
        }
        let ones = |v: u128| if v == 0 { 0 } else { u128::MAX >> v.leading_zeros() };
        let max = match (op, l.max(), r.max()) {
            // a mask bounds the result whatever it is put on, and so does the smaller side of a remainder
            ('&', Some(a), Some(b)) => Some(a.min(b)),
            ('&', a, b) => a.or(b),
            ('%', Some(a), Some(b)) => Some(a.min(b.saturating_sub(1))),
            ('+', Some(a), Some(b)) => a.checked_add(b),
            ('-', Some(a), _) if int.is_some_and(|i| !i.signed) => Some(a),
            ('*', Some(a), Some(b)) => a.checked_mul(b),
            ('/', Some(a), Some(_)) => Some(a / r.exact.unwrap_or(1).max(1)),
            ('|' | '^', Some(a), Some(b)) => Some(ones(a | b)),
            ('>', Some(a), _) => Some(a >> r.exact.unwrap_or(0).min(127)),
            // a shift that loses nothing: `a << b` is the most it can be, and a smaller shift gives less
            ('<', Some(a), Some(b)) => int.and_then(|i| {
                let by = u32::try_from(b).ok().filter(|b| *b < i.width)?;
                (a <= i.max() >> by).then(|| a << by)
            }),
            _ => None,
        };
        // below zero too: how many bits it can take
        let bits = match (op, l.bits(), r.bits()) {
            _ if max.is_some() => None,
            ('+' | '-', Some(a), Some(b)) => Some(a.max(b) + 1),
            ('*', Some(a), Some(b)) => Some(a + b),
            ('/', Some(a), _) => Some(match (r.exact, r.max()) {
                // halved once for every power of two in it
                (Some(by), _) if by > 0 => a.saturating_sub(by.ilog2()).max(1),
                (_, Some(_)) => a,
                // by -1, which turns the lowest number into one more than the largest
                _ => a + 1,
            }),
            // of `rem_euclid` too, which can be further from zero than what is divided
            ('%', _, Some(b)) => match r.max() {
                Some(m) => Known::at_most(None, Some(m.saturating_sub(1))).bits(),
                None => Some(b),
            },
            ('&' | '|' | '^', Some(a), Some(b)) => Some(a.max(b)),
            ('>', Some(a), _) => Some(a.saturating_sub(r.exact.map_or(0, |by| by.min(127) as u32)).max(1)),
            _ => None,
        };
        let known = match bits {
            Some(_) => Known::within(int, bits),
            None => Known::at_most(int, max),
        };
        Known { constant, ..known }
    }

    /// What holds after `cond` came out as `truth`: `x <= MAX`, `x < y`, `x >> 64 == 0`.
    fn narrow(&mut self, cond: &Expr, truth: bool) {
        match bare(cond) {
            Expr::Unary(u) if matches!(u.op, UnOp::Not(_)) => self.narrow(&u.expr, !truth),
            Expr::Binary(b) => {
                let (l, r) = (&*b.left, &*b.right);
                match (&b.op, truth) {
                    (BinOp::And(_), true) | (BinOp::Or(_), false) => {
                        self.narrow(l, truth);
                        self.narrow(r, truth);
                    }
                    (BinOp::Lt(_), true) | (BinOp::Ge(_), false) => self.under(l, r, true),
                    (BinOp::Le(_), true) | (BinOp::Gt(_), false) => self.under(l, r, false),
                    (BinOp::Gt(_), true) | (BinOp::Le(_), false) => self.under(r, l, true),
                    (BinOp::Ge(_), true) | (BinOp::Lt(_), false) => self.under(r, l, false),
                    (BinOp::Eq(_), true) | (BinOp::Ne(_), false) => {
                        self.under(l, r, false);
                        self.under(r, l, false);
                    }
                    _ => {}
                }
            }
            // (0..256).contains(&x)
            Expr::MethodCall(m) if truth && m.method == "contains" && !self.own("contains", true) => {
                if let (Expr::Range(r), Some(x)) = (bare(&m.receiver), m.args.first()) {
                    let x = match bare(x) {
                        Expr::Reference(r) => &r.expr,
                        x => x,
                    };
                    if let Some(end) = &r.end {
                        self.under(x, end, matches!(r.limits, syn::RangeLimits::HalfOpen(_)));
                    }
                }
            }
            _ => {}
        }
    }

    /// `small` is at most `big`, or less than it.
    fn under(&mut self, small: &Expr, big: &Expr, less: bool) {
        let k = self.known(big);
        // 64 <= x.leading_zeros()
        if let (Expr::MethodCall(m), Some(n)) = (bare(big), self.known(small).exact) {
            if m.method == "leading_zeros" && !self.own("leading_zeros", true) {
                let zeros = u32::try_from(n + u128::from(less)).unwrap_or(128);
                if let Some(i) = self.known(&m.receiver).int.filter(|i| !i.signed) {
                    self.cap(&m.receiver, i.max().checked_shr(zeros).unwrap_or(0));
                }
            }
        }
        let Some(max) = k.max() else { return };
        let max = if less { max.saturating_sub(1) } else { max };
        // x >> n is at most max
        if let Expr::Binary(b) = bare(small) {
            if let (BinOp::Shr(_), Some(n)) = (&b.op, self.known(&b.right).exact) {
                let n = u32::try_from(n).unwrap_or(128);
                let room = max.checked_add(1).and_then(|m| m.checked_mul(1u128.checked_shl(n)?));
                if let Some(room) = room {
                    self.cap(&b.left, room - 1);
                }
            }
            return;
        }
        self.cap(small, max);
    }

    /// The name `e` is at most `max` from here to the end of this block, if nothing can write it again.
    fn cap(&mut self, e: &Expr, max: u128) {
        let Some(name) = name_of(e) else { return };
        let Some(k) = self.local(&name).cloned() else { return };
        let (true, Some(now)) = (k.fixed, k.max()) else {
            return;
        };
        let k = Known {
            size: Some(Size::UpTo(now.min(max))),
            ..k
        };
        self.scopes.last_mut().unwrap().insert(name, k);
    }

    /// Whether a shift of `value` by `by` can lose nothing.
    fn keeps(&self, value: &Known, by: &Expr, how: How) -> bool {
        let n = self.known(by);
        if n.exact == Some(0) || (value.constant && n.constant) {
            return true;
        }
        let Some(size) = value.size else { return false };
        let fits = |by: u128| match (value.int, size) {
            (Some(i), _) if by >= i.width.into() => false,
            (Some(i), Size::UpTo(m)) => m <= i.max() >> by,
            (Some(i), Size::Signed(bits)) => u128::from(bits) + by <= i.width.into(),
            (None, _) => false,
        };
        if n.max().is_some_and(fits) {
            return true;
        }
        // `1 << n`, and a byte put at `8 * n`: past the top is a shift as wide as the type, which fails
        let Size::UpTo(m) = size else { return false };
        if n.exact.is_some() {
            return false;
        }
        let whole = step(by);
        let slots = |i: Int| !i.signed && u128::from(i.width) % whole == 0;
        let slots = whole.is_power_of_two() && value.int.is_some_and(slots);
        how == How::Stops && (m <= 1 || (slots && u128::from(128 - m.leading_zeros()) <= whole))
    }

    fn shift(&mut self, whole: &impl Spanned, op: Span, value: &Expr, by: &Expr, how: How, assigns: bool) {
        let k = self.known(value);
        if self.keeps(&k, by, how) {
            return;
        }
        let value_text = written(bare(value));
        let shown = value_text.clone().unwrap_or_else(|| "this value".into());
        let name = |s: &str| {
            if value_text.is_some() {
                format!("`{s}`")
            } else {
                s.to_string()
            }
        };
        let amount = written(by).unwrap_or_else(|| "n".into());
        let what = written(whole).unwrap_or_else(|| "this shift".into());
        let what = if what == "this shift" {
            what
        } else {
            format!("`{what}`")
        };
        let msg = format!(
            "{what} can drop the top bits of {}, and nothing stops it.",
            name(&shown)
        );
        let label = match (k.int, self.known(by).exact) {
            (Some(i), Some(n)) if n < i.width.into() => {
                let room = i.width - u32::from(i.signed) - n as u32;
                format!(
                    "only a value under 2^{room} survives this, and {} can be larger",
                    name(&shown)
                )
            }
            _ => "bits pushed past the top are gone, and the program goes on".to_string(),
        };
        // `a + b` needs its parentheses before a method
        let recv = match bare(value) {
            Expr::Binary(_) | Expr::Cast(_) | Expr::Unary(_) => format!("({shown})"),
            _ if value_text.is_none() => "x".to_string(),
            _ => shown.clone(),
        };
        let fix = if assigns {
            format!("{recv} = {recv}.checked_mul(1 << {amount})")
        } else {
            format!("{recv}.checked_mul(1 << {amount})")
        };
        let (line, col, width) = body::place(whole.span(), op);
        self.out.push(
            Diag::error(msg, line, col, width, label)
                .with_code("SHI012")
                .with_help(format!(
                    "write `{fix}`, which is None when bits would be lost. overflow checks and `checked_shl` only \
                     look at the shift. to shift anyway, widen the value first (`as u128`), check it is small \
                     enough, or mask off the bits you mean to drop"
                )),
        );
    }
}

/// The walk: every expression once, in the order it runs, with what is known at that point.
impl Walk<'_> {
    fn block(&mut self, b: &Block) {
        self.scopes.push(HashMap::new());
        self.constants(b);
        for s in &b.stmts {
            match s {
                Stmt::Local(l) => {
                    if let Some(i) = &l.init {
                        self.expr(&i.expr);
                        if let Some((_, other)) = &i.diverge {
                            self.expr(other);
                        }
                    }
                    self.local_is(l);
                }
                Stmt::Expr(e, _) => self.expr(e),
                Stmt::Macro(m) => self.mac(&m.mac),
                Stmt::Item(Item::Fn(f)) => self.inner_fn(f),
                // the constants it is set from are in this block
                Stmt::Item(Item::Const(c)) => self.expr(&c.expr),
                Stmt::Item(Item::Static(s)) => self.expr(&s.expr),
                Stmt::Item(i) => self.inner_item(i),
            }
        }
        self.scopes.pop();
    }

    /// The constants a block has of its own, whatever ones of the same name are outside. The whole block sees
    /// them, what is above them too, and each other in any order.
    fn constants(&mut self, b: &Block) {
        let all: Vec<_> = (b.stmts.iter())
            .filter_map(|s| match s {
                Stmt::Item(Item::Const(c)) => Some(c),
                _ => None,
            })
            .collect();
        for round in 0..=all.len().min(DEEP as usize) {
            for c in &all {
                let said = self.typed(&c.ty);
                let int = said.int;
                let exact = if round == 0 { None } else { self.known(&c.expr).exact };
                let known = match exact {
                    Some(v) => Known::exactly(v, int),
                    None => said,
                };
                let known = Known {
                    constant: int.is_some(),
                    ..known
                };
                self.scopes.last_mut().unwrap().insert(c.ident.to_string(), known);
            }
        }
    }

    /// An `impl`, a `trait`, a `mod` or a macro written inside a function: none of its locals are seen there.
    fn inner_item(&mut self, item: &Item) {
        let (mut funcs, mut written) = (vec![], vec![]);
        macros(item, &self.home.module, &mut written);
        if !matches!(item, Item::Macro(_)) {
            body::functions(again(item), &self.home.module, &mut funcs);
        }
        let outer = std::mem::replace(&mut self.scopes, vec![HashMap::new()]);
        for m in &written {
            self.defined(m.name.is_some(), &m.tokens);
        }
        for f in &funcs {
            self.scopes = vec![HashMap::new()];
            for (p, t) in &f.params {
                let known = self.typed(t);
                self.bind(p, known);
            }
            self.block(&f.block);
        }
        self.scopes = outer;
    }

    /// The body of a macro. It is read as code whose `$names` could be anything, since they can: a shift that is
    /// safe for all of them passes. One that can't be read as code is refused if it has a shift in it.
    fn defined(&mut self, rules: bool, tokens: &TokenStream) {
        let bodies: Vec<TokenStream> = if rules {
            // `(pattern) => { body };`
            let all: Vec<TokenTree> = tokens.clone().into_iter().collect();
            let arrow = |i: usize| {
                let is = |at: usize, c: char| matches!(all.get(at), Some(TokenTree::Punct(p)) if p.as_char() == c);
                i > 1 && is(i - 2, '=') && is(i - 1, '>')
            };
            (all.iter().enumerate())
                .filter_map(|(i, t)| match t {
                    TokenTree::Group(g) if arrow(i) => Some(g.stream()),
                    _ => None,
                })
                .collect()
        } else {
            vec![tokens.clone()]
        };
        for b in bodies {
            if shift_in(&b).is_some() {
                self.unread(plain(b));
            }
        }
    }

    /// Tokens nothing else has read, with a shift in them.
    fn unread(&mut self, tokens: TokenStream) {
        let Some(at) = shift_in(&tokens) else { return };
        let braced = TokenTree::Group(proc_macro2::Group::new(proc_macro2::Delimiter::Brace, tokens.clone()));
        if let Ok(b) = syn::parse2::<Block>(braced.into()) {
            return self.block(&b);
        }
        if let Ok(f) = syn::parse2::<syn::File>(tokens) {
            return f.items.iter().for_each(|i| self.inner_item(i));
        }
        let (line, col, width) = body::place(at, at);
        self.out.push(
            Diag::error(
                "this shift is inside a macro, where nothing can tell how large the value is.".to_string(),
                line,
                col,
                width,
                "bits pushed past the top would be gone, and the program would go on".to_string(),
            )
            .with_code("SHI012")
            .with_help("write the shift in a fn, where its value has a type, and call that from the macro".to_string()),
        );
    }

    /// `f` with names of its own.
    fn scoped(&mut self, f: impl FnOnce(&mut Self)) {
        self.scopes.push(HashMap::new());
        f(self);
        self.scopes.pop();
    }

    fn all<'e>(&mut self, each: impl IntoIterator<Item = &'e Expr>) {
        for e in each {
            self.expr(e);
        }
    }

    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Block(b) if b.label.is_some() => {
                self.enter(b.label.as_ref(), false, |me| me.block(&b.block));
                self.inside.pop();
            }
            Expr::Block(b) => self.block(&b.block),
            Expr::Unsafe(b) => self.block(&b.block),
            Expr::Async(b) => self.block(&b.block),
            Expr::Loop(l) => {
                self.enter(l.label.as_ref(), true, |me| me.block(&l.body));
                self.inside.pop();
            }
            Expr::If(i) => self.branch(i),
            Expr::While(w) => {
                self.enter(w.label.as_ref(), true, |me| {
                    me.scoped(|me| {
                        me.expr(&w.cond);
                        me.narrow(&w.cond, true);
                        me.block(&w.body);
                    });
                });
                self.inside.pop();
            }
            Expr::Let(l) => {
                self.expr(&l.expr);
                let known = self.held(&l.expr, &l.pat);
                self.bind(&l.pat, known);
            }
            Expr::ForLoop(f) => {
                self.expr(&f.expr);
                self.enter(f.label.as_ref(), true, |me| {
                    me.scoped(|me| {
                        me.bind_each(&f.pat, &f.expr);
                        me.block(&f.body);
                    });
                });
                self.inside.pop();
            }
            Expr::Match(m) => {
                self.expr(&m.expr);
                let known = self.known(&m.expr);
                for a in &m.arms {
                    self.scoped(|me| {
                        me.arm(a, &m.expr, &known, true);
                        me.expr(&a.body);
                    });
                }
            }
            Expr::Closure(c) => self.closure(c, vec![]),
            Expr::Macro(m) => self.mac(&m.mac),
            // the right side only runs when the left was true, or for `||` false
            Expr::Binary(b) if matches!(b.op, BinOp::And(_) | BinOp::Or(_)) => {
                self.expr(&b.left);
                self.scoped(|me| {
                    me.narrow(&b.left, matches!(b.op, BinOp::And(_)));
                    me.expr(&b.right);
                });
                self.lets(&b.right);
            }
            Expr::Binary(b) => {
                self.all([&*b.left, &*b.right]);
                match &b.op {
                    BinOp::Shl(t) => self.shift(b, t.span(), &b.left, &b.right, How::Stops, false),
                    BinOp::ShlAssign(t) => self.shift(b, t.span(), &b.left, &b.right, How::Stops, true),
                    _ => {}
                }
            }
            Expr::MethodCall(m) => {
                self.expr(&m.receiver);
                for (place, a) in m.args.iter().enumerate() {
                    match bare(a) {
                        Expr::Closure(c) => self.closure(c, self.called_with(m, place)),
                        a => self.expr(a),
                    }
                }
                let name = m.method.to_string();
                if let (Some(how), Some(by)) = (shl_method(&name), m.args.first()) {
                    if !self.has(&self.known(&m.receiver), &name) {
                        self.shift(m, m.method.span(), &m.receiver, by, how, name == "shl_assign");
                    }
                }
                self.filled(m);
            }
            Expr::Call(c) => {
                self.all(&c.args);
                // u128::checked_shl(x, 64), Shl::shl(x, 64)
                if let (Some((last, how)), Some(value), Some(by)) =
                    (self.shl_path(&c.func), c.args.first(), c.args.get(1))
                {
                    if !self.has(&self.known(value), &last.to_string()) {
                        self.shift(c, last.span(), value, by, how, last == "shl_assign");
                    }
                } else {
                    self.expr(&c.func);
                }
            }
            // `.fold(x, Shl::shl)`: what it will be called with is out of sight
            Expr::Path(_) => {
                if let Some((last, _)) = self.shl_path(e) {
                    let (line, col, width) = body::place(e.span(), last.span());
                    let what = written(e).unwrap_or_else(|| last.to_string());
                    self.out.push(
                        Diag::error(
                            format!("`{what}` is handed on, so tock can't see what it shifts."),
                            line,
                            col,
                            width,
                            "bits pushed past the top are gone, and the program goes on",
                        )
                        .with_code("SHI012")
                        .with_help("write the shift out where it happens: `|x, n| x.checked_mul(1 << n)`"),
                    );
                }
            }
            Expr::Array(a) => self.all(&a.elems),
            Expr::Tuple(t) => self.all(&t.elems),
            Expr::Struct(s) => self.all(s.fields.iter().map(|f| &f.expr).chain(s.rest.as_deref())),
            Expr::Assign(a) => {
                self.all([&*a.left, &*a.right]);
                self.assigned(a);
            }
            Expr::Index(i) => self.all([&*i.expr, &*i.index]),
            Expr::Repeat(r) => self.all([&*r.expr, &*r.len]),
            Expr::Range(r) => self.all(r.start.as_deref().into_iter().chain(r.end.as_deref())),
            Expr::Return(r) => self.all(r.expr.as_deref()),
            Expr::Break(b) => {
                self.all(b.expr.as_deref());
                let name = b.label.as_ref().map(|l| l.ident.to_string());
                let of = self.inside.iter().rposition(|i| match &name {
                    Some(_) => i.name == name,
                    None => i.looped,
                });
                if let (Some(of), Some(e)) = (of, &b.expr) {
                    if self.inside[of].gives == Known::default() {
                        self.inside[of].gives = self.known(e).widest();
                    }
                }
            }
            Expr::Cast(c) => self.expr(&c.expr),
            Expr::Field(f) => self.expr(&f.base),
            Expr::Group(g) => self.expr(&g.expr),
            Expr::Paren(p) => self.expr(&p.expr),
            Expr::Reference(r) => self.expr(&r.expr),
            Expr::Try(t) => self.expr(&t.expr),
            Expr::Unary(u) => self.expr(&u.expr),
            Expr::RawAddr(r) => self.expr(&r.expr),
            Expr::Const(c) => self.block(&c.block),
            Expr::TryBlock(t) => self.block(&t.block),
            Expr::Await(a) => self.expr(&a.base),
            Expr::Yield(y) => self.all(y.expr.as_deref()),
            _ => {}
        }
    }

    /// A path that names a shift, unless it is a function the program wrote, whose body is read by itself.
    fn shl_path(&self, e: &Expr) -> Option<(proc_macro2::Ident, How)> {
        let Expr::Path(p) = bare(e) else { return None };
        let last = &p.path.segments.last()?.ident;
        let how = shl_method(&last.to_string())?;
        let path = path_of(e);
        if p.path.get_ident().is_some() && self.local(&path[0]).is_some() {
            return None;
        }
        self.meant(&path).is_empty().then(|| (last.clone(), how))
    }

    /// Whether a value is of a type the program gave a method of this name.
    fn has(&self, on: &Known, name: &str) -> bool {
        let all = self.world.returns.get(name);
        on.data.is_some() && all.is_some_and(|all| all.iter().any(|f| f.home.ty == on.data))
    }

    fn closure(&mut self, c: &syn::ExprClosure, with: Vec<Known>) {
        self.scoped(|me| {
            let mut with = with.into_iter();
            for p in &c.inputs {
                me.bind(p, with.next().unwrap_or_default());
            }
            me.expr(&c.body);
        });
    }

    /// The names a condition gives with `let`, which last as long as what it guards.
    fn lets(&mut self, e: &Expr) {
        match e {
            Expr::Let(l) => {
                let known = self.held(&l.expr, &l.pat);
                self.bind(&l.pat, known);
            }
            Expr::Binary(b) if matches!(b.op, BinOp::And(_)) => {
                self.lets(&b.left);
                self.lets(&b.right);
            }
            _ => {}
        }
    }

    fn branch(&mut self, i: &syn::ExprIf) {
        self.scoped(|me| {
            me.expr(&i.cond);
            me.narrow(&i.cond, true);
            me.block(&i.then_branch);
        });
        if let Some((_, other)) = &i.else_branch {
            self.scoped(|me| {
                me.narrow(&i.cond, false);
                me.expr(other);
            });
        } else if leaves(&i.then_branch) {
            self.narrow(&i.cond, false);
        }
    }

    /// The names a `for` binds, going over `over`.
    fn bind_each(&mut self, pat: &Pat, over: &Expr) {
        let known = self.gone_over(over);
        self.bind(pat, known);
    }

    /// A function inside a function sees none of its locals.
    fn inner_fn(&mut self, f: &syn::ItemFn) {
        let outer = std::mem::replace(&mut self.scopes, vec![HashMap::new()]);
        let bounds = body::bounds(&f.sig.generics);
        for a in &f.sig.inputs {
            if let syn::FnArg::Typed(t) = a {
                let known = self.handed(&t.ty, &bounds);
                self.bind(&t.pat, known);
            }
        }
        self.block(&f.block);
        self.scopes = outer;
    }

    fn mac(&mut self, m: &syn::Macro) {
        let (args, rest) = body::macro_parts(m);
        let outer = std::mem::replace(&mut self.given, true);
        self.all(&args);
        rest.into_iter().for_each(|r| self.unread(r));
        self.given = outer;
        self.required(m);
    }

    /// What is true after a `require!`.
    fn required(&mut self, m: &syn::Macro) {
        let (args, _) = body::macro_parts(m);
        let name = macro_name(m);
        // `require!` as the program writes it may check nothing
        if self.world.macros.iter().any(|d| d.name.as_ref() == Some(&name)) {
            return;
        }
        match (name.as_str(), args.as_slice()) {
            ("require" | "assert", [c, ..]) => self.narrow(c, true),
            ("forbid", [c, ..]) => self.narrow(c, false),
            ("require_gte", [a, b, ..]) => self.under(b, a, false),
            ("require_gt", [a, b, ..]) => self.under(b, a, true),
            _ => {}
        }
    }
}
