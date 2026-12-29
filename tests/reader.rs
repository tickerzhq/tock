//! The words tock was written in until December 2026 stay out of everything a reader sees: programs,
//! docs, the site, the tour, the Labs, the editor grammar, the live loop's feed and the film's copy of it.
//!
//! The words come from src/old.rs, so a word added there is looked for here. A file may hold one only when
//! it is about the old words or is a record of what was written then, and it is named below with why.

use std::{collections::BTreeSet, path::Path, process::Command};
use tock::{dialect::Place, old};

/// Paths that may hold an old word. A folder ends in `/`.
const ALLOWED: [(&str, &str); 26] = [
    // the old words themselves, and the one path that reads them
    ("src/old.rs", "the table"),
    ("docs/old-words.md", "the page about them"),
    ("docs/checks/SHI011.md", "the page of the error that refuses one"),
    (
        "site/src/lib/tour-moved.mjs",
        "the old addresses of lessons, for the redirects",
    ),
    ("site/scripts/tree.mjs", "turns the study's renderer into today's words"),
    ("labs/app/plain.ts", "shows an old round of the loop in today's words"),
    // tests that an old program is refused or rewritten
    ("tests/reader.rs", "this file"),
    ("tests/old.rs", "tests the table"),
    (
        "tests/fixtures/old/",
        "old programs, and what the rewrite makes of them",
    ),
    (
        "tests/vintage.rs",
        "compares output with hashes pinned under the old name",
    ),
    (
        "site/wasm/tests/bridge.rs",
        "tests the rewrite in the WebAssembly build",
    ),
    ("site/scripts/loop.test.mjs", "tests an old round of the loop"),
    ("labs/tests/plain.test.mjs", "tests an old round of the loop"),
    // records
    ("CHANGELOG.md", "says what each release had"),
    ("docs/log/", "the dated log"),
    ("hooks/commit-msg", "the rule for commit messages"),
    ("bench/evolve/", "a finished study"),
    ("bench/generations/", "a finished study"),
    ("bench/native/", "a finished study"),
    ("bench/old/", "the compiler the studies ran on, and its examples"),
    ("bench/results/", "recorded runs"),
    ("bench/teach/", "a study pinned to the compiler that grades it"),
    ("bench/test/bench.test.mjs", "tests a finished study"),
    ("bench/test/teach.test.mjs", "tests a finished study"),
    ("site/experiments/syntax/", "the recorded syntax study"),
    ("site/src/app/scoreboard/runs.json", "recorded runs"),
];

/// Files the guard must read, so a moved folder cannot take a page out of it unseen.
const READ: [&str; 12] = [
    "README.md",
    "docs/words.md",
    "docs/rules.md",
    "skills/tock/SKILL.md",
    "src/scaffold.rs",
    "editors/vscode/syntaxes/tock.tmLanguage.json",
    "examples/trenches/programs/desk/src/lib.shi",
    "rules/layoffs.shi",
    "site/web/home.shi",
    "site/src/data/loop.json",
    "film/loop.json",
    "labs/app/Evolution.tsx",
];

/// What the old compiler said around the words.
const BANTER: [&str; 5] = ["wagmi", "ngmi", "skill issue", "not on our watch", "fud"];

/// Every old word once, and what was said around them.
fn words() -> BTreeSet<&'static str> {
    let tables = old::WORDS
        .iter()
        .map(|w| w.0)
        .chain(old::FORMS.iter().map(|w| w.0))
        .chain(old::ACCOUNTS.iter().map(|w| w.0))
        .chain(old::GONE.iter().map(|w| w.0));
    tables.chain(BANTER).chain(["Cope"]).collect()
}

/// Whether `word`, standing alone in `line` between `before` and `after`, is the old word. Some are
/// also plain English, and those are the old word only where a program would write it.
fn is_old(word: &str, line: &str, before: &str, after: &str) -> bool {
    let first = before.trim().is_empty();
    match word {
        "W" => before.ends_with("-> "),
        "frame" => first && after.ends_with('{'),
        "ticker" => first && after.starts_with(' ') && !after.starts_with(" =") && after.contains(" = "),
        "cope" => after.starts_with(" {"),
        "Cope" => after.starts_with("::") || before.ends_with("enum "),
        "ape" => after.starts_with(" fn"),
        "bull" | "bear" => after.starts_with(' ') && after.ends_with('{'),
        "kol" | "graduate" => line.trim().strip_suffix(',') == Some(word) || before.contains("#[account("),
        "gm" | "liquidated" | "layoffs" | "ascend" | "fren" | "wen" | "bags" | "rekt" | "fired" | "bundled" | "mew"
        | "bullish" | "airdrop" | "audit" | "rug" | "honeypot" | "ponzi" => after.starts_with('!'),
        _ => true,
    }
}

fn found(words: &BTreeSet<&str>, text: &str) -> Vec<String> {
    let name = |c: char| c.is_alphanumeric() || c == '_';
    let mut hits = vec![];
    for (n, line) in text.lines().enumerate() {
        for word in words {
            for (at, _) in line.match_indices(word) {
                let (before, after) = (&line[..at], &line[at + word.len()..]);
                let alone = !before.ends_with(name) && !after.starts_with(name);
                if alone && is_old(word, line, before, after) {
                    hits.push(format!("{}: {word}", n + 1));
                }
            }
        }
    }
    hits
}

#[test]
fn no_old_word_comes_back_where_a_reader_looks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // a packaged crate is not a checkout, and holds only what this test read before it was packaged
    if !root.join(".git").exists() {
        return;
    }
    let listed = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(listed.status.success());
    let words = words();
    let (mut read, mut bad) = (vec![], vec![]);
    let mut used = BTreeSet::new();
    for path in String::from_utf8(listed.stdout).unwrap().lines() {
        // a deleted file is still listed until the deletion is staged; pictures, fonts and wasm are not text
        let Ok(bytes) = std::fs::read(root.join(path)) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else { continue };
        let allowed = ALLOWED
            .iter()
            .find(|(p, _)| *p == path || (p.ends_with('/') && path.starts_with(p)));
        if let Some((p, _)) = allowed {
            if !used.contains(p) && !found(&words, &text).is_empty() {
                used.insert(*p);
            }
            continue;
        }
        read.push(path.to_string());
        bad.extend(found(&words, &text).into_iter().map(|hit| format!("{path}:{hit}")));
    }
    assert!(
        bad.is_empty(),
        "an old word is back (docs/old-words.md names the new one):\n{}",
        bad.join("\n")
    );
    for must in READ {
        assert!(read.iter().any(|p| p == must), "{must} was not read");
    }
    let idle: Vec<&str> = ALLOWED.iter().map(|a| a.0).filter(|p| !used.contains(p)).collect();
    assert!(
        idle.is_empty(),
        "allowed an old word and holding none, so take it off the list: {idle:?}"
    );
}

#[test]
fn the_guard_finds_every_word() {
    let words = words();
    for (word, _, place) in old::WORDS {
        let src = match place {
            Place::Block | Place::BareBlock => format!("{word} Name {{"),
            Place::Alias => format!("{word} USDC = 6;"),
            Place::Fn => format!("{word} fn go()"),
            Place::Macro => format!("{word}!(x);"),
            Place::Attr => format!("#[{word}]"),
        };
        let src = if word == "cope" { "cope {".into() } else { src };
        assert!(!found(&words, &src).is_empty(), "{src}");
    }
    for src in [
        "bull x > 1 {",
        "-> W {",
        "deadass MASK: u8 = 31;",
        "ship it. wagmi",
        "    ser,\n",
        "rug!(pool);",
        "lib.shi: skill issue.",
    ] {
        assert!(!found(&words, src).is_empty(), "{src}");
    }
    // the same letters in plain English and in other code
    for src in [
        "a time frame",
        "$LAYOFFS counts layoffs",
        "the ticker of an index",
        "an audit of the code",
        "graduate students",
        "a bear market",
        "`pub const`",
        "a serial number",
        "W = 3",
    ] {
        assert_eq!(found(&words, src), Vec::<String>::new(), "{src}");
    }
}
