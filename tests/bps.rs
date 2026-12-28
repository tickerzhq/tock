//! Compile the real expansion. Only the Anchor error plumbing is replaced on the host.
mod common;
use std::process::Command;

#[test]
fn checked_bps_operands_and_floor_division() {
    let src = r#"
        fn wide(a: u128, r: u128) -> W<u64> { were_so_back!(bps!(a, r)) }
        fn signed(a: i128, r: i64) -> W<u64> { were_so_back!(bps!(a, r)) }
        fn ordinary(a: u64) -> W<u64> { were_so_back!(bps!(a, 250)) }
    "#;
    let out = tock::transpile(src, &tock::Options::default()).unwrap_or_else(|e| panic!("{e:?}"));
    let (calls, rest) = out.rust.split_once("/// Error codes.").unwrap();
    let (_, helper) = rest.split_once("/// bps!(").unwrap();
    let host = r#"
        #[derive(Debug, PartialEq)]
        enum Cope { FundsAreNotSafu }
        type Result<T> = std::result::Result<T, Cope>;
        macro_rules! error { ($e:expr) => { $e } }
        fn main() {
            let max = u128::from(u64::MAX);
            let err = Err(Cope::FundsAreNotSafu);
            assert_eq!(wide(0, max), Ok(0));
            assert_eq!(wide(max, 0), Ok(0));
            assert_eq!(ordinary(u64::MAX), Ok(u64::MAX / 40));
            assert_eq!(wide(max, 10_000), Ok(u64::MAX));
            assert_eq!(wide(10_000, max), Ok(u64::MAX));
            assert_eq!(wide(max, 10_001), err);
            assert_eq!(wide(max, max), err);
            for bad in [max + 1, u128::MAX] {
                assert_eq!(wide(bad, 10_000), err);
                assert_eq!(wide(10_000, bad), err);
                assert_eq!(wide(0, bad), err);
                assert_eq!(wide(bad, 0), err);
            }
            assert_eq!(signed(-1, 1), err);
            assert_eq!(signed(1, -1), err);
            assert_eq!(signed(3, 5000), Ok(1));
            assert_eq!(wide(1, 9999), Ok(0));
            assert_eq!(wide(1, 10_001), Ok(1));
        }
    "#;
    let dir = common::scratch("bps");
    let file = dir.join("bps.rs");
    let bin = dir.join(format!("bps{}", std::env::consts::EXE_SUFFIX));
    let calls = calls.replace("use anchor_lang::prelude::*;", "");
    std::fs::write(&file, format!("{host}\n{calls}\n/// bps!({helper}")).unwrap();
    for opt in ["0", "3"] {
        let build = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .args(["--edition=2021", "-C", &format!("opt-level={opt}"), "-o"])
            .arg(&bin)
            .arg(&file)
            .output()
            .unwrap();
        assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
        let run = Command::new(&bin).output().unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    }
}
