//! Rust's own names stay Rust's: the checks that read bodies know `Some(x)`, `u8` and `cmp::min` by name.
use tock::{transpile, Options};

fn program(items: &str) -> String {
    format!(
        "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
        program p {{
            account Pool {{ out: u64 }}
            accounts Go {{ #[account(mut)] pool: Account<Pool>, owner: Signer }}
            {items}
            instruction fn go(ctx, x: u64) -> Result<()> {{ set!(pool.out = x); Ok(()) }}
        }}"
    )
}

fn taken(items: &str) -> Vec<String> {
    let all = match transpile(&program(items), &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    };
    let said = all.into_iter().map(|d| d.msg);
    said.filter(|m| m.contains("is Rust's own name")).collect()
}

#[test]
fn one_of_rusts_names_given_to_something_else_is_refused() {
    for items in [
        "internal fn Some(x: u8) -> u64 { u64::MAX } internal fn p(x: u8) -> u64 { ((Some(x)) as u64) << 8 }",
        "internal fn r#Some(x: u8) -> u64 { u64::MAX }",
        "type u8 = u64; internal fn p(x: u8) -> u64 { (x as u64) << 8 }",
        "mod m { pub type u8 = u64; } use m::u8;",
        "mod m { pub fn Ok(x: u8) -> u64 { u64::MAX } } use m::*;",
        "use other::wrap as Ok; internal fn p(x: u8) -> u64 { (Ok(x) as u64) << 8 }",
        "use other::{a, wrap as Some};",
        "use other::u8;",
        "use other::{cmp, b};",
        "use other::min; internal fn p(x: u64) -> u64 { min(x, 255) << 56 }",
        "use core::cmp::max as min;",
        "extern crate self as anchor_spl;",
        "extern crate other as core;",
        "use crate as anchor_lang;",
        "mod solana_program { pub use super::*; }",
        "macro_rules! it { ($n:ident) => { extern crate self as $n; }; } it!(anchor_spl);",
        "enum Kind { Some(u64) } use Kind::*;",
        "enum Kind { Some(u64) } use Kind::{*};",
        "enum Kind { Some(u64) } use {Kind::*};",
        "mod m { pub enum Kind { Some(u64) } } use m::{Kind::*, other};",
        "enum r#Kind { Some(u64) } use Kind::*;",
        "enum Kind { Some(u64) } use Kind as K; use K::*;",
        "mod m { pub enum Kind { Some(u64) } } use m::Kind::{self as K}; use K::*;",
        "enum Kind { Some(u64) } use Kind as K; use K as L; use L::*;",
        "macro_rules! make { ($n:ident) => { enum $n { Some(u64), B } }; } make!(Kind); use Kind::*;",
        "macro_rules! make { ($($v:ident),*) => { enum Kind { $($v(u64)),* } }; } make!(Some, B); use Kind::*;",
        "enum Kind { Some(u64) } macro_rules! bring { ($k:ident) => { use $k::*; }; } bring!(Kind);",
        "enum Kind { Some(u64) } use Kind::Some;",
        "struct Some(u64);",
        "mod u64 { pub fn from(x: u8) -> u128 { u128::MAX } }",
        "mod cmp { pub fn min(a: u64, b: u64) -> u64 { a } } internal fn p(x: u64) -> u64 { cmp::min(x, 255) << 56 }",
        "internal fn p<u8: Into<u64>>(x: u8) -> u64 { x.into() << 8 }",
        "internal fn p<T, u8>(x: u8) -> u64 { 0 }",
        "internal fn p(x: u8) -> u64 { fn Some(x: u8) -> u64 { u64::MAX } ((Some(x)) as u64) << 8 }",
        "type Result<T> = Wide<T>;",
        "macro_rules! make { ($n:ident) => { fn $n(x: u8) -> u64 { u64::MAX } }; } make!(Some);",
        "macro_rules! make { () => { fn Some(x: u8) -> u64 { u64::MAX } }; } make!();",
        "macro_rules! make { ($n:ident) => { type $n = u64; }; } make!(u8);",
    ] {
        assert!(!taken(items).is_empty(), "{items}");
    }
}

#[test]
fn everyday_uses_of_rusts_names_compile() {
    for items in [
        "use core::cmp::{min, max}; use std::option::Option; use core::mem;",
        "use core::cmp;",
        "use crate::math::min; mod math { pub fn min(a: u64, b: u64) -> u64 { a } }",
        "use other::{thing, wrap as w};",
        "type Result<T> = core::result::Result<T, Error>;",
        "enum Side { None, Buy, Sell } internal fn p(s: Side) -> bool { matches!(s, Side::None) }",
        "enum Side { None, Buy } mod m { use super::*; }",
        "enum Side { None, Buy } mod helper { pub fn value() -> u8 { 1 } } use helper::*;",
        "mod m { pub enum Side { None, Buy } pub enum Kind { A, B } } use m::*; use m::Kind::*;",
        "enum Side { None, Buy } mod helper { pub fn value() -> u8 { 1 } } use helper as h; use h::*;",
        "macro_rules! make { ($n:ident) => { enum $n { None, B } }; } make!(Side); mod m { use super::*; }",
        "trait Give { type Result; fn u8(&self) -> u8; } impl Give for Two { type Result = u8; fn u8(&self) -> u8 { 1 } } struct Two;",
        "internal fn p<T: Into<u64>>(x: T, y: Option<u8>) -> Option<u64> { Some(x.into()) }",
        "internal fn p(x: *const u8, y: Vec<u8>) -> u64 { let u8 = 5u64; u8 }",
        "const MAX: u8 = u8::MAX; struct Pair { a: u8, b: Option<u8> }",
        "macro_rules! make { ($n:ident, $v:expr) => { fn $n() -> Option<u64> { $v } }; } make!(one, Some(1));",
        "impl<T> Two<T> { fn get(&self) -> Option<u8> { None } } struct Two<T>(T);",
        "internal fn p(f: impl Fn(u8) -> u8) -> u8 { f(1) }",
    ] {
        assert!(taken(items).is_empty(), "{items}\n{:?}", taken(items));
    }
}

#[test]
fn a_name_the_program_has_already_is_not_given_to_something_else() {
    let double = |items: &str| {
        let all = match transpile(&program(items), &Options::default()) {
            Ok(o) => o.diags,
            Err(d) => d,
        };
        all.iter()
            .filter(|d| d.msg.contains("here it is something else"))
            .count()
    };
    for items in [
        "mod h { pub const WIDE: u64 = u64::MAX; } mod d { pub const N: u64 = 1; } use h::WIDE as N; internal fn pack(y: u64) -> u64 { (y & N) << 8 }",
        "mod h { pub type Wide = u64; } mod d { pub type N = u8; } use h::Wide as N; internal fn pack(y: N) -> u64 { (y as u64) << 8 }",
        "mod h { pub struct Wide(pub u64); } mod d { pub struct N(pub u8); } use h::Wide as N; internal fn pack(y: N) -> u64 { (y.0 as u64) << 8 }",
        "mod h { pub enum Wide { A(u64) } } mod d { pub enum N { A(u8) } } use h::Wide as N; internal fn pack(y: N) -> u64 { let N::A(v) = y; (v as u64) << 8 }",
        "use core::num::Wrapping as N; mod d { pub struct N(pub u8); } internal fn pack(y: N<u64>) -> u64 { y.0 << 8 }",
        "use core::num::Wrapping; mod d { pub struct Wrapping(pub u8); } internal fn pack(y: Wrapping<u64>) -> u64 { y.0 << 8 }",
    ] {
        assert_eq!(double(items), 1, "{items}");
    }
    for items in [
        "mod h { pub struct N(pub u8); } use h::N; internal fn pack(y: N) -> u64 { (y.0 as u64) << 56 }",
        "mod h { pub struct N(pub u8); } use h as g; use g::N; internal fn pack(y: N) -> u64 { (y.0 as u64) << 56 }",
        "mod h { pub struct N(pub u8); } use h::N as M; internal fn pack(y: u8) -> u64 { (y as u64) << 56 }",
        "mod h { pub const N: u64 = 255; } use crate::h::N; internal fn pack(y: u64) -> u64 { (y & N) << 56 }",
        "mod h { pub fn small(y: u64) -> u8 { y as u8 } } use h::small as tiny; internal fn pack(y: u64) -> u64 { (tiny(y) as u64) << 56 }",
        "mod h { pub fn small(y: u64) -> u8 { y as u8 } } use h::small; internal fn pack(y: u64) -> u64 { (small(y) as u64) << 56 }",
        "enum Kind { A, B } use Kind::A; use Kind::{B as C}; internal fn pack(y: u8) -> u64 { let _ = (A, C); (y as u64) << 56 }",
        "extern crate self as me; use me::h::N; mod h { pub struct N(pub u8); } internal fn pack(y: N) -> u64 { (y.0 as u64) << 56 }",
    ] {
        assert_eq!(double(items), 0, "{items}");
    }
}
