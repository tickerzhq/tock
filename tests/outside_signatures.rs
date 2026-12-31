//! `tock verify` leaves the ML-DSA-65 arithmetic to the fips204 crate. This runs it on Project Wycheproof's cases, which other people
//! wrote: damaged signatures, values one step over a limit, wrong lengths. The file is 1.6 MB, so it is not kept here. Fetch it as
//! .github/workflows/outside.yml does, at a set commit and sha256, then:
//!
//!   MLDSA65_CASES=mldsa_65_verify_test.json cargo test --test outside_signatures -- --ignored
#![cfg(feature = "seal")]

use fips204::ml_dsa_65::{PublicKey, PK_LEN, SIG_LEN};
use fips204::traits::{SerDes, Verifier};
use serde_json::Value;

fn hex(v: &Value) -> Vec<u8> {
    let s = v.as_str().unwrap_or("");
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

/// The same steps as `seal::check`: lengths first, then the key, then the signature.
fn holds(key: &[u8], message: &[u8], context: &[u8], sig: &[u8]) -> bool {
    let Ok(key) = <[u8; PK_LEN]>::try_from(key) else {
        return false;
    };
    let Ok(sig) = <[u8; SIG_LEN]>::try_from(sig) else {
        return false;
    };
    PublicKey::try_from_bytes(key).is_ok_and(|k| k.verify(message, &sig, context))
}

#[test]
#[ignore = "needs the cases: set MLDSA65_CASES to the file"]
fn wycheproof_agrees_on_every_signature() {
    let path = std::env::var("MLDSA65_CASES").expect("MLDSA65_CASES names the file");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let kept: Value = serde_json::from_str(include_str!("../replays/signatures.json")).unwrap();
    let (mut ran, mut refused) = (0, 0);
    for group in file["testGroups"].as_array().unwrap() {
        let key = hex(&group["publicKey"]);
        for case in group["tests"].as_array().unwrap() {
            let got = holds(&key, &hex(&case["msg"]), &hex(&case["ctx"]), &hex(&case["sig"]));
            assert_eq!(
                got,
                case["result"] == "valid",
                "case {} {}",
                case["tcId"],
                case["comment"]
            );
            ran += 1;
            refused += u32::from(!got);
        }
    }
    assert_eq!(ran, file["numberOfTests"]);
    assert_eq!(kept["cases"], ran);
    assert_eq!(kept["refused"], refused);
}
