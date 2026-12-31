//! What a program is called on disk: `name.tock`, and `name.shi` as it was called until December 2026.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tock::files::{is_experimental, is_program};

const PROGRAM: &str = include_str!("../examples/trenches/programs/vault/src/lib.tock");
const EXPERIMENTAL: &str = "fn main(input) { return input + 1 }\n";

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("files-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn tock(at: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tock"))
        .args(args)
        .current_dir(at)
        .output()
        .unwrap()
}

fn said(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr)
}

#[test]
fn both_names_open_and_nothing_else_does() {
    for (name, yes) in [
        ("a.tock", true),
        ("a.shi", true),
        ("a.rs", false),
        ("tock", false),
        ("a.tock.bak", false),
    ] {
        assert_eq!(is_program(Path::new(name)), yes, "{name}");
    }
}

#[test]
fn a_program_builds_the_same_rust_under_either_name() {
    let mut rust = vec![];
    for name in ["lib.tock", "lib.shi"] {
        let d = dir(&name.replace('.', "-"));
        std::fs::write(d.join(name), PROGRAM).unwrap();
        let o = tock(&d, &["build", ".", "--emit-only"]);
        assert!(o.status.success(), "{name}: {}", said(&o));
        let made = std::fs::read_to_string(d.join("lib.rs")).unwrap();
        assert!(made.contains(name), "the Rust names the file it was made from");
        rust.push(made.replace(name, "NAME"));
    }
    assert_eq!(rust[0], rust[1]);
}

#[test]
fn one_program_under_two_names_is_refused() {
    let d = dir("twins");
    for name in ["lib.tock", "lib.shi"] {
        std::fs::write(d.join(name), PROGRAM).unwrap();
    }
    let o = tock(&d, &["check", "."]);
    assert!(!o.status.success());
    assert!(said(&o).contains("the same program under two names"), "{}", said(&o));
}

#[test]
fn a_program_of_the_experimental_language_is_named_when_asked_for_and_passed_over_in_a_folder() {
    let d = dir("experimental");
    std::fs::write(d.join("double.tock"), EXPERIMENTAL).unwrap();
    let o = tock(&d, &["check", "double.tock"]);
    assert!(!o.status.success());
    assert!(said(&o).contains("the experimental language"), "{}", said(&o));
    let o = tock(&d, &["check", "."]);
    assert!(said(&o).contains("no tock programs under"), "{}", said(&o));
}

#[test]
fn every_program_in_the_repository_is_told_apart() {
    for (folder, experimental) in [
        ("bench/compiler/hand/programs", true),
        ("brand", true),
        ("film", true),
        ("site/run", true),
        ("rules", false),
        ("docs/exploits", false),
        ("site/web", false),
        ("examples/vintage", false),
    ] {
        let mut seen = 0;
        for e in std::fs::read_dir(common::root().join(folder)).expect(folder).flatten() {
            if !is_program(&e.path()) {
                continue;
            }
            let src = std::fs::read_to_string(e.path()).unwrap();
            assert_eq!(is_experimental(&src), experimental, "{}", e.path().display());
            seen += 1;
        }
        assert!(seen > 0, "{folder} has no program");
    }
}

/// `.shi` stays only where the name is part of a record: the archive, and the programs that test the old name.
#[test]
fn no_new_program_takes_the_old_name() {
    let o = Command::new("git")
        .args(["ls-files", "--", "*.shi"])
        .current_dir(common::root())
        .output()
        .unwrap();
    for f in String::from_utf8_lossy(&o.stdout).lines() {
        assert!(
            ["bench/old/", "bench/teach/", "tests/fixtures/old/"]
                .iter()
                .any(|d| f.starts_with(d)),
            "{f} should end in .tock"
        );
    }
}

#[test]
fn a_let_inside_a_program_is_not_the_other_language() {
    for src in [
        "program p {\ninstruction fn go(ctx) -> Result<()> {\nlet n = 1;\nOk(())\n}\n}",
        "/*\nlet me explain\n*/\nprogram p { }",
        "program p {\nconst OPEN: char = '{'; const TEXT: &str = \"}\";\nfn f() {\nlet n = 1;\n}\n}",
        "#[cfg(test)] mod t {\nlet x = 1;\n}",
        "program p {\n}\nconst HELP: &str = r##\"\nlet x = 1;\n\"##;",
        "const HELP: &str = r#\"\nsay \"hi\"\nlet x = 1;\nfn add(a, b)\n\"#;\nprogram p { }",
        "const HELP: &str = r\"\\\";\nprogram p {\nlet x = 1;\n}",
        "const HELP: &[u8] = br##\"\n\"#\nlet x = 1;\n\"##;",
        "program p {\nfn r#type() {\nlet x = 1;\n}\n}",
        "/* a /* b */\nlet me explain\n*/\nprogram p { }",
        "make!(\nlet x = 1;\n);",
        "fn helper(/* no arguments */) -> u8 { 7 }",
        "fn helper(/* a) /* b */ c */ ) -> u8 { 7 }",
        "fn helper(n /* a note */ : u8) -> u8 { n }",
        "fn helper( // a) note\n) -> u8 { 7 }",
        "fn helper(/* a note\nlet x = 1\n*/) -> u8 { 7 }",
        "fn helper(#[allow(unused)] x: u8) -> u8 { x }",
        "fn helper(#[cfg(all(unix, test))] x: u8, y: (u8, u8)) -> u8 { y.0 }",
        "fn helper(#[doc = \"a) \\\" b)\"] x: u8) -> u8 { x }",
    ] {
        assert!(!is_experimental(src), "{src}");
    }
    for src in [
        "let x = 1",
        "fn add(a, b) { a + b }",
        "# { a note\nlet x = 1",
        "fn f(a) {\n  a\n}\nlet x = f(1)",
        "print(\"{\")\nlet x = 1",
        "fn f() {\n  let r = 1 # a note {\n}\nlet x = 1",
        "# r\"\nlet x = 1",
        "const HELP: &str = r##\"\n{\n\"##;\nlet x = 1",
        "fn add(a /* a: u8 */, b) { a + b }",
        "fn add(a, b) { let c: u8 = f(a) }",
    ] {
        assert!(is_experimental(src), "{src}");
    }
}
