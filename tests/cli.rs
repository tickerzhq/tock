//! The `tock` binary: new, check, and build with errors mapped to the `.tock`.

mod common;

use common::{find, fixture, resync, scratch};
use std::path::Path;
use std::process::{Command, Output};

fn tock(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tock"))
        .args(args)
        .current_dir(cwd)
        .env("NO_COLOR", "1")
        .output()
        .expect("run tock")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn transpile(src: &str) -> tock::Output {
    tock::transpile(src, &tock::Options::default()).unwrap_or_else(|d| panic!("{d:?}"))
}

#[test]
fn demo_recounts_embedded_records_without_touching_the_working_directory() {
    let dir = scratch("demo");
    let demo = tock(&dir, &["demo"]);
    assert!(demo.status.success(), "{}", text(&demo.stderr));
    assert!(demo.stderr.is_empty());
    let output = text(&demo.stdout);
    for line in [
        "$PERM · New Orleans permit filings · archived sample",
        "period day = filingdate;",
        "2026-12-05    9 filings",
        "2026-12-07   23 filings",
        "2026-12-07   23 -> 22 filings",
        "tock demo --emit lean > Replay.lean",
        "lean Replay.lean",
        "https://tock.tickerz.com/play/lean",
    ] {
        assert!(output.contains(line), "missing {line} in {output}");
    }
    let rule = tock(
        common::root(),
        &["rule", "site/fixtures/lean/perm.tock", "--emit", "hash"],
    );
    assert!(rule.status.success());
    assert!(output.contains(text(&rule.stdout).trim()));
    assert!(std::fs::read_dir(dir).unwrap().next().is_none());
}

#[test]
fn demo_exports_only_the_original_count_proof() {
    let dir = scratch("demo-proof");
    let proof = tock(&dir, &["demo", "--emit", "lean"]);
    assert!(proof.status.success(), "{}", text(&proof.stderr));
    assert!(proof.stderr.is_empty());
    let count = tock(
        common::root(),
        &[
            "count",
            "site/fixtures/lean/perm.tock",
            "site/fixtures/lean/perm.csv",
            "--since",
            "2026-12-05",
            "--today",
            "2026-12-08",
            "--emit",
            "lean",
        ],
    );
    assert!(count.status.success(), "{}", text(&count.stderr));
    assert!(text(&proof.stdout).contains("theorem readingsAgree"));
    assert_eq!(text(&proof.stdout), text(&count.stdout));
    assert!(std::fs::read_dir(dir).unwrap().next().is_none());
}

#[test]
fn demo_rejects_unrelated_flags_and_extra_inputs() {
    let dir = scratch("demo-flags");
    for args in [
        &["demo", "other.csv"][..],
        &["demo", "--json"],
        &["demo", "--since", "2026-12-05"],
        &["demo", "--emit", "ts"],
        &["demo", "--emit", "lean", "--json"],
        &["demo", "--emit", "lean", "--emit", "lean"],
        &["demo", "--old-words"],
        &["rule", "rule.tock", "--emit", "lean"],
    ] {
        let out = tock(&dir, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert!(text(&out.stderr).contains("error:"), "{args:?}");
    }
}

#[test]
fn cargo_package_ships_the_demo_inputs() {
    let package = Command::new(env!("CARGO"))
        .args(["package", "--list", "--offline", "--locked", "--allow-dirty"])
        .current_dir(common::root())
        .output()
        .unwrap();
    assert!(package.status.success(), "{}", text(&package.stderr));
    let files = text(&package.stdout);
    for path in ["site/fixtures/lean/perm.tock", "site/fixtures/lean/perm.csv"] {
        assert!(files.lines().any(|file| file == path), "missing {path}");
    }
}

#[test]
fn a_candidate_rule_is_countable_but_cannot_settle() {
    let tmp = scratch("candidate-rule");
    let candidate = include_str!("../rules/layoffs.tock").replace("grade reference;", "grade candidate;");
    std::fs::write(tmp.join("rule.tock"), &candidate).unwrap();
    let o = tock(&tmp, &["rule", "rule.tock", "--emit", "json"]);
    assert!(!o.status.success());
    assert!(text(&o.stderr).contains("error[SHI009]"), "{}", text(&o.stderr));

    let count_only = candidate
        .lines()
        .filter(|line| !line.trim_start().starts_with("settle on "))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(tmp.join("rule.tock"), count_only).unwrap();
    let o = tock(&tmp, &["rule", "rule.tock", "--emit", "json"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    let json: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(json["grade"], "candidate");
    assert_eq!(json["settleable"], false);
    std::fs::write(tmp.join("claims.csv"), fixture("rules/ar539-from-2026-08-01.csv")).unwrap();
    let o = tock(&tmp, &["count", "rule.tock", "claims.csv", "--today", "2026-12-07"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(text(&o.stdout).lines().any(|line| line == "2026-08-01 172053"));
    for emit in ["anchor", "manifest"] {
        let o = tock(&tmp, &["rule", "rule.tock", "--emit", emit]);
        assert!(!o.status.success());
        assert!(o.stdout.is_empty());
        assert!(text(&o.stderr).contains("`grade reference`"), "{}", text(&o.stderr));
    }
}

#[test]
fn new_scaffolds_a_project_that_checks_out() {
    let tmp = scratch("new");
    let o = tock(&tmp, &["new", "my-app"]);
    assert!(o.status.success(), "{}{}", text(&o.stdout), text(&o.stderr));
    assert!(text(&o.stdout).contains("made my-app/"));

    let p = tmp.join("my-app");
    for f in [
        "Anchor.toml",
        "Cargo.toml",
        ".gitignore",
        "programs/my_app/Cargo.toml",
        "programs/my_app/src/lib.tock",
        "programs/my_app/src/lib.rs",
        "programs/my_app/tests/my_app.rs",
    ] {
        assert!(p.join(f).is_file(), "missing {f}");
    }
    let shi = std::fs::read_to_string(p.join("programs/my_app/src/lib.tock")).unwrap();
    let rs = std::fs::read_to_string(p.join("programs/my_app/src/lib.rs")).unwrap();
    let out = transpile(&shi);
    assert_eq!(out.rust, rs, "lib.rs is what lib.tock compiles to");
    assert!(out.diags.is_empty(), "{:?}", out.diags);
    assert_eq!(out.program.as_deref(), Some("my_app"));

    // one program id, in both places
    let id = shi.split("declare_id!(\"").nth(1).unwrap().split('"').next().unwrap();
    let anchor = std::fs::read_to_string(p.join("Anchor.toml")).unwrap();
    assert!(anchor.contains(&format!("my_app = \"{id}\"")), "{anchor}");
    let test = std::fs::read_to_string(p.join("programs/my_app/tests/my_app.rs")).unwrap();
    assert!(test.contains("my_app::instruction::Increment"), "{test}");

    let c = tock(&p, &["check", "--locked"]);
    assert!(c.status.success(), "{}{}", text(&c.stdout), text(&c.stderr));
    assert!(text(&c.stdout).contains("checked 1 file. 0 errors, 0 warnings."));

    // an existing project stays, and a name Rust can't use is refused
    assert!(!tock(&tmp, &["new", "my-app"]).status.success());
    for bad in ["MyApp", "fn", "9lives"] {
        let o = tock(&tmp, &["new", bad]);
        assert!(!o.status.success(), "{bad}");
        assert!(text(&o.stderr).contains("error:"), "{bad}");
    }
}

#[test]
fn check_fails_on_an_error() {
    let tmp = scratch("check-error");
    std::fs::write(tmp.join("lib.tock"), fixture("open_vault.tock")).unwrap();
    let o = tock(&tmp, &["check"]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(err.contains("error[SHI001]: anyone can write `vault`"), "{err}");
    assert!(err.contains(" --> lib.tock:14:9"), "{err}");
    assert!(err.contains("warning: no tests found."), "{err}");
    assert!(text(&o.stdout).contains("checked 1 file. 1 error, 1 warning."));
    assert!(text(&o.stdout).contains("failed"));
    assert!(!tmp.join("lib.rs").exists(), "check writes nothing");
}

#[test]
fn check_takes_a_single_file() {
    let tmp = scratch("check-one");
    std::fs::write(tmp.join("vault.tock"), fixture("open_vault.tock")).unwrap();
    std::fs::write(tmp.join("other.tock"), "this is not tock").unwrap();
    let o = tock(&tmp, &["check", "vault.tock"]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(err.contains(" --> vault.tock:14:9"), "{err}");
    assert!(!err.contains("no tests found"), "one file is not a project: {err}");
    assert!(
        text(&o.stdout).contains("checked 1 file. 1 error, 0 warnings."),
        "{}",
        text(&o.stdout)
    );
}

#[test]
fn check_json_is_one_object_per_line() {
    let tmp = scratch("check-json");
    std::fs::write(tmp.join("lib.tock"), fixture("open_vault.tock")).unwrap();
    std::fs::write(
        tmp.join("private.tock"),
        "instruction fn go(ctx) -> Result<()> { Ok(()) }",
    )
    .unwrap();
    let o = tock(&tmp, &["check", "--json"]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(text(&o.stderr), "", "--json keeps stderr quiet");
    let rows: Vec<serde_json::Value> = text(&o.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    let first = &rows[0];
    assert_eq!(first["severity"], "error");
    assert_eq!(first["code"], "SHI001");
    assert_eq!(first["label"], "any signer passes for `admin` here");
    assert_eq!(first["file"], "lib.tock");
    assert_eq!((first["line"].as_u64(), first["column"].as_u64()), (Some(14), Some(9)));
    assert_eq!(first["end_column"].as_u64(), Some(14));
    assert!(rows
        .iter()
        .any(|r| r["file"] == "private.tock" && r["severity"] == "error"));
    let none = rows.iter().find(|r| r["file"].is_null()).expect("the no-tests warning");
    assert!(none["line"].is_null());
}

#[test]
fn check_locked_catches_a_stale_rs() {
    let tmp = scratch("check-locked");
    assert!(tock(&tmp, &["new", "desk"]).status.success());
    let p = tmp.join("desk");
    let rs = p.join("programs/desk/src/lib.rs");
    let good = std::fs::read_to_string(&rs).unwrap();
    std::fs::write(&rs, good.replace("Ok(())", "Ok(()) // edited")).unwrap();

    let o = tock(&p, &["check", "--locked"]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(err.contains("`programs/desk/src/lib.rs` is stale."), "{err}");
    assert!(err.contains("it does not match the program it was made from"), "{err}");
    assert!(tock(&p, &["check"]).status.success(), "without --locked, stale is fine");

    std::fs::remove_file(&rs).unwrap();
    let o = tock(&p, &["check", "--locked"]);
    assert!(text(&o.stderr).contains("is missing"), "{}", text(&o.stderr));
}

/// `anchor build` fails with real rustc output (captured from a `cargo check` of
/// tests/fixtures/rustc/counter.tock). tock passes it through and points
/// each error at the .tock. A stand-in `anchor` on PATH replays that output.
#[cfg(unix)]
#[test]
fn build_points_rustc_errors_at_the_program() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = scratch("build-maps");
    assert!(tock(&tmp, &["new", "counter"]).status.success());
    let p = tmp.join("counter");
    let src = fixture("rustc/counter.tock");
    std::fs::write(p.join("programs/counter/src/lib.tock"), &src).unwrap();
    let stderr = resync(&fixture("rustc/cargo_check.stderr"), &transpile(&src).rust);
    std::fs::write(tmp.join("rustc.stderr"), stderr).unwrap();

    let bin = tmp.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let anchor = bin.join("anchor");
    std::fs::write(
        &anchor,
        "#!/bin/sh\ncat \"$(dirname \"$0\")/../rustc.stderr\" >&2\nexit 1\n",
    )
    .unwrap();
    std::fs::set_permissions(&anchor, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());

    let o = Command::new(env!("CARGO_BIN_EXE_tock"))
        .args(["build"])
        .current_dir(&p)
        .env("NO_COLOR", "1")
        .env("PATH", path)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    let (l, c) = find(&src, "\"lots\"");
    for want in [
        "error[E0308]: mismatched types\n  --> programs/counter/src/lib.rs:".to_string(),
        format!(
            "error[E0308]: mismatched types\n  --> programs/counter/src/lib.tock:{l}:{}",
            c + 1
        ),
        "^^^^^^ expected `u64`, found `&str`".to_string(),
        "error: could not compile `counter` (lib) due to 3 previous errors".to_string(),
    ] {
        assert!(err.contains(&want), "missing `{want}` in:\n{err}");
    }
    assert_eq!(err.matches("lib.tock:").count(), 3, "{err}");
    assert!(text(&o.stdout).contains("failed"));
}

#[test]
fn allowance_prints_a_wallet_policy_and_refuses_a_blank_check() {
    let tmp = scratch("allowance");
    let good = "allowance bot {
        unit USDC = 6;
        mint USDC = \"EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v\";
        cap USDC = 250;
        pay USDC => [\"7h44au9S2DwyKgAbsepUv459K59cEHBqE9EjSCtC15bi\"];
    }";
    std::fs::write(tmp.join("bot.tock"), good).unwrap();
    let o = tock(&tmp, &["allowance", "bot.tock", "--to", "turnkey"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let v: serde_json::Value = serde_json::from_str(&text(&o.stdout)).expect("JSON on stdout");
    assert_eq!(v["effect"], "EFFECT_ALLOW");
    let all = tock(&tmp, &["allowance", "bot.tock"]);
    let v: serde_json::Value = serde_json::from_str(&text(&all.stdout)).expect("JSON on stdout");
    assert!(
        v["cdp"].is_object() && v["turnkey"].is_object() && v["privy"].is_object(),
        "{v}"
    );
    assert!(
        text(&all.stderr).contains("note (cdp): CDP accepts any operation"),
        "{}",
        text(&all.stderr)
    );

    std::fs::write(tmp.join("bad.tock"), good.replace("cap USDC = 250;", "")).unwrap();
    let o = tock(&tmp, &["allowance", "bad.tock"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        text(&o.stderr).contains("error[SHI008]: `USDC` has no cap: that is a blank check."),
        "{}",
        text(&o.stderr)
    );
    assert!(
        text(&o.stdout).is_empty(),
        "nothing a wallet could take: {}",
        text(&o.stdout)
    );
}
