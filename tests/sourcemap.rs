//! rustc and anchor errors on the generated Rust point back at the `.tock`.

mod common;

use common::{find, fixture, resync, root};
use tock::remap::{Generated, Remap};
use tock::{transpile, Options, Pos};

fn ok(src: &str) -> tock::Output {
    transpile(src, &Options::default()).unwrap_or_else(|d| panic!("{d:?}"))
}

/// Where the generated text `gen` lands in the `.tock`, as the `.tock` line's text.
fn lands_on<'a>(o: &tock::Output, src: &'a str, gen: &str) -> &'a str {
    let (l, c) = find(&o.rust, gen);
    let p = o
        .map
        .lookup(l, c)
        .unwrap_or_else(|| panic!("`{gen}` (generated line {l}) maps nowhere"));
    src.lines().nth(p.line - 1).unwrap()
}

#[test]
fn rustc_columns_land_on_the_shi_token() {
    let src = fixture("rustc/counter.tock");
    let o = ok(&src);
    // (generated text, the token in it, the .tock text, the token in it)
    for (gen, tok, shi, shi_tok) in [
        ("= \"lots\";", "\"lots\"", "= \"lots\")", "\"lots\""),
        ("counter.step;", "step", "counter.step)", "step"),
        ("pub name: String", "String", "name: String", "String"),
    ] {
        let (gl, gc) = find(&o.rust, gen);
        let gc = gc + gen.find(tok).unwrap();
        let (sl, sc) = find(&src, shi);
        let sc = sc + shi.find(shi_tok).unwrap();
        let want = Pos {
            line: sl,
            col: sc,
            width: shi_tok.len(),
        };
        assert_eq!(o.map.span(gl, gc, tok.len()), Some(want), "{gen}");
    }
}

#[test]
fn every_kind_of_item_maps_home() {
    // the examples are a separate Cargo workspace, so a packaged crate doesn't have them
    let example =
        |name: &str| std::fs::read_to_string(root().join(format!("examples/trenches/programs/{name}/src/lib.tock")));
    let (Ok(src), Ok(desk)) = (example("print_feed"), example("desk")) else {
        return;
    };
    let o = ok(&src);
    for (gen, shi) in [
        ("declare_id!", "declare_id!(\""),
        ("pub type Ticker", "pub type Ticker"),
        ("pub const MAX_PRINT", "const MAX_PRINT"),
        ("pub struct Feed", "account Feed"),
        ("pub printed_at: i64", "printed_at: i64,"),
        ("pub struct Printed {", "event Printed"),
        ("pub struct ListTicker", "accounts ListTicker"),
        ("init,", "init"),
        ("pub admin: Signer", "admin,"),
        ("pub fn print(", "instruction fn print"),
        ("require!(value > 0", "require!(value > 0"),
        ("checked_add(1)", "add!(feed.prints)"),
        ("emit!(", "log!(Printed"),
        ("msg!(\"ticker listed\"", "log!(\"ticker listed\""),
        ("err!(ErrorCode::APrintIsWrittenOnce)", "err!(\"a print is written once"),
        ("fn a_print_cannot_be_edited", "fn a_print_cannot_be_edited"),
    ] {
        let line = lands_on(&o, &src, gen);
        assert!(line.contains(shi), "`{gen}` landed on `{line}`, wanted `{shi}`");
    }
    let src = desk;
    let o = ok(&src);
    for (gen, shi) in [
        ("system_program::transfer", "transfer_lamports!(caller"),
        ("anchor_spl::token::burn", "burn!"),
        ("realloc =", "resize ="),
        ("close = admin", "close"),
        ("panic!(\"the desk", "panic!("),
        ("try_from(fee)", "or_fail!("),
    ] {
        let line = lands_on(&o, &src, gen);
        assert!(line.contains(shi), "`{gen}` landed on `{line}`, wanted `{shi}`");
    }
}

#[test]
fn tock_s_own_lines_map_nowhere() {
    let o = ok(&fixture("rustc/counter.tock"));
    for gen in [
        "use anchor_lang::prelude::*;",
        "pub enum ErrorCode",
        "#[msg(\"failed\")]",
    ] {
        let (l, c) = find(&o.rust, gen);
        assert_eq!(o.map.lookup(l, c), None, "{gen}");
    }
}

#[test]
fn real_rustc_errors_point_at_the_program() {
    let src = fixture("rustc/counter.tock");
    let o = ok(&src);
    let stderr = resync(&fixture("rustc/cargo_check.stderr"), &o.rust);
    let files = vec![Generated {
        rs: "programs/counter/src/lib.rs".into(),
        program: "programs/counter/src/lib.tock".into(),
        src: src.clone(),
        map: o.map.clone(),
    }];
    let mut remap = Remap::new(std::path::Path::new("."), files, false);
    let mut out = vec![];
    for l in stderr.lines() {
        out.extend(remap.line(l));
    }
    out.extend(remap.finish());
    let text = out.join("\n");

    // rustc's own output passes through untouched, in order
    let mut at = 0;
    for l in stderr.lines() {
        let i = text[at..].find(l).unwrap_or_else(|| panic!("lost `{l}`:\n{text}"));
        at += i + l.len();
    }
    // and each error also points at the .tock
    let (l, c) = find(&src, "\"lots\"");
    let (vl, vc) = find(&src, "counter.step");
    let (nl, nc) = find(&src, "String");
    for want in [
        format!("  --> programs/counter/src/lib.tock:{l}:{}", c + 1),
        "        set!(counter.total = \"lots\");".to_string(),
        "^^^^^^ expected `u64`, found `&str`".to_string(),
        format!("  --> programs/counter/src/lib.tock:{vl}:{}", vc + "counter.".len() + 1),
        "^^^^ unknown field".to_string(),
        format!("  --> programs/counter/src/lib.tock:{nl}:{}", nc + 1),
        "fix it there: the .rs is written over.".to_string(),
    ] {
        assert!(text.contains(&want), "missing `{want}` in:\n{text}");
    }
    assert_eq!(text.matches("lib.tock:").count(), 3, "{text}");
    assert_eq!(text.matches("mapped from programs/counter/src/lib.rs:").count(), 3);
}

#[test]
fn errors_in_tock_s_own_code_say_so() {
    let src = fixture("rustc/counter.tock");
    let o = ok(&src);
    let (l, _) = find(&o.rust, "pub enum ErrorCode");
    let files = vec![Generated {
        rs: "src/lib.rs".into(),
        program: "src/lib.tock".into(),
        src,
        map: o.map,
    }];
    let mut remap = Remap::new(std::path::Path::new("."), files, false);
    let mut out = vec![];
    for line in [
        "error[E0000]: something".to_string(),
        format!("  --> src/lib.rs:{l}:1"),
        "   |".to_string(),
        String::new(),
    ] {
        out.extend(remap.line(&line));
    }
    let text = out.join("\n");
    assert!(text.contains("is tock's own code, not a line you wrote"), "{text}");
    assert!(!text.contains("lib.tock:"), "{text}");
}
