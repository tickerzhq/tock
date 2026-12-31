//! The words of the language: each is a keyword only where it counts, and a table can give some of
//! them another word. The old words are in tests/old.rs.

use std::fs;
use std::path::{Path, PathBuf};
use tock::dialect::{canonical_with, to_dialect, Place, Table, WORDS};
use tock::{transpile, Options};

fn shi_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() && !matches!(name.as_str(), "target" | "node_modules" | ".git" | "site") {
            shi_files(&p, out);
        } else if name.ends_with(".tock") {
            out.push(p);
        }
    }
}

#[test]
fn a_word_is_an_ordinary_name_everywhere_else() {
    // `program`, `account`, `errors` and `unit` as variables, fields and types stay what they are.
    let src = r#"
        declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");
        program names {
            account Book { unit: u64, errors: u64, program: u64 }
            accounts Touch {
                #[account(mut)]
                book: Account<Book>,
            }
            instruction fn touch(ctx, unit: u64) -> Result<()> {
                let errors = get!(book.errors);
                if errors > unit { set!(book.program = unit); } else { add!(book.unit, unit); }
                Ok(())
            }
        }
    "#;
    let out = transpile(src, &Options::default()).unwrap_or_else(|d| panic!("{d:?}"));
    assert!(out.rust.contains("pub unit: u64"), "{}", out.rust);
    assert!(out.rust.contains("pub mod names"), "{}", out.rust);
}

/// How a word is written where it counts, in the word table of docs/words.md.
fn form(word: &str, place: Place) -> String {
    match place {
        Place::Block => format!("`{word} Name {{ }}`"),
        Place::BareBlock => format!("`{word} {{ }}`"),
        Place::Alias => format!("`{word} Name = ...;`"),
        Place::Fn => format!("`{word} fn`"),
        Place::Macro => format!("`{word}!`"),
        Place::Attr => format!("`#[{word}]`"),
    }
}

#[test]
fn the_word_table_in_docs_is_words() {
    let doc = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/words.md")).unwrap();
    let rows: Vec<String> = doc
        .lines()
        .skip_while(|l| !l.starts_with("| word | what it is |"))
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .map(|l| l.trim_start_matches("| ").split(" | ").next().unwrap().to_string())
        .collect();
    let want: Vec<String> = WORDS.iter().map(|(word, place)| form(word, *place)).collect();
    assert_eq!(
        rows, want,
        "docs/words.md and dialect::WORDS disagree: the table lists every word, in order"
    );
    assert!(doc.contains(&format!("reads a tock program: {} of them", WORDS.len())));
}

const HEAD: &str = r#"declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");"#;

fn rust_of(src: &str) -> String {
    transpile(src, &Options::default())
        .unwrap_or_else(|d| panic!("{d:?}"))
        .rust
}

#[test]
fn slang_that_uses_plain_words_as_rust_compiles_as_it_always_did() {
    // Rust's own `const` and `type`, const generics, consts and types in impls and fn bodies,
    // and variables named like plain macros compared with `!=`: none of them is a keyword here.
    let src = format!(
        r#"{HEAD}
const MAX: u64 = 10;
type Amount = u64;

program probe {{
    account Feed {{ n: u64, mint: Pubkey }}

    accounts Touch {{
        #[account(mut)]
        feed: Account<Feed>,
        caller,
    }}

    struct Pair<const N: usize> {{ a: [u8; N] }}

    impl Feed {{
        const LIMIT: u64 = 5;
    }}

    trait Thing {{ type Out; }}
    impl Thing for Feed {{ type Out = u64; }}

    instruction fn touch(ctx, mint: Pubkey, set: u64, log: u64) -> Result<()> {{
        const LOCAL: u64 = 3;
        let get = get!(feed.n);
        require!(mint != get!(feed.mint), "same mint");
        require!(set != 0 && log != 1 && get != 2, "zero");
        anchor_lang::prelude::require!(set > 0, ErrorCode::Failed);
        set!(feed.n = set + LOCAL + MAX);
        Ok(())
    }}
}}
"#
    );
    let rust = rust_of(&src);
    for want in [
        "\nconst MAX: u64 = 10;",
        "\ntype Amount = u64;",
        "struct Pair<const N: usize>",
        "const LIMIT: u64 = 5;",
        "type Out = u64;",
        "const LOCAL: u64 = 3;",
        "require!(mint != ctx.accounts.feed.mint,",
        "require!(set != 0 && log != 1 && get != 2,",
        "anchor_lang::prelude::require!(set > 0, ErrorCode::Failed);",
    ] {
        assert!(rust.contains(want), "missing {want:?} in\n{rust}");
    }
    assert!(
        !rust.contains("pub const MAX") && !rust.contains("pub type Amount"),
        "{rust}"
    );
}

#[test]
fn a_keyword_is_underlined_for_its_own_length() {
    let src = "unit USDC = x;\ninstruction fn f(ctx) -> Result<()> { Ok(()) }\n";
    let d = transpile(src, &Options::default()).unwrap_err();
    let at = |line: usize| {
        d.iter()
            .find(|x| x.line == line && x.col == 0)
            .unwrap_or_else(|| panic!("{d:?}"))
    };
    assert_eq!((at(1).col, at(1).width), (0, 4), "{d:?}");
    assert_eq!((at(2).col, at(2).width), (0, 11), "{d:?}");
}

fn shipped() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![];
    for dir in ["examples", "docs", "rules"] {
        shi_files(&root.join(dir), &mut files);
    }
    files
}

// ---------------------------------------------------------------------------------------------
// A dialect as data: `transpile_with` reads other words for the same keywords.

fn table(json: &str) -> Table {
    Table::parse(json).unwrap_or_else(|e| panic!("{e}: {json}"))
}

/// A new word for every keyword.
fn renamed() -> Table {
    let rows: Vec<String> = WORDS
        .iter()
        .map(|(w, p)| format!("[\"zz_{w}\", \"{w}\", \"{}\"]", p.name()))
        .collect();
    table(&format!("{{\"words\": [{}]}}", rows.join(", ")))
}

#[test]
fn every_shipped_program_reads_back_from_a_table_token_for_token() {
    let t = renamed();
    t.check().unwrap();
    assert_eq!(Table::parse(&t.json()).unwrap(), t);
    let (mut programs, mut rules) = (0, 0);
    for f in shipped() {
        let src = fs::read_to_string(&f).unwrap();
        t.check_program(&src)
            .unwrap_or_else(|e| panic!("{}: the side condition fails: {e}", f.display()));
        let written = to_dialect(&src, &t).unwrap();
        // paper_rules is plain functions: no account, no instruction, no word of tock's own.
        let own_words = !f.ends_with("paper_rules/src/lib.tock");
        assert_eq!(written != src, own_words, "{}: {written}", f.display());
        // the theorem in lean/Dialect.lean, on the real tokens
        let back = canonical_with(written.parse().unwrap(), &t.word_refs()).to_string();
        let tokens: proc_macro2::TokenStream = src.parse().unwrap();
        assert_eq!(back, tokens.to_string(), "{}: did not read back", f.display());
        let with = tock::transpile_with(&written, &Options::default(), &t.word_refs()).map(|o| o.rust);
        match transpile(&src, &Options::default()) {
            Ok(o) => {
                assert_eq!(with.unwrap(), o.rust, "{}", f.display());
                programs += 1;
            }
            Err(d) => {
                let codes = |d: &[tock::Diag]| d.iter().map(|x| (x.line, x.code)).collect::<Vec<_>>();
                assert_eq!(codes(&with.unwrap_err()), codes(&d), "{}", f.display());
                rules += 1;
            }
        }
    }
    assert!(programs >= 13 && rules >= 8, "{programs} compiled, {rules} refused");
}

#[test]
fn a_table_is_tried_without_committing_it() {
    // an invented word for `get`, read through the table first
    let t = table(r#"{"words": [["fetch", "get", "Macro"]]}"#);
    t.check().unwrap();
    let source = format!(
        "{HEAD}\nprogram probe {{\n    account Feed {{ n: u64 }}\n    accounts Touch {{\n        #[account(mut)]\n        feed: Account<Feed>,\n        caller,\n    }}\n    instruction fn touch(ctx, n: u64) -> Result<()> {{\n        set!(feed.n = get!(feed.n) + n);\n        Ok(())\n    }}\n}}\n"
    );
    t.check_program(&source).unwrap();
    let written = to_dialect(&source, &t).unwrap();
    assert!(written.contains("set!(feed.n = fetch!(feed.n) + n);"), "{written}");
    let with = tock::transpile_with(&written, &Options::default(), &t.word_refs()).unwrap();
    assert_eq!(with.rust, rust_of(&source));
    // the default compiler does not know the word: `fetch!` stays the user's own macro
    assert_ne!(
        transpile(&written, &Options::default()).map(|o| o.rust).ok(),
        Some(rust_of(&source))
    );
}

#[test]
fn a_table_that_breaks_a_side_condition_is_refused() {
    let one = |w: &str, source: &str, place: &str| format!(r#"{{"words": [["{w}", "{source}", "{place}"]]}}"#);
    for (json, why) in [
        (one("fn", "instruction", "Fn"), "Rust keyword"),
        (one("match", "get", "Macro"), "Rust keyword"),
        (one("2x", "get", "Macro"), "not a Rust identifier"),
        (one("if", "get", "Macro"), "Rust keyword"),
        (one("resize", "get", "Macro"), "already means something"),
        (one("fetch", "get", "Block"), "not a keyword at Block"),
        (one("fetch", "nonsense", "Macro"), "not a keyword"),
        (one("set", "get", "Macro"), "another keyword's word"),
        (one("add", "get", "Macro"), "another keyword's word"),
        (
            r#"{"words": [["fetch", "get", "Macro"], ["fetch", "set", "Macro"]]}"#.into(),
            "used twice",
        ),
        (
            r#"{"words": [["fetch", "get", "Macro"], ["read", "get", "Macro"]]}"#.into(),
            "two words",
        ),
        (one("pub const", "get", "Macro"), "not a Rust identifier"),
        // an old word stays refused, under any table
        (one(tock::old::WORDS[0].0, "get", "Macro"), "already means something"),
    ] {
        let e = table(&json).check().unwrap_err();
        assert!(e.contains(why), "{json}: {e}");
    }
    for bad in [
        "",
        "[]",
        r#"{"words": [["a", "b"]]}"#,
        r#"{"words": [], "extra": []}"#,
        r#"{"words": [] } x"#,
    ] {
        assert!(Table::parse(bad).is_err(), "{bad}");
    }
    // the program's side: an invented word already a name, and a table word where a keyword counts
    let t = table(&one("fetch", "get", "Macro"));
    let e = t.check_program("let fetch = 1;").unwrap_err();
    assert!(e.contains("already an identifier"), "{e}");
    let e = t.check_program("fn f() { fetch!(a.b) }").unwrap_err();
    assert!(e.contains("would be read as `get`"), "{e}");
    t.check_program("fn f() { get!(a.b) }").unwrap();
    // a keyword that keeps its own word may also be a name, as it may in tock
    let kept = table(&one("get", "get", "Macro"));
    kept.check().unwrap();
    kept.check_program("let get = 1; x!(get); get!(a.b);").unwrap();
}
