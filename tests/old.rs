//! The old words. A program that uses one is refused with SHI011, which names the word to write.
//! `tock plain` rewrites the file. Records written before December 2026 are read through that same
//! rewrite, on request. This is the only test file that may use an old word as code.

mod common;

use common::{fixture, root, scratch};
use std::collections::BTreeSet;
use std::process::{Command, Output};
use tock::old::{self, rewrite};
use tock::rule::{hex, sha256};
use tock::{transpile, Options};

/// tests/fixtures/old: programs as they were. `now/` holds what `tock plain` makes of each.
const PROGRAMS: [&str; 4] = ["desk", "print_feed", "layoffs", "rest"];

fn tock(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tock"))
        .args(args)
        .current_dir(root())
        .env("NO_COLOR", "1")
        .output()
        .expect("run tock")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Every old word, and what it is now, from the tables in src/old.rs.
fn all() -> Vec<(&'static str, &'static str)> {
    let mut v: Vec<_> = old::WORDS.iter().map(|(a, b, _)| (*a, *b)).collect();
    v.extend(old::FORMS);
    v.extend(old::ACCOUNTS);
    v.extend(old::GONE);
    v
}

#[test]
fn every_old_word_is_refused_and_the_message_names_the_new_one() {
    let mut refused = BTreeSet::new();
    for p in PROGRAMS {
        let src = fixture(&format!("old/{p}.shi"));
        let diags = match p {
            "layoffs" => tock::rule::from_source(&src).unwrap_err(),
            _ => transpile(&src, &Options::default()).unwrap_err(),
        };
        for d in &diags {
            assert!(d.is_error(), "{d:?}");
            assert_eq!(
                d.code,
                Some("SHI011"),
                "{p}: an old word is the only thing reported: {d:?}"
            );
            let word = d.msg.split('`').nth(1).unwrap().to_string();
            for (_, now) in all().iter().filter(|(w, _)| *w == word).take(1) {
                let now = if word == "cuz" { "write the message alone" } else { now };
                let first = now.split(['<', '(']).next().unwrap().trim();
                assert!(
                    d.label.contains(first) || word == "ticker" || word == "printer_go_brrr" || word == "W",
                    "{word}: the message does not name `{now}`: {}",
                    d.label
                );
            }
            refused.insert(word);
        }
    }
    let accounts: BTreeSet<_> = old::ACCOUNTS.iter().map(|(a, _)| *a).collect();
    for (word, _) in all() {
        assert!(
            refused.contains(word) || accounts.contains(word),
            "`{word}` is never refused in tests/fixtures/old: {refused:?}"
        );
    }
}

#[test]
fn one_word_is_reported_once_with_the_command_that_fixes_the_file() {
    let src =
        "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");\ndeadass A: u64 = 1;\ndeadass B: u64 = 2;\n";
    let d = transpile(src, &Options::default()).unwrap_err();
    assert_eq!(d.len(), 1, "{d:?}");
    let said = d[0].render("lib.tock", src, false);
    for want in [
        "error[SHI011]: `deadass` is an old word (2 places).",
        " --> lib.tock:2:1",
        "write `pub const`",
        "`tock plain <file> --write` rewrites the whole file",
    ] {
        assert!(said.contains(want), "missing `{want}` in\n{said}");
    }
}

#[test]
fn plain_rewrites_every_fixture_to_the_file_beside_it() {
    for p in PROGRAMS {
        let now = rewrite(&fixture(&format!("old/{p}.shi"))).unwrap();
        assert_eq!(now.source, fixture(&format!("old/now/{p}.shi")), "{p}");
        let left: BTreeSet<_> = now
            .left
            .iter()
            .map(|d| d.msg.split('`').nth(1).unwrap().to_string())
            .collect();
        let gone: BTreeSet<_> = old::GONE
            .iter()
            .map(|(w, _)| w.to_string())
            .chain(["wen_moon".to_string()])
            .collect();
        assert!(left.is_subset(&gone), "{p}: {left:?} should have a rewrite");
        let again = rewrite(&now.source).unwrap();
        assert_eq!(again.source, now.source, "{p}: a second rewrite changed it");
        assert!(again.renamed.is_empty(), "{p}: {:?}", again.renamed);
    }
}

#[test]
fn a_rewritten_program_that_needs_no_hand_compiles() {
    for f in ["degen_desk", "lend", "print_feed", "vault"] {
        let src = std::fs::read_to_string(root().join(format!("bench/old/examples/{f}.shi"))).unwrap();
        assert!(transpile(&src, &Options::default()).is_err(), "{f} is in the old words");
        let now = rewrite(&src).unwrap();
        let compiled = transpile(&now.source, &Options::default());
        assert_eq!(compiled.is_ok(), now.left.is_empty(), "{f}: {:?}", compiled.err());
    }
}

#[test]
fn a_published_rule_keeps_its_hash_through_the_rewrite() {
    let old = fixture("old/layoffs.shi");
    assert!(tock::rule::from_source(&old).is_err());
    let now = tock::rule::from_source(&rewrite(&old).unwrap().source)
        .unwrap()
        .remove(0);
    let shipped = std::fs::read_to_string(root().join("rules/layoffs/rule.json")).unwrap();
    assert_eq!(now.json(), shipped.trim_end());
    let today = std::fs::read_to_string(root().join("rules/layoffs.tock")).unwrap();
    assert_eq!(now.hash(), tock::rule::from_source(&today).unwrap()[0].hash());
}

#[test]
fn old_words_are_ordinary_names_where_they_are_not_keywords() {
    let src = r#"declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");
program names {
    account Book { frame: u64, ticker: u64, cope: u64, wen: u64, bags: u64, layoffs: u64 }
    accounts Touch {
        #[account(mut, public)]
        book: Account<Book>,
        ser: Signer,
    }
    instruction fn touch(ctx, frame: u64, anon: u64) -> Result<()> {
        let bags = get!(book.frame);
        let ape = bags + anon;
        if ape > frame { set!(book.ticker = ape); } else { add!(book.wen, frame); }
        log!("a frame, a ticker and {} bags", bags);
        Ok(())
    }
}
"#;
    transpile(src, &Options::default()).unwrap_or_else(|d| panic!("{d:?}"));
    assert_eq!(rewrite(src).unwrap().source, src);
}

#[test]
fn a_taken_name_keeps_the_old_account_and_spells_its_type() {
    let src = "stealth_launch p {\n    frame T { n: u64 }\n    cap_table Go {\n        #[account(mut)]\n        t: Account<T>,\n        ser,\n    }\n    lock_in fn go(ctx, caller: u64) -> W {\n        mark_to_market!(t.n = caller);\n        were_so_back!()\n    }\n}\n";
    let now = rewrite(src).unwrap();
    assert!(now.source.contains("#[account(mut)] ser: Signer,"), "{}", now.source);
    assert!(now.renamed.is_empty());
}

#[test]
fn strings_stay_and_the_money_comment_is_reworded() {
    let src = "stealth_launch p {\n    /// not financial advice, a doc line\n    // not financial advice\n    lock_in fn go(ctx) -> W { probably_nothing!(\"// not financial advice {}\", 1); were_so_back!() }\n}\n";
    let now = rewrite(src).unwrap().source;
    assert!(now.contains("log!(\"// not financial advice {}\", 1)"), "{now}");
    assert!(now.contains("\n    // moves money\n"), "{now}");
}

#[test]
fn every_program_in_the_repository_is_already_in_todays_words() {
    let listed = Command::new("git")
        .args(["ls-files", "--", "*.tock", "*.shi"])
        .current_dir(root())
        .output();
    let Ok(listed) = listed else { return };
    let mut n = 0;
    for f in text(&listed.stdout).lines() {
        // records and their inputs, in the words they were written in: docs/old-words.md
        if [
            "bench/old/",
            "bench/teach/",
            "bench/generations/",
            "tests/fixtures/old/",
        ]
        .iter()
        .any(|d| f.starts_with(d))
        {
            continue;
        }
        let src = std::fs::read_to_string(root().join(f)).unwrap_or_default();
        if let Ok(now) = rewrite(&src) {
            assert_eq!(now.source, src, "{f}: `tock plain {f} --write` changes it");
            assert!(now.left.is_empty(), "{f}: {:?}", now.left);
        }
        n += 1;
    }
    assert!(n == 0 || n > 60, "only {n} programs");
}

#[test]
fn check_refuses_an_old_file_and_old_words_reads_it() {
    let rule = "tests/fixtures/old/layoffs.shi";
    let hash = |args: &[&str]| tock(args);
    let refused = hash(&["rule", rule, "--emit", "hash"]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(refused.stdout.is_empty());
    assert!(
        text(&refused.stderr).contains("error[SHI011]: `no_cap` is an old word."),
        "{}",
        text(&refused.stderr)
    );
    let read = hash(&["rule", rule, "--emit", "hash", "--old-words"]);
    let today = hash(&["rule", "rules/layoffs.tock", "--emit", "hash"]);
    assert!(read.status.success(), "{}", text(&read.stderr));
    assert_eq!(text(&read.stdout), text(&today.stdout));

    let desk = "bench/old/examples/vault.shi";
    let json = tock(&["check", desk, "--json"]);
    assert_eq!(json.status.code(), Some(1));
    for l in text(&json.stdout).lines() {
        let v: serde_json::Value = serde_json::from_str(l).unwrap();
        assert_eq!(v["code"], "SHI011", "{l}");
    }
    assert!(tock(&["check", desk, "--old-words"]).status.success());
}

#[test]
fn plain_prints_a_file_and_writes_a_folder_back() {
    let dir = scratch("plain");
    let one = dir.join("old.shi");
    std::fs::write(&one, fixture("old/layoffs.shi")).unwrap();
    let at = |a: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_tock"))
            .args(a)
            .current_dir(&dir)
            .env("NO_COLOR", "1")
            .output()
            .unwrap()
    };
    let printed = at(&["plain", "old.shi"]);
    assert!(printed.status.success(), "{}", text(&printed.stderr));
    assert_eq!(text(&printed.stdout), fixture("old/now/layoffs.shi"));
    assert_eq!(
        std::fs::read_to_string(&one).unwrap(),
        fixture("old/layoffs.shi"),
        "printing writes nothing"
    );

    let folder = at(&["plain", "."]);
    assert_eq!(folder.status.code(), Some(1));
    assert!(text(&folder.stderr).contains("add --write"), "{}", text(&folder.stderr));
    std::fs::write(dir.join("desk.shi"), fixture("old/desk.shi")).unwrap();
    let written = at(&["plain", ".", "--write"]);
    assert_eq!(
        written.status.code(),
        Some(1),
        "desk.shi has words only a person can replace"
    );
    assert_eq!(std::fs::read_to_string(&one).unwrap(), fixture("old/now/layoffs.shi"));
    assert_eq!(
        std::fs::read_to_string(dir.join("desk.shi")).unwrap(),
        fixture("old/now/desk.shi")
    );
    let err = text(&written.stderr);
    assert!(err.contains("the account `cabal` is now `admin`"), "{err}");
    assert!(err.contains("`trust_the_dev` is an old word"), "{err}");
}

#[test]
fn an_old_command_or_flag_says_its_new_name() {
    for (word, say) in old::COMMANDS {
        let args: Vec<&str> = if word.starts_with('-') {
            vec!["build", word]
        } else {
            vec![word]
        };
        let o = tock(&args);
        assert_eq!(o.status.code(), Some(1), "{word}");
        let err = text(&o.stderr);
        assert!(err.contains(&format!("`{word}`")) && err.contains(say), "{word}: {err}");
    }
}

#[test]
fn the_page_about_the_old_words_lists_every_one() {
    let doc = std::fs::read_to_string(root().join("docs/old-words.md")).unwrap();
    // The tables of words. The table after them lists the callers.
    let doc = doc.split("\n## Reading a record ").next().unwrap();
    let rows: BTreeSet<(String, String)> = doc
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let c: Vec<&str> = l.trim_matches('|').split(" | ").map(str::trim).collect();
            (c[0].trim_matches('`').to_string(), c[1].to_string())
        })
        .collect();
    let mut want: BTreeSet<(String, String)> = old::GONE.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    for (a, b) in old::WORDS
        .iter()
        .map(|(a, b, _)| (*a, *b))
        .chain(old::FORMS)
        .chain(old::ACCOUNTS)
    {
        want.insert((
            a.to_string(),
            if b.contains("only") {
                b.to_string()
            } else {
                format!("`{b}`")
            },
        ));
    }
    assert_eq!(rows, want, "docs/old-words.md and src/old.rs disagree");
}

/// The studies that searched other spellings ran on the compiler that read the old words. That
/// build is kept, byte for byte, so they can be run again.
#[test]
fn the_frozen_compiler_is_the_one_the_studies_ran_on() {
    for (file, want) in [
        (
            "tock.wasm",
            "09a0cdc44a6a9e70dd544fe8a6e4b7fd89ff8d57085fdc7c8854a7fe951d04f3",
        ),
        (
            "tock_wasm.js",
            "304d0c07013252818b9bcf798bcefddd1f8b21c14983929ecb9acb1ae604fd90",
        ),
    ] {
        // the published crate leaves bench/ out
        let Ok(bytes) = std::fs::read(root().join("bench/old").join(file)) else {
            return;
        };
        assert_eq!(hex(&sha256(&bytes)), want, "bench/old/{file}");
    }
}

/// An account on chain keeps the field names it was made with. Without this the vault compiles, and anyone can
/// empty it.
#[test]
fn a_stored_owner_is_still_an_owner_under_its_old_name() {
    for name in ["admin", "caller", "signer", "cabal", "ser", "anon"] {
        let src = fixture("open_vault.tock")
            .replace("admin: Pubkey", &format!("{name}: Pubkey"))
            .replace("        admin,\n", "        who,\n");
        let found = transpile(&src, &Options::default()).unwrap_err();
        assert!(
            found.iter().any(|d| d.code == Some("SHI001")),
            "{name} is not seen as an owner"
        );
    }
}
