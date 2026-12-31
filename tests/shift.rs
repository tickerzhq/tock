//! SHI012: a left shift that can drop the top of a number is refused, and one that provably loses
//! nothing is not.

use tock::{transpile, Diag, Options};

/// A program with `go` around `body`, and `items` beside it.
fn program(items: &str, body: &str) -> String {
    format!(
        "declare_id!(\"7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj\");
        program p {{
            unit USDC = 6;
            type Shares = u64;
            pub const Q64: u128 = 1 << 64;
            pub const SHIFT: u32 = 64;
            pub const LOW: u64 = u64::MAX >> 13;
            struct Args {{ amount: u64, wide: u128 }}
            account Pool {{
                price: u128,
                fee: u32,
                usdc: USDC,
                shares: Shares,
                root: [u8; 32],
                out: u128,
            }}
            {items}
            accounts Go {{
                #[account(mut, seeds = [b\"pool\"], bump)]
                pool: Account<Pool>,
                clock: Sysvar<Clock>,
                caller,
            }}
            instruction fn go(ctx, x: u64, w: u128, s: i64, n: u32, args: Args, bytes: [u8; 8]) -> Result<()> {{
                {body}
                Ok(())
            }}
        }}"
    )
}

fn found(items: &str, body: &str) -> Vec<Diag> {
    let src = program(items, body);
    let all = match transpile(&src, &Options::default()) {
        Ok(o) => o.diags,
        Err(d) => d,
    };
    let others: Vec<_> = all
        .iter()
        .filter(|d| d.is_error() && d.code != Some("SHI012"))
        .collect();
    assert!(others.is_empty(), "{body}\n{others:?}");
    all.into_iter().filter(|d| d.code == Some("SHI012")).collect()
}

#[test]
fn a_shift_that_can_lose_bits_is_refused() {
    for body in [
        "let y = w << 64;",
        "let y = x << 1;",
        "let y = w << SHIFT;",
        "let y = w << n;",
        "let mut y = x; y <<= 8;",
        "let y = w.checked_shl(64);",
        "let y = w.wrapping_shl(64);",
        "let y = w.overflowing_shl(64).0;",
        "let y = unsafe { w.unchecked_shl(64) };",
        "let y = u128::checked_shl(w, 64);",
        "let y = get!(pool.price) << 64;",
        "let y = ctx.accounts.pool.price << 64;",
        "let y = args.wide << 64;",
        "set!(pool.out = w << 64);",
        "add!(pool.out, w << 64);",
        "require!(w << 64 > 5, \"small\");",
        // widened, but by too little
        "let y = (x as u128) << 65;",
        "let y = (x as u64) << 1;",
        // a sum of two u64 in a u128 has 65 bits
        "let y = (x as u128 + x as u128) << 64;",
        // a negative number has every top bit set
        "let y = (s as u128) << 64;",
        "let y = (x as i128) << 64;",
        // the wrong mask, and a mask on something else
        "let y = (w & 0xffff_ffff_ffff_ffff) << 65;",
        "let y = (w & w) << 64;",
        // it can wrap round to a smaller shift, so `1` is lost
        "let y = 1u64.wrapping_shl(n);",
        // a type tock can't see into
        "let big = U256::from(x); let y = big << 64;",
        // a call of the program's own that says how large it is
        "let y = wide(x) << 64;",
        "let v = if n > 3 { x as u128 } else { w }; let y = v << 64;",
        "let v = Some(w); if let Some(v) = v { let y = v << 64; }",
        "let v = match n { 0 => 1, _ => w }; let y = v << 64;",
        "let f = |v: u128| v << 64;",
        "for i in 0..4 { let y = w << 8; }",
        "let y = match n { 0 => w << 64, _ => 0 };",
        "return Ok({ w << 64; });",
        "let y = [w << 64, 1];",
        "let y = &Args { amount: x, wide: w << 64 };",
        "fn inner(v: u128) -> u128 { v << 64 }",
        "while w << 64 > 5 { break; }",
        "log!(\"{}\", w << 64);",
    ] {
        let d = found("internal fn wide(x: u64) -> u128 { x as u128 }", body);
        assert_eq!(d.len(), 1, "{body}\n{d:?}");
    }
}

#[test]
fn a_check_with_the_wrong_bound_does_not_help() {
    // Cetus: the bound lets through values 128 times too large
    for body in [
        "require!(w <= 0xffff_ffff_ffff_ffff << 64, \"too large\"); let y = w << 64;",
        "if w > 0xffff_ffff_ffff_ffff << 64 { return err!(ErrorCode::OutOfRange); } let y = w << 64;",
        "require!(w <= 1 << 64, \"off by one\"); let y = w << 64;",
        // checked, then changed
        "let mut v = w; require!(v < 1 << 64, \"too large\"); v += w; let y = v << 64;",
        // checked somewhere else
        "if w < 1 << 64 { log!(\"small\"); } let y = w << 64;",
        "require!(args.amount < 5, \"another value\"); let y = w << 64;",
        // either side of an `||` may be the one that holds
        "require!(w < 1 << 64 || n == 0, \"too large\"); let y = w << 64;",
        // the check is on the outer `w`
        "require!(w < 1 << 64, \"too large\"); let w = w * 2 + get!(pool.price); let y = w << 64;",
    ] {
        assert_eq!(found("", body).len(), 1, "{body}");
    }
}

#[test]
fn a_shift_that_loses_nothing_is_fine() {
    for body in [
        // constants
        "let y = 1u128 << 64;",
        "let y = Q64 << 3;",
        "let y = 0xffu64 << 56;",
        "let y = w << 0;",
        // one bit: a shift as wide as the type stops the program
        "let y = 1u128 << n;",
        "let y = 1u64.checked_shl(n);",
        // widened first
        "let y = (x as u128) << 64;",
        "let y = u128::from(x) << 64;",
        "let y = (x as u128) << SHIFT;",
        "let wide = x as u128; let y = wide << 64;",
        "let y = (args.amount as u128) << 64;",
        "let y = (get!(pool.usdc) as u128) << 64;",
        "let y = (get!(pool.shares) as u128) << 64;",
        "let y = (get!(pool.fee) as u64) << 32;",
        "let y = (ctx.accounts.pool.fee as u64) << 32;",
        "let y = (ctx.accounts.clock.slot as u128) << 64;",
        "let y = (Clock::get()?.slot as u128) << 64;",
        "let y = (half(x) as u64) << 32;",
        "let y = (s as i128) << 64;",
        "let y: u128 = x.into(); let z = y << 64;",
        "let v = if n > 3 { x } else { 7 }; let y = (v as u128) << 64;",
        "let v = match n { 0 => x, 1 => x / 2, _ => 0 }; let y = (v as u128) << 64;",
        "let v = Some(x); if let Some(v) = v { let y = (v as u128) << 64; }",
        "let v = Some(x); let y = match v { Some(v) => (v as u128) << 64, None => 0 };",
        "let (a, b) = both(x); let y = ((a as u128) << 64) | b;",
        "let ab = both(x); let y = (ab.0 as u128) << 64;",
        // packing
        "let y = ((x & 0xffff) << 16) | (x & 0xffff);",
        "let y = (x & LOW) << 13;",
        "let y = (x & ((1 << 48) - 1)) << 16;",
        "let y = (w >> 64) << 64;",
        "let y = (x % 256) << 56;",
        "let y = (n as u64) << 32 | n as u64;",
        "let y = (get!(pool.root)[3] as u64) << 56;",
        "let mut y = 0u64; for i in 0..8 { y |= (bytes[i] as u64) << (8 * i); }",
        "let mut y = 0u64; for (i, b) in bytes.iter().enumerate() { y |= (*b as u64) << (8 * i); }",
        "let mut y = 0u64; for i in 0..8 { y |= (bytes[i] as u64) << (56 - 8 * i); }",
        "let mut y = 0u64; for b in bytes.iter() { y += (*b as u64) << 8; }",
        // checked first
        "require!(w < 1 << 64, \"too large\"); let y = w << 64;",
        "require!(w <= u64::MAX as u128, \"too large\"); let y = w << 64;",
        "require!(w >> 64 == 0, \"too large\"); let y = w << 64;",
        "require!(w.leading_zeros() >= 64, \"too large\"); let y = w << 64;",
        "forbid!(w >= 1 << 64, \"too large\"); let y = w << 64;",
        "if w >= 1 << 64 { return err!(ErrorCode::OutOfRange); } let y = w << 64;",
        "let y = if w < 1 << 64 { w << 64 } else { 0 };",
        "require!(n == 1 && w < Q64, \"too large\"); let y = w << 64;",
        "let y = (u64::try_from(w).unwrap() as u128) << 64;",
        "let y = w.min(u64::MAX as u128) << 64;",
        // what to write instead
        "let y = w.checked_mul(1 << 64);",
        // not a left shift of a number
        "let y = w >> 64;",
        "let v: Vec<Vec<u8>> = vec![];",
    ] {
        let d = found(
            "internal fn half(x: u64) -> u32 { (x >> 32) as u32 }
             internal fn both(x: u64) -> (u64, u128) { (x, x as u128) }",
            body,
        );
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
}

#[test]
fn a_helper_a_method_and_a_module_are_read_too() {
    for item in [
        "internal fn f(v: u128) -> u128 { v << 64 }",
        "fn f(v: u128) -> u128 { v << 64 }",
        "impl Pool { fn q(&self) -> u128 { self.price << 64 } }",
        "mod math { pub fn f(v: u128) -> u128 { v << 64 } }",
    ] {
        assert_eq!(found(item, "").len(), 1, "{item}");
    }
    for item in [
        "internal fn f(v: u64) -> u128 { (v as u128) << 64 }",
        "impl Pool { fn q(&self) -> u128 { (self.fee as u128) << 64 } }",
        // a name in a circle: nothing to work out, and no endless loop
        "const A: u128 = B; const B: u128 = A;",
    ] {
        assert!(found(item, "").is_empty(), "{item}");
    }
}

#[test]
fn the_message_says_what_to_write() {
    let d = &found("", "let y = w << 64;")[0];
    assert_eq!(d.msg, "`w << 64` can drop the top bits of `w`, and nothing stops it.");
    let help = d.help.as_deref().unwrap();
    assert!(help.contains("`w.checked_mul(1 << 64)`"), "{help}");
    let d = &found("", "let y = (w + 1) << 64;")[0];
    let help = d.help.as_deref().unwrap();
    assert!(help.contains("`(w + 1).checked_mul(1 << 64)`"), "{help}");
}

#[test]
fn two_functions_with_one_name_keep_their_own_types() {
    let items = "
        mod small { pub fn read() -> u8 { 7 } pub fn go_on() -> u64 { (read() as u64) << 56 } }
        mod large { pub fn read() -> u64 { 7 } }
        struct Near { x: u8 }
        impl Near { fn far() -> u8 { 1 } fn twice() -> u64 { (Self::far() as u64) << 56 } }
        struct Wide { x: u8 }
        impl Wide { fn far() -> u64 { 1 } }";
    for body in [
        "let y = (small::read() as u64) << 56;",
        "let y = (Near::far() as u64) << 56;",
    ] {
        let d = found(items, body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    // the larger one is still refused, whichever is written first, and so is a call that could mean either
    for body in [
        "let y = large::read() << 56;",
        "let y = Wide::far() << 56;",
        "use small::read; let y = (read() as u64) << 56;",
    ] {
        for items in [
            items.to_string(),
            items
                .replace("small", "a")
                .replace("large", "small")
                .replace("mod a ", "mod large "),
        ] {
            let d = found(&items, body);
            assert!(!d.is_empty(), "{body}\n{items}");
        }
    }
}

#[test]
fn a_conversion_keeps_how_large_the_number_was() {
    let items = "";
    for body in [
        "let y = i128::from(s) << 64;",
        "let y = i128::try_from(s).unwrap() << 64;",
        "let y = i64::from(n) << 31;",
        // a negative one is an error, so 63 bits are left
        "let y = u64::try_from(s).unwrap() << 1;",
    ] {
        let d = found(items, body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    for body in [
        "let y = i128::from(s) << 65;",
        "let y = i64::from(n) << 32;",
        "let y = u64::try_from(s).unwrap() << 2;",
        "let t = i128::from(s) * i128::from(s); let y = i64::try_from(t).unwrap() << 1;",
    ] {
        assert!(!found(items, body).is_empty(), "{body}");
    }
}

#[test]
fn what_the_left_side_checked_holds_on_the_right() {
    for body in [
        "let y = w < (1u128 << 64) && (w << 64) > 0;",
        "let y = w >= (1u128 << 64) || (w << 64) > 0;",
        "let y = !(w >= (1u128 << 64)) && x > 0 && (w << 64) > 0;",
        "let y = match x { 0 if w < (1u128 << 64) => w << 64, _ => 0 };",
        "if x > 0 && let Some(v) = Some(n) && v > 1 { let y = (v as u64) << 32; }",
    ] {
        let d = found("", body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    for body in [
        // the other way round, on the wrong side, and after it
        "let y = w < (1u128 << 64) || (w << 64) > 0;",
        "let y = w >= (1u128 << 64) && (w << 64) > 0;",
        "let y = (w << 64) > 0 && w < (1u128 << 64);",
        "let y = w < (1u128 << 64) && x > 0; let z = w << 64;",
        "let y = match x { 0 if w < (1u128 << 64) => 0, _ => w << 64 };",
    ] {
        assert!(!found("", body).is_empty(), "{body}");
    }
}

#[test]
fn a_char_fits_in_21_bits() {
    let f = |body: &str| format!("internal fn pack(c: char, s: String, x: u64) -> u64 {{ {body} }}");
    for body in [
        "(c as u64) << 43",
        "(c as u32 as u64) << 43",
        "u64::from(c) << 32",
        "('a' as u8) << 1",
        "(char::MAX as u64) << 43",
        "let d = if x > 0 { c } else { 'z' }; (d as u64) << 32",
        "((c as u64) << 21) | (c as u64)",
    ] {
        let d = found(&f(body), "");
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    for body in [
        "(c as u64) << 44",
        "(c as u32) << 12",
        "((c as u8) << 1) as u64",
        "(c as u64 + x) << 32",
    ] {
        assert_eq!(found(&f(body), "").len(), 1, "{body}");
    }
}

#[test]
fn a_bool_is_zero_or_one() {
    let items = "mod own { pub fn is_empty(x: u8) -> bool { x > 0 } }";
    for body in [
        "let y = (true as u64) << 63;",
        "let y = ((x > 0) as u64) << 63;",
        "let f = x > 0 && n > 1; let y = (f as u8) << 7;",
        "let f = !(x == 0); let y = u64::from(f) << 63;",
        "let f = matches!(x, 0 | 1) | (n > 0); let y = (f as u128) << 127;",
        "let f = Some(x).is_some() ^ true; let y = (f as u64) << 63;",
        "let y = (own::is_empty(1) as u64) << 63;",
    ] {
        let d = found(items, body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    for body in [
        "let f = x > 0; let y = (f as u64 + 1) << 63;",
        "let f = x > 0; let y = (x * f as u64) << 1;",
        // a flag has no room for a second one in the top bit of an i64
        "let f = x > 0; let y = (f as i64) << 63;",
        "let y = !(1) << 63; let z = (!x) << 1;",
    ] {
        assert!(!found(items, body).is_empty(), "{body}");
    }
}

#[test]
fn from_is_a_conversion_only_on_a_number() {
    let items = "mod bytes { pub fn from(x: u8) -> u8 { x } pub fn try_from(x: u64) -> u64 { x } }";
    let d = found(items, "let y = (bytes::from(1) as u64) << 56;");
    assert!(d.is_empty(), "{d:?}");
    assert!(!found(items, "let y = bytes::try_from(x) << 1;").is_empty());
}

#[test]
fn a_shift_of_a_shift_keeps_its_bound() {
    for body in [
        "let y = ((x as u128) << 32) << 32;",
        "let y = ((n as u64) << 16) << 16;",
        "let y = ((1u64 << (n & 7)) << 8) << 48;",
    ] {
        let d = found("", body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    for body in [
        "let y = ((x as u128) << 32) << 33;",
        "let y = ((n as u64) << 16) << 17;",
        "let y = ((1u64 << (n & 7)) << 8) << 49;",
    ] {
        assert!(!found("", body).is_empty(), "{body}");
    }
}

#[test]
fn what_a_module_declares_is_read_there() {
    let packet = "pub struct Packet { pub byte: u8, pub wide: u64 }";
    let pack = |field: &str| format!("pub fn pack(x: Packet) -> u64 {{ (x.{field} as u64) << 56 }}");
    let module = |inside: &str| format!("mod bytes {{ {inside} }}");
    let fine = module(&format!("{packet} {}", pack("byte")));
    assert!(found(&fine, "").is_empty(), "{:?}", found(&fine, ""));
    assert!(!found(&module(&format!("{packet} {}", pack("wide"))), "").is_empty());
    let named =
        module("pub type Small = u8; pub const EIGHT: u32 = 8; pub fn up(x: Small) -> u64 { (x as u64) << EIGHT }");
    assert!(found(&named, "").is_empty(), "{:?}", found(&named, ""));

    // two of one name that differ could be either
    let outer = "struct Packet { byte: u8 } struct Narrow { a: u8 } type Small = u8; pub const MASK: u64 = 1;";
    for inside in [
        "pub struct Packet { pub byte: u64 } pub fn pack(x: Packet) -> u64 { x.byte << 56 }",
        "pub type Small = u64; pub fn up(x: Small) -> u64 { x << 56 }",
        "pub const MASK: u64 = u64::MAX; pub fn up(x: u64) -> u64 { (x & MASK) << 56 }",
    ] {
        let items = format!("{outer} {}", module(inside));
        assert!(!found(&items, "").is_empty(), "{inside}");
    }
    // and one inside a function is the one it uses
    assert!(!found(
        "pub const MASK: u64 = 1;",
        "const MASK: u64 = u64::MAX; let y = (x & MASK) << 56;"
    )
    .is_empty());
    assert!(found(
        "pub const MASK: u64 = u64::MAX;",
        "const MASK: u64 = 1; let y = (x & MASK) << 56;"
    )
    .is_empty());
}

#[test]
fn what_a_trait_gives_its_types_is_read() {
    let given = |body: &str| {
        format!("trait Pack {{ fn pack(&self, x: u64) -> u64 {{ {body} }} }} struct Two; impl Pack for Two {{}}")
    };
    assert_eq!(found(&given("x << 8"), "let _ = Two.pack(1);").len(), 1);
    assert_eq!(found(&given("(x & 0xff) << 8"), "let _ = Two.pack(1);").len(), 0);
    // written inside a function
    for items in [
        "internal fn out(x: u64) -> u64 { struct A; impl A { fn pack(x: u64) -> u64 { x << 8 } } A::pack(x) }",
        "internal fn out(x: u64) -> u64 { mod deep { pub fn pack(x: u64) -> u64 { x << 8 } } deep::pack(x) }",
        "internal fn out(x: u64) -> u64 { trait P { fn pack(x: u64) -> u64 { x << 8 } } struct A; impl P for A {} A::pack(x) }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

#[test]
fn a_macro_the_program_writes_is_read() {
    let given = |body: &str| format!("macro_rules! pack {{ ($x:expr) => {{ {body} }}; }}");
    for body in [
        "$x << 64",
        "($x as u128) << 100",
        "$x.wrapping_shl(9)",
        "{ let y = $x; y << 9 }",
        "$x <<= 3;",
    ] {
        assert_eq!(found(&given(body), "").len(), 1, "{body}");
    }
    for body in [
        "$x + 1",
        "1u64 << 9",
        "(($x & 0xff) as u64) << 8",
        "($x as u8 as u64) << 56",
        "1u64 << $x",
    ] {
        let d = found(&given(body), "");
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    for items in [
        // several bodies, the bad one last
        "macro_rules! pack { ($x:expr) => { $x }; ($x:expr, $n:expr) => { $x << $n }; }",
        "macro_rules! all { ($($x:expr),*) => { [$($x << 9),*] }; }",
        "macro_rules! make { ($n:ident) => { fn $n(x: u64) -> u64 { x << 9 } }; }",
        "mod inside { macro_rules! pack { ($x:expr) => { $x << 9 }; } }",
        "internal fn out(x: u64) -> u64 { macro_rules! pack { ($x:expr) => { $x << 9 }; } pack!(x) }",
        // the shift is handed to it
        "macro_rules! with { ($a:expr, $op:tt, $b:expr) => { $a $op $b }; } internal fn out(x: u64) -> u64 { with!(x, <<, 9) }",
        // a check by name only
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

#[test]
fn a_constant_is_seen_by_the_whole_block() {
    for body in [
        "let y = (x & MASK) << 56; const MASK: u64 = 255; let _ = y;",
        "let y = (x & MASK) << 56; const MASK: u64 = LOW; const LOW: u64 = 255; let _ = y;",
    ] {
        let d = found("", body);
        assert!(d.is_empty(), "{body}\n{d:?}");
    }
    // the block's own, not the one outside, however late it is written
    let d = found(
        "const MASK: u64 = 255;",
        "let y = (x & MASK) << 56; const MASK: u64 = 256; let _ = y;",
    );
    assert_eq!(d.len(), 1, "{d:?}");
}

#[test]
fn a_method_is_the_programs_own_only_on_its_own_type() {
    // each names a method of the program that gives a small number, on a value it isn't a method of
    let own = "trait Narrow { fn sum(self) -> u64; fn max(self) -> u8; } impl Narrow for bool { fn sum(self) -> u64 { 1 } fn max(self) -> u8 { 1 } }";
    for f in [
        "fn out(v: Vec<u128>) -> u128 { v.iter().sum::<u128>() << 64 }",
        "fn out(v: Vec<u128>) -> u128 { v.into_iter().sum() << 64 }",
        "fn out(v: Vec<u8>) -> u64 { (v.max() as u64) << 56 }",
    ] {
        assert_eq!(found(&format!("{own} {f}"), "").len(), 1, "{f}");
    }
    // a method that has a name tock knows gives what the program says it gives
    let long = "struct Long { v: u128 } impl Long { fn len(&self) -> u128 { self.v } fn is_empty(&self) -> u64 { 9 } }";
    for f in [
        "fn out(x: Long) -> u128 { x.len() << 64 }",
        "fn out(x: Long) -> u128 { (x.len() as u128) << 64 }",
        "fn out(x: Long) -> u64 { x.is_empty() << 63 }",
    ] {
        assert_eq!(found(&format!("{long} {f}"), "").len(), 1, "{f}");
    }
    // `count` comes from `Iterator` here, whatever the type's own says
    let walk = "struct Walk { n: u8 } impl Walk { fn count(&self) -> u8 { self.n } }";
    let f = "fn out(x: Walk) -> u64 { (x.count() as u64) << 56 }";
    let more = "impl Iterator for Walk { type Item = u8; fn next(&mut self) -> Option<u8> { None } }";
    assert_eq!(found(&format!("{walk} {f}"), "").len(), 0);
    assert_eq!(found(&format!("{walk} {more} {f}"), "").len(), 1);
    // on its own type it is still read
    for f in [
        "impl Pool { fn low(&self) -> u64 { self.fee } fn q(&self) -> u128 { (self.low() as u128) << 64 } }",
        "impl Pool { fn low(&self) -> u8 { 1 } } fn out(p: &Pool) -> u64 { (p.low() as u64) << 56 }",
    ] {
        let d = found(f, "");
        assert!(d.is_empty(), "{f}\n{d:?}");
    }
}

#[test]
fn a_tuple_structs_fields_have_their_types() {
    let own = "struct Byte(u8); struct Two(u64, pub u8);";
    for f in [
        "fn out(b: Byte) -> u64 { (b.0 as u64) << 56 }",
        "fn out(t: &Two) -> u64 { (t.1 as u64) << 56 }",
    ] {
        let d = found(&format!("{own} {f}"), "");
        assert!(d.is_empty(), "{f}\n{d:?}");
    }
    for f in [
        "fn out(b: Byte) -> u64 { (b.0 as u64) << 57 }",
        "fn out(t: &Two) -> u64 { t.0 << 56 }",
    ] {
        assert_eq!(found(&format!("{own} {f}"), "").len(), 1, "{f}");
    }
}

#[test]
fn a_macro_named_like_a_check_does_not_hide_a_shift() {
    let own = "macro_rules! assert { ($($t:tt)*) => {}; } internal fn out(x: u64) -> u64 { assert!(x < 8); x << 9 }";
    let d = transpile(&program(own, ""), &Options::default()).expect_err("refused");
    let codes: Vec<_> = d.iter().filter(|d| d.is_error()).map(|d| d.code).collect();
    // the shift, and the name taken
    assert_eq!(codes, [Some("SHI013"), Some("SHI012")], "{d:?}");
}

#[test]
fn a_shift_by_its_trait_is_a_shift() {
    for lost in [
        "let a = core::ops::Shl::shl(w, 64);",
        "let a = Shl::shl(w, 64u32);",
        "let a = <u128 as core::ops::Shl<u32>>::shl(w, 64);",
        "let a = (Shl::shl)(w, 64);",
        "let a = w.shl(64);",
        "let mut a = w; a.shl_assign(64);",
        "let mut a = w; core::ops::ShlAssign::shl_assign(&mut a, 64);",
        "let a = w.unbounded_shl(64);",
        "let a = w.strict_shl(64);",
        "let f = core::ops::Shl::shl; let a: u128 = f(w, 64);",
        "let a = [w].into_iter().fold(w, u128::wrapping_shl);",
    ] {
        assert_eq!(found("", lost).len(), 1, "{lost}");
    }
    for fine in [
        "let a = Shl::shl(x as u128, 64);",
        "let a = (x as u128).shl(64);",
        "let a = Shl::shl(1u64, n);",
    ] {
        assert!(found("", fine).is_empty(), "{fine}\n{:?}", found("", fine));
    }
    // the program's own is read where it is written
    let own = "struct Big { v: u128 } impl Big { fn shl(self, by: u32) -> Big { Big { v: self.v << by } } }";
    let d = found(own, "let b: Big = Big { v: w }; let a = b.shl(64);");
    assert_eq!(d.len(), 1, "{d:?}");
    let safe = "struct Big { v: u128 } impl Big { fn shl(self, by: u32) -> Big { Big { v: 1u128 << by } } }
        internal fn shl(v: u64) -> u128 { (v as u128) << 64 }
        fn out(b: Big) -> Big { b.shl(64) } fn far(b: Big) -> Big { Big::shl(b, 64) }";
    assert!(
        found(safe, "let a = shl(x);").is_empty(),
        "{:?}",
        found(safe, "let a = shl(x);")
    );
}

#[test]
fn a_pattern_gives_each_name_its_fields_type() {
    let types = "struct Byte { v: u8, w: u64 } struct Pair(u8, u64); enum Way { Byte { v: u64 }, Pair(u64, u64) }";
    let f = |head: &str, body: &str| format!("{types} fn out({head}) -> u64 {{ {body} }}");
    for (head, body) in [
        ("b: Byte", "let Byte { v, .. } = b; (v as u64) << 56"),
        ("b: Byte", "let Byte { v: top, w: _ } = b; (top as u64) << 56"),
        ("b: &Byte", "let Byte { v, .. } = b; (*v as u64) << 56"),
        ("p: Pair", "let Pair(a, _) = p; (a as u64) << 56"),
        ("Byte { v, .. }: Byte", "(v as u64) << 56"),
    ] {
        let items = f(head, body);
        assert!(found(&items, "").is_empty(), "{body}\n{:?}", found(&items, ""));
    }
    for (head, body) in [
        ("b: Byte", "let Byte { w, .. } = b; w << 56"),
        ("p: Pair", "let Pair(_, b) = p; b << 56"),
        ("p: Pair", "let Pair(.., b) = p; b << 56"),
        ("y: Way", "match y { Way::Byte { v } => (v as u64) << 56, _ => 0 }"),
        ("y: Way", "match y { Way::Pair(a, _) => (a as u64) << 56, _ => 0 }"),
    ] {
        assert_eq!(found(&f(head, body), "").len(), 1, "{body}");
    }
}

#[test]
fn a_method_of_another_type_is_not_this_ones() {
    let types = "struct Byte { v: u8 } struct Wide { v: u64 }
        impl Byte { fn read(&self) -> u8 { self.v } } impl Wide { fn read(&self) -> u64 { self.v } }";
    let up = |ty: &str| format!("{types} fn out(b: {ty}) -> u64 {{ (b.read() as u64) << 56 }}");
    assert!(found(&up("Byte"), "").is_empty(), "{:?}", found(&up("Byte"), ""));
    assert_eq!(found(&up("Wide"), "").len(), 1);
    // a trait's method by value is found before the type's own by reference
    let by_trait = "trait Read { fn read(self) -> u64; } impl Read for Byte { fn read(self) -> u64 { u64::MAX } }";
    let by_default = "trait Read { fn read(self) -> u64 { u64::MAX } } impl Read for Byte {}";
    for t in [by_trait, by_default] {
        assert_eq!(found(&format!("{t} {}", up("Byte")), "").len(), 1, "{t}");
    }
}

#[test]
fn what_a_list_or_a_literal_holds_keeps_its_type() {
    let types = "struct Byte { v: u8, w: u64 } struct Pair(u8, u64);";
    let f = |head: &str, body: &str| format!("{types} fn out({head}) -> u64 {{ {body} }}");
    for (head, body) in [
        ("b: [Byte; 2]", "(b[0].v as u64) << 56"),
        ("b: &[Byte]", "(b[1].v as u64) << 56"),
        ("b: Vec<Byte>", "(b[0].v as u64) << 56"),
        ("b: Vec<Vec<u8>>", "(b[0][1] as u64) << 56"),
        ("b: Vec<Byte>", "(b[1..][0].v as u64) << 56"),
        (
            "b: Vec<Byte>",
            "let mut n = 0; for x in b.iter() { n = (x.v as u64) << 56; } n",
        ),
        ("x: u8", "let b = Byte { v: x, w: 1 }; (b.v as u64) << 56"),
        ("x: u8", "let b = Pair(x, 1); (b.0 as u64) << 56"),
    ] {
        let items = f(head, body);
        assert!(found(&items, "").is_empty(), "{body}\n{:?}", found(&items, ""));
    }
    let way = "enum Way { Byte { v: u64 } }";
    for (more, head, body) in [
        ("", "b: [Byte; 2]", "b[0].w << 56"),
        ("", "b: Vec<Byte>", "b[0].w << 56"),
        ("", "b: Vec<U256>", "(b.as_slice()[0] as u64) << 56"),
        ("", "x: u64", "let b = Byte { v: 1, w: x }; b.w << 56"),
        ("", "x: u64", "let b = Pair(1, x); b.1 << 56"),
        (way, "x: u64", "let b = Byte { v: x }; (b.v as u64) << 56"),
        ("", "x: u64", "let a = &raw const (x << 9); 0"),
        ("", "x: u64", "const { 1 }; let a = [x << 9; 1]; 0"),
    ] {
        assert_eq!(found(&format!("{more} {}", f(head, body)), "").len(), 1, "{body}");
    }
}

#[test]
fn a_function_kept_in_a_static_or_a_const_is_read() {
    for items in [
        "static PACK: fn(u64) -> u64 = |x| x << 9;",
        "const PACK: fn(u64) -> u64 = |x| x << 9;",
        "static ALL: [fn(u64) -> u64; 1] = [|x| x << 9];",
        "struct K; impl K { const PACK: fn(u64) -> u64 = |x| x << 9; }",
        "trait K { const PACK: fn(u64) -> u64 = |x| x << 9; }",
        "mod k { pub static PACK: fn(u64) -> u64 = |x| x << 9; }",
        "fn f() { static PACK: fn(u64) -> u64 = |x| x << 9; }",
        "fn f() { const PACK: fn(u64) -> u64 = |x| x << 9; }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
    for items in [
        "static PACK: fn(u8) -> u64 = |x| (x as u64) << 9;",
        "const LOW: u64 = 1; const MASK: u64 = LOW << 9; const TOP: u64 = u64::MAX << 9; static S: u64 = MASK << 2;",
        "fn f() -> u64 { const LOW: u64 = 3; const MASK: u64 = LOW << 9; static S: u64 = MASK << 2; MASK }",
    ] {
        assert!(found(items, "").is_empty(), "{items}");
    }
}

#[test]
fn an_array_written_out_knows_what_is_in_it() {
    let pack =
        |list: &str| format!("internal fn pack(x: u8, y: u64) -> u64 {{ let bs = {list}; (bs[0] as u64) << 56 }}");
    for list in [
        "[x; 2]",
        "[x, x]",
        "[x, 0]",
        "[x & 1, x]",
        "[1, 2]",
        "[(y & 255) as u8; 4]",
    ] {
        assert!(found(&pack(list), "").is_empty(), "{list}");
    }
    for list in ["[y; 2]", "[y, y]", "[0, y]", "[y & 1, y]"] {
        assert_eq!(found(&pack(list), "").len(), 1, "{list}");
    }
    // written again since, it is only as small as its type
    let again = "internal fn pack(y: u64) -> u64 { let mut bs = [y & 1; 2]; bs[0] = y; bs[0] << 56 }";
    assert_eq!(found(again, "").len(), 1);
}

#[test]
fn a_method_of_that_name_on_another_type_is_not_the_numbers() {
    let pack = "internal fn pack(x: u64) -> u64 { x.min(255) << 56 }";
    let other = |own: &str| format!("{own} {pack}");
    for own in [
        "struct Side { n: u64 } impl Side { fn min(&self, x: u64) -> u64 { x } }",
        "enum Side { A, B } impl Side { fn min(&self, x: u64) -> u64 { x } }",
        "struct Side { n: u64 } trait Least { fn least(&self) -> u64; } impl Side { fn min(self, x: Side) -> Side { x } }",
    ] {
        assert!(found(&other(own), "").is_empty(), "{own}");
    }
    // one a number can have
    for own in [
        "trait Least { fn min(self, x: u64) -> u64; } impl Least for u64 { fn min(self, x: u64) -> u64 { x + self } }",
        "trait Least { fn min(&self, x: u64) -> u64 { x } } impl Least for u64 {}",
    ] {
        assert_eq!(found(&other(own), "").len(), 1, "{own}");
    }
    // and on a value of the type that has it, it is that one
    let on = "struct Side { n: u64 } impl Side { fn min(&self, x: u64) -> u64 { x } }
        internal fn pack(s: Side, y: u64) -> u64 { s.min(255) << 56 }";
    assert_eq!(found(on, "").len(), 1);
}

/// What the programs below are written beside.
const BESIDE: &str = "struct Pair { a: u8, b: [u8; 2] } struct Two(u8, u16); type Word = [u8; 4]; const TABLE: [u8; 4] = [1, 2, 3, 4]; static WIDE: [u32; 2] = [1, 2]; enum Kind { A, B }";

#[test]
fn everyday_ways_to_pack_bytes_compile() {
    for f in [
        "internal fn p(b: [u8; 2]) -> u64 { let [a, c] = b; (a as u64) << 56 | (c as u64) << 48 }",
        "internal fn p(b: &[u8; 2]) -> u64 { let [a, _] = b; (*a as u64) << 56 }",
        "internal fn p(b: &[u8]) -> u64 { if let [a, ..] = b { return (*a as u64) << 56; } 0 }",
        "internal fn p(b: &[u8]) -> u64 { match b { [a, rest @ ..] => (rest[0] as u64) << 56, _ => 0 } }",
        "internal fn p(b: [[u8; 2]; 2]) -> u64 { let [[a, _], _] = b; (a as u64) << 56 }",
        "internal fn p(b: [u8; 2]) -> u64 { let mut n = 0u64; for x in b { n |= (x as u64) << 56; } n }",
        "internal fn p(b: [u8; 2]) -> u64 { let mut n = 0u64; for x in b.iter() { n |= (*x as u64) << 56; } n }",
        "internal fn p(b: [u8; 2]) -> u64 { let mut n = 0u64; for &x in &b { n |= (x as u64) << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; for (i, x) in b.iter().enumerate() { n |= (*x as u64) << (8 * (i % 8)); } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; for i in 0..8 { n |= (b[i] as u64) << (i * 8); } n }",
        "internal fn p(x: u8, y: u16) -> u64 { let (a, c) = (x, y); (a as u64) << 56 | (c as u64) << 40 }",
        "internal fn p(x: u8) -> u64 { let t = (x, 1u8); (t.0 as u64) << 56 }",
        "internal fn p(p: Pair) -> u64 { let Pair { a, b } = p; (a as u64) << 56 | (b[1] as u64) << 48 }",
        "internal fn p(p: Pair) -> u64 { let Pair { a, b: [c, _] } = p; (a as u64) << 56 | (c as u64) << 48 }",
        "internal fn p(p: &Pair) -> u64 { (p.b[0] as u64) << 56 }",
        "internal fn p(t: Two) -> u64 { let Two(a, b) = t; (a as u64) << 56 | (b as u64) << 40 }",
        "internal fn p(w: Word) -> u64 { (w[0] as u64) << 56 }",
        "internal fn p(i: usize) -> u64 { (TABLE[i] as u64) << 56 }",
        "internal fn p(i: usize) -> u64 { (WIDE[i] as u64) << 32 }",
        "internal fn p(x: u64) -> u64 { let b = x.to_le_bytes(); (b[7] as u64) << 56 }",
        "internal fn p(x: u64) -> u64 { let [a, .., z] = x.to_be_bytes(); (a as u64) << 56 | z as u64 }",
        "internal fn p(x: Option<u8>) -> u64 { let Some(a) = x else { return 0; }; (a as u64) << 56 }",
        "internal fn p(x: Option<u8>) -> u64 { x.map(|a| (a as u64) << 56).unwrap_or(0) }",
        "internal fn p(b: [u8; 2]) -> u64 { b.iter().fold(0u64, |n, x| n | (*x as u64) << 56) }",
        "internal fn p(k: Kind) -> u64 { (k as u8 as u64) << 56 }",
        "internal fn p(b: bool) -> u64 { (b as u64) << 63 }",
        "internal fn p(b: bool) -> u64 { u64::from(b) << 63 }",
        "internal fn p(x: u8) -> u64 { u64::from(x) << 56 }",
        "internal fn p(x: u8) -> u64 { let n: u64 = x.into(); n << 56 }",
        "internal fn p(x: u64) -> u64 { (x % 256) << 56 }",
        "internal fn p(x: u64) -> u64 { (x >> 56) << 56 }",
        "internal fn p(x: u64) -> u64 { x.clamp(0, 255) << 56 }",
        "internal fn p(x: u64) -> u64 { let y = if x > 255 { 255 } else { x }; y << 56 }",
        "internal fn p(x: u64) -> u64 { match x { 0..=255 => x << 56, _ => 0 } }",
        "internal fn p(x: u64) -> u64 { match x { n if n < 256 => n << 56, _ => 0 } }",
        "internal fn p(x: u64) -> u64 { match x { n @ 0..=255 => n << 56, _ => 0 } }",
        "internal fn p(x: u64) -> u64 { if x < 256 { x << 56 } else { 0 } }",
        "internal fn p(x: u64) -> u64 { if (0..256).contains(&x) { x << 56 } else { 0 } }",
        "internal fn p(x: u64) -> u64 { u8::try_from(x).map(|b| (b as u64) << 56).unwrap_or(0) }",
        "internal fn p(x: u64) -> u64 { let b = u8::try_from(x).unwrap_or(0); (b as u64) << 56 }",
        "internal fn p(x: u64) -> u64 { let b: u8 = x.try_into().unwrap_or(0); (b as u64) << 56 }",
        "internal fn p(b: [u8; 4]) -> u64 { (u32::from_le_bytes(b) as u64) << 32 }",
        "internal fn p(b: &[u8]) -> u64 { let a = *b.first().unwrap_or(&0); (a as u64) << 56 }",
        "internal fn p(b: &[u8]) -> u64 { let a = b.get(1).copied().unwrap_or(0); (a as u64) << 56 }",
        "internal fn p(b: Vec<u8>) -> u64 { let a = b.last().copied().unwrap_or_default(); (a as u64) << 56 }",
        "internal fn p(b: [u8; 4]) -> u64 { let mut n = 0u64; for c in b.chunks(2) { n |= (c[0] as u64) << 56; } n }",
        "internal fn p(b: [u8; 4], c: [u8; 4]) -> u64 { let mut n = 0u64; for (x, y) in b.iter().zip(c.iter()) { n |= (*x as u64) << 56 | (*y as u64) << 48; } n }",
        "internal fn p(b: &[u8]) -> u64 { let (h, t) = b.split_at(2); (h[0] as u64) << 56 | (t[0] as u64) << 48 }",
        "internal fn p(x: u128) -> u128 { (x as u64 as u128) << 64 }",
        "internal fn p(x: u64) -> u64 { (x & 0xff) << 56 }",
        "internal fn p(x: u64) -> u64 { let hi = (x & 0xff) as u8; (hi as u64) << 56 }",
        "internal fn p(x: u64) -> u64 { (x.count_ones() as u64) << 32 }",
        "internal fn p(x: u8) -> u64 { let v = vec![x; 3]; (v[0] as u64) << 56 }",
        "internal fn p(x: u8) -> u64 { let v = vec![x, 3]; (v[0] as u64) << 56 }",
        "internal fn p(x: u8) -> u64 { let mut v = [0u8; 4]; v[0] = x; (v[0] as u64) << 56 }",
        "internal fn p(x: char) -> u64 { (x as u64) << 32 }",
        "internal fn p(x: u64) -> u64 { 1u64.checked_shl(x as u32).unwrap_or(0) }",
        "internal fn p(x: u64) -> u64 { let f = |b: u8| (b as u64) << 56; f(1) }",
        "internal fn p(x: u64) -> u64 { let a = x.min(u8::MAX as u64); a << 56 }",
        "internal fn p(x: u64) -> u64 { let a = x.min(u64::from(u8::MAX)); a << 56 }",
        "internal fn p(x: u64) -> u64 { let a = core::cmp::min(x, 255); a << 56 }",
        "static M: u64 = 3; internal fn p() -> u64 { M << 56 }",
        "internal fn p(b: Vec<(u8, u64)>) -> u64 { b.iter().map(|(x, _)| (*x as u64) << 56).sum() }",
        "internal fn p(x: u8, c: bool) -> u64 { let bs = if c { [x; 2] } else { [x; 2] }; (bs[0] as u64) << 56 }",
        "internal fn p(x: u8, c: bool) -> u64 { let bs = if c { (x, 1u8) } else { (2u8, x) }; (bs.1 as u64) << 56 }",
        "internal fn p(x: u8, n: u64) -> u64 { let bs = match n { 1 => [x, 1], 2 => [1, x], _ => [0; 2] }; (bs[0] as u64) << 56 }",
        "internal fn p(x: u8, c: bool) -> u64 { let bs = if c { vec![(x, 1u64)] } else { vec![(x, 2u64)] }; (bs[0].0 as u64) << 56 }",
        "internal fn p(p: Pair, q: Pair, c: bool) -> u64 { let r = if c { p } else { q }; (r.a as u64) << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let byte = x as u8; byte }; (y as u64) << 56 }",
        "internal fn p(x: u64, c: bool) -> u64 { let y = if c { let b = x as u8; b } else { let b = (x >> 8) as u8; b }; (y as u64) << 56 }",
        "internal fn p(x: u64, n: u64) -> u64 { let y = match n { 1 => { let b = x as u8; b } _ => 0u8 }; (y as u64) << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { require!(x < 256, \"big\"); x }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { if x > 255 { return 0; } x }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { const M: u64 = 0xff; x & M }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let a = { let b = x as u8; b }; a }; (y as u64) << 56 }",
        "internal fn p(x: u64) -> u64 { ({ let b = x & 0xff; b }) << 56 }",
        "internal fn p(x: u64) -> u64 { let x = x as u8; let y = { let z = x; z }; (y as u64) << 56 }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let all = b.iter(); for x in all { n |= (*x as u64) << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let mut all = b.into_iter().rev(); for x in all { n |= (x as u64) << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let all = b.iter().enumerate(); for (i, x) in all { n |= (*x as u64) << (8 * (i % 8)); } n }",
        "internal fn p(b: [u8; 8], c: [u16; 8]) -> u64 { let mut n = 0u64; let both = b.iter().zip(c.iter()).skip(1); for (x, y) in both { n |= (*x as u64) << 56 | (*y as u64) << 48; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let two = b.chunks(2); for c in two { n |= (c[0] as u64) << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut all = b.iter(); let x = all.next().copied().unwrap_or(0); (x as u64) << 56 }",
        "internal fn p(b: [u8; 8]) -> u64 { let all = b.iter(); all.fold(0u64, |n, x| n | (*x as u64) << 56) }",
        "internal fn p(b: [u8; 8], d: [u8; 8], c: bool) -> u64 { let mut n = 0u64; let all = if c { b.iter() } else { d.iter() }; for x in all { n |= (*x as u64) << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let places = 0..8u64; for i in places { n |= i << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; for i in (0..8u64).rev() { n |= i << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; for i in (0..=255u64).step_by(5) { n |= i << 56; } n }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; for x in b.into_iter().map(|x| x as u8) { n |= (x as u64) << 56; } n }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; let low = b.iter().map(|x| *x & 0xff); for x in low { n |= x << 56; } n }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; for x in b.iter().map(|x| { let y = *x >> 8; y & 0xff }) { n |= x << 56; } n }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; for (i, x) in b.iter().map(|x| *x % 256).enumerate() { n |= x << (8 * (i % 8)); } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; for x in b.iter().copied().map(u64::from) { n |= x << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; for x in b.iter().map(|x| *x as u64).map(|x| x + 1) { n |= x << 48; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { b.iter().map(|x| *x as u64).fold(0u64, |n, x| n | x << 56) }",
        "internal fn p(b: [u8; 8]) -> u64 { let most = b.iter().map(|x| *x as u64).max().unwrap_or(0); most << 56 }",
        "internal fn p(b: [u8; 8], c: [u8; 2]) -> u64 { let mut n = 0u64; for x in b.iter().chain(c.iter()) { n |= (*x as u64) << 56; } n }",
        "internal fn p(b: [u16; 4]) -> u64 { let mut n = 0u64; for x in b.iter().flat_map(|x| x.to_le_bytes()) { n |= (x as u64) << 56; } n }",
        "internal fn p(x: Option<u64>) -> u64 { x.map(|a| a & 0xff).unwrap_or(0) << 56 }",
        "internal fn p(x: Option<u64>) -> u64 { x.map_or(0, |a| a & 0xff) << 56 }",
        "internal fn p(x: i32) -> i128 { (-(x as i128)) << 64 }",
        "internal fn p(x: i32) -> i64 { (!(x as i64)) << 32 }",
        "internal fn p(x: i32, y: i32) -> i64 { (x as i64 - y as i64) << 31 }",
        "internal fn p(x: i32, y: i32) -> i128 { (x as i128 * y as i128) << 64 }",
        "internal fn p(x: u8, y: u8) -> i64 { (x as i64 - y as i64) << 48 }",
        "internal fn p(x: i32) -> i64 { (x as i64).abs() << 31 }",
        "internal fn p(x: i32) -> u64 { (x.unsigned_abs() as u64) << 32 }",
        "internal fn p(x: i64) -> i64 { x.clamp(-100, 100) << 56 }",
        "internal fn p(x: i32, c: bool) -> i64 { let y = if c { x as i64 } else { -1i64 }; y << 32 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs = xs.into_iter().collect::<Vec<u8>>(); (bs[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs = xs.into_iter().collect::<Vec<_>>(); (bs[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs: Vec<_> = xs.into_iter().collect(); (bs[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { (xs.into_iter().collect::<Vec<u8>>()[0] as u64) << 56 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let bs = xs.iter().map(|x| x & 15).collect::<Vec<_>>(); bs[0] << 60 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let bs = xs.iter().map(|x| u8::try_from(*x)).collect::<core::result::Result<Vec<_>, _>>().unwrap(); (bs[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs = xs.iter().copied().enumerate().collect::<Vec<(usize, u8)>>(); (bs[0].1 as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs = xs.iter().copied().enumerate().collect::<Vec<_>>(); (bs[0].1 as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let mut n = 0u64; for b in xs.iter().copied().collect::<Vec<u8>>() { n |= (b as u64) << 56; } n }",
        "internal fn p(xs: [u8; 8]) -> u64 { (xs.iter().copied().sum::<u8>() as u64) << 56 }",
        "internal fn p(s: String) -> u64 { (s.parse::<u8>().unwrap() as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let (a, b) = xs.into_iter().partition::<Vec<u8>, _>(|x| *x > 3); ((a[0] as u64) << 56) | ((b[0] as u64) << 48) }",
        "internal fn p(x: u8) -> u64 { let mut v = Vec::<u8>::new(); v.push(x); (v[0] as u64) << 56 }",
        "internal fn p(x: u8) -> u64 { let v = vec![x; 4]; (v[0] as u64) << 56 }",
        "internal fn p(x: u8) -> u64 { let v = vec![x, 3]; (v[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v = Vec::from(xs); (v[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v = Vec::from_iter(xs.iter().copied()); (v[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v: Vec<Vec<_>> = xs.chunks(2).map(|c| c.to_vec()).collect(); (v[0][1] as u64) << 56 }",
        "internal fn p(xs: Vec<Option<u8>>) -> u64 { let v = xs.into_iter().collect::<Option<Vec<_>>>().unwrap(); (v[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v = xs.iter().map(|x| (*x, *x as u64)).collect::<Vec<(_, u64)>>(); (v[0].0 as u64) << 56 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let v: Vec<_> = xs.iter().map(|x| u8::try_from(*x)).collect::<core::result::Result<_, _>>().unwrap(); (v[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let (a, b): (Vec<_>, Vec<_>) = xs.into_iter().partition(|x| *x > 3); ((a[0] as u64) << 56) | ((b[0] as u64) << 48) }",
        "internal fn p(x: Option<u8>) -> u64 { (*x.as_ref().unwrap() as u64) << 56 }",
        "internal fn p(mut x: Option<u8>) -> u64 { (*x.as_mut().unwrap() as u64) << 56 }",
        "internal fn p(mut x: Option<u8>) -> u64 { (x.take().unwrap() as u64) << 56 }",
        "internal fn p(mut x: Option<u8>) -> u64 { (x.replace(3).unwrap() as u64) << 56 }",
        "internal fn p(x: Option<u8>) -> u64 { (x.unwrap_or_else(|| 3) as u64) << 56 }",
        "internal fn p(x: Option<u8>, y: Option<u8>) -> u64 { (x.or(y).unwrap() as u64) << 56 }",
        "internal fn p(x: Result<u8, Error>) -> u64 { (x.ok().unwrap() as u64) << 56 }",
        "internal fn p(x: Option<Box<u8>>) -> u64 { (*x.as_deref().unwrap() as u64) << 56 }",
        "internal fn p(mut x: Option<u8>) -> u64 { (*x.get_or_insert(3) as u64) << 56 }",
        "internal fn p(x: Option<Two>) -> u64 { (x.as_ref().unwrap().a as u64) << 56 } struct Two { a: u8 }",
        "internal fn p(x: Option<[u8; 4]>) -> u64 { (x.as_ref().unwrap()[0] as u64) << 56 }",
        "internal fn p(x: Option<(u8, u64)>) -> u64 { (x.as_ref().unwrap().0 as u64) << 56 }",
        "internal fn p(x: [u8; 4]) -> u64 { (x.as_ref()[0] as u64) << 56 }",
        "internal fn p(x: Option<u8>) -> u64 { let Some(b) = x.as_ref() else { return 0 }; (*b as u64) << 56 }",
        "internal fn p(x: Option<u8>) -> u64 { x.map_or_else(|| 0, |b| (b as u64) << 56) }",
        "internal fn p(x: Option<u8>) -> u64 { (x.map_or_else(|| 0u8, |b| b) as u64) << 56 }",
        "internal fn p(x: Option<Option<u8>>) -> u64 { (x.flatten().unwrap() as u64) << 56 }",
        "internal fn p(x: i128) -> i128 { (x >> 64) << 64 }",
        "internal fn p(x: i128) -> i128 { let hi = x >> 64; hi << 64 }",
        "internal fn p(x: i64) -> i64 { (x / 256) << 8 }",
        "internal fn p(x: i64) -> i64 { (x % 256) << 55 }",
        "internal fn p(x: i64) -> i64 { (x & 0xff) << 55 }",
        "internal fn p(x: i64) -> i64 { (x.rem_euclid(256)) << 55 }",
        "internal fn p(x: i64) -> i64 { x.checked_shr(32).unwrap() << 32 }",
        "internal fn p(x: i128) -> i128 { (x >> 32 >> 32) << 64 }",
        "internal fn p(x: i128, n: u32) -> i128 { let mut y = x; y >>= 64; ((y >> 64)) << 64 }",
        "internal fn p(x: i64) -> i64 { x.wrapping_shr(32) << 32 }",
    ] {
        assert!(found(&format!("{BESIDE} {f}"), "").is_empty(), "{f}");
    }
}

#[test]
fn the_same_ways_are_refused_when_something_can_be_lost() {
    for f in [
        "internal fn p(b: [u64; 2]) -> u64 { let [a, _] = b; a << 56 }",
        "internal fn p(b: &[u64]) -> u64 { match b { [_, rest @ ..] => rest[0] << 56, _ => 0 } }",
        "internal fn p(x: u64) -> u64 { let y = if x > 255 { x } else { 255 }; y << 56 }",
        "internal fn p(x: u64) -> u64 { match x { 0..=255 => 0, _ => x << 56 } }",
        "internal fn p(x: u64) -> u64 { match x { 0..=255 | 1000 => x << 56, _ => 0 } }",
        "internal fn p(x: u64) -> u64 { match x { 0.. => x << 56 } }",
        "internal fn p(x: u64) -> u64 { let mut y = x; match y { 0..=255 => { y = x; y << 56 } _ => 0 } }",
        "internal fn p(x: u64) -> u64 { let y = match x { 0..=255 => x, _ => x }; y << 56 }",
        "internal fn p(x: u64) -> u64 { if !(0..256).contains(&x) { x << 56 } else { 0 } }",
        "internal fn p(x: u64) -> u64 { if (0..256).contains(&x) { 0 } else { x << 56 } }",
        "internal fn p(x: u64) -> u64 { if (0..=256).contains(&x) { x << 56 } else { 0 } }",
        "internal fn p(x: u64) -> u64 { if (0..256).contains(&x) || x == 9000 { x << 56 } else { 0 } }",
        "internal fn p(x: u64, hi: u64) -> u64 { x.clamp(0, hi) << 56 }",
        "internal fn p(x: u64) -> u64 { x.clamp(300, 400) << 56 }",
        "internal fn p(x: u64) -> u64 { let a = core::cmp::max(x, 255); a << 56 }",
        "internal fn p(x: u64) -> u64 { x.max(255) << 56 }",
        "internal fn p(x: Option<u64>) -> u64 { x.map(|a| a << 56).unwrap_or(0) }",
        "internal fn p(x: Option<u8>, y: u64) -> u64 { x.map(|a| a as u64).unwrap_or(y) << 56 }",
        "internal fn p(b: &[u64]) -> u64 { let a = b.first().copied().unwrap_or(0); a << 56 }",
        "internal fn p(b: &[u8], y: u64) -> u64 { let a = b.first().map(|v| *v as u64).unwrap_or(y); a << 56 }",
        "internal fn p(b: [u64; 2]) -> u64 { b.iter().fold(0u64, |n, x| n | *x << 56) }",
        "internal fn p(b: [u8; 2]) -> u64 { b.iter().fold(0u64, |n, x| (n << 8) | *x as u64) }",
        "internal fn p(b: [u8; 4], c: [u64; 4]) -> u64 { let mut n = 0u64; for (x, y) in b.iter().zip(c.iter()) { n |= (*x as u64) << 56 | *y << 48; } n }",
        "internal fn p(x: u8, y: u64) -> u64 { let v = [x as u64, y]; v[1] << 56 }",
        "internal fn p(x: u8, y: u64) -> u64 { let v = vec![x as u64, y]; v[1] << 56 }",
        "internal fn p(x: u64) -> u64 { let mut v = [0u64; 4]; v[0] = x; v[0] << 56 }",
        "internal fn p(x: u64) -> u64 { let mut v = vec![0u64; 4]; v.push(x); v[0] << 56 }",
        "internal fn p(x: u64) -> u64 { let mut v = vec![0u64; 4]; v.push(x); v.iter().fold(0, |n, a| n | *a << 56) }",
        "internal fn p(x: u64) -> u64 { let mut v = vec![0u64; 4]; v.push(x); let a = v.pop().unwrap_or(0); a << 56 }",
        "internal fn p(x: u64) -> u64 { let mut v = [0u64; 4]; v[1] = x; let [_, a, ..] = v; a << 56 }",
        "internal fn p(x: u64) -> u64 { let n @ 0.. = x; n << 56 }",
        "impl Two { fn first(&self) -> u64 { u64::MAX } } internal fn p(t: Two) -> u64 { t.first() << 56 }",
        "internal fn min(a: u64, b: u64) -> u64 { a } internal fn p(x: u64) -> u64 { min(x, 255) << 56 }",
        "const BIG: [u64; 2] = [1, 9000]; internal fn p(i: usize) -> u64 { BIG[i] << 56 }",
        "internal fn p(x: u64) -> u64 { let a: [u64; 1] = [x]; a.iter().map(|v| *v << 56).sum() }",
        "internal fn p(x: u64) -> u64 { let mut y = 0u64; [1u8].iter().for_each(|_| y = x); y << 56 }",
        "internal fn p(x: u64) -> u64 { let mut y = 1u64; let z = if x > 1 { y = x; y } else { 0 }; z << 56 }",
        "static M: [u64; 2] = [3, 9000]; internal fn p() -> u64 { M[1] << 56 }",
        "internal fn p(x: Option<u8>) -> u64 { x.map(|a| a as u64 * 1000).map(|b| b << 56).unwrap_or(0) }",
        "internal fn p(b: [u8; 2]) -> u64 { b.iter().map(|a| *a as u64 * 1000).map(|b| b << 56).sum() }",
        "internal fn p(b: [u8; 2]) -> u64 { b.iter().map(|a| *a as u64 * 1000).fold(0u64, |n, b| n | b << 56) }",
        "internal fn p(b: [u8; 2]) -> u64 { let mut n = 0; for a in b.iter().map(|a| *a as u64 * 1000) { n |= a << 56; } n }",
        "internal fn p(b: [u8; 2]) -> u64 { let a = b.iter().map(|a| *a as u64 * 1000).max().unwrap_or(0); a << 56 }",
        "internal fn p(b: [u8; 2]) -> u64 { let a: u64 = b.iter().map(|a| *a as u64).sum(); a << 56 }",
        "internal fn p(x: u64) -> u64 { let v = &mut [0u64; 4]; v[0] = x; v[0] << 56 }",
        "internal fn p(x: u64) -> u64 { let v = &mut 0u64; *v = x; *v << 56 }",
        "internal fn p(x: u64) -> u64 { let mut a = 3u64; let v = &mut a; *v = x; *v << 56 }",
        "internal fn p(y: u64) -> u64 { let x = 7u64; let z = if y > 1 { let x = y; x } else { 0 }; z << 56 }",
        "internal fn p(y: u64) -> u64 { let x = 7u64; let z = match y { 1 => 0, _ => { let x = y; x } }; z << 56 }",
        "internal fn p(y: u64) -> u64 { let x = 7u64; let z = match y { x => x }; z << 56 }",
        "internal fn p(y: Option<u64>) -> u64 { let x = 7u64; let z = match y { Some(x) => x, None => 0 }; z << 56 }",
        "internal fn p(y: Option<u64>) -> u64 { let x = 7u64; let z = if let Some(x) = y { x } else { 0 }; z << 56 }",
        "internal fn p(y: u64, c: bool) -> u64 { let z = if y < 5 || c { y } else { 0 }; z << 56 }",
        "internal fn p(b: &mut [u8], y: u64) -> u64 { let (h, t) = b.split_at(2); y << 56 }",
        "internal fn p(b: [u8; 2], y: u64) -> u64 { b.iter().map(|_| y << 56).sum() }",
        "internal fn p(y: u64) -> u64 { let x = 3u64; [y].iter().map(|x| *x << 56).sum() }",
        "internal fn p(b: Vec<(u8, u64)>) -> u64 { b.iter().map(|(_, y)| *y << 56).sum() }",
        "internal fn p(x: i64) -> i64 { match x { ..=255 => x << 56, _ => 0 } }",
        "internal fn p(x: i64) -> i64 { if (-300..256).contains(&x) { x << 56 } else { 0 } }",
        "internal fn p(x: i64) -> i64 { x.clamp(-300, 5) << 56 }",
        "internal fn p(x: i64) -> i64 { core::cmp::min(x, 5) << 56 }",
        "internal fn p(x: i8) -> u64 { (x as u64) << 8 }",
        "internal fn p(b: [i8; 2]) -> u64 { b.iter().fold(0u64, |n, x| n | (*x as u64) << 56) }",
        "internal fn p(x: u8, y: u64, c: bool) -> u64 { let bs = if c { [x as u64; 2] } else { [y; 2] }; bs[0] << 56 }",
        "internal fn p(x: u8, y: u64, c: bool) -> u64 { let bs = if c { (x, y) } else { (x, 1) }; bs.1 << 56 }",
        "internal fn p(x: u8, y: u64, c: bool) -> u64 { let bs = if c { (x as u64, 1) } else { (y, 1) }; bs.0 << 56 }",
        "internal fn p(x: u64, c: bool) -> u64 { let y = 'a: { if c { break 'a x; } else { 1 } }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = 'a: { if x > 255 { break 'a x; } x }; y << 56 }",
        "internal fn p(x: u64, c: bool) -> u64 { 'a: { 'b: { if x > 255 { if c { break 'b; } else { break 'a 0; } } } x << 56 } }",
        "internal fn p(x: u64) -> u64 { 'a: { if x > 255 { break 'a; } } x << 56 }",
        "internal fn p(x: u64) -> u64 { loop { if x > 255 { break; } break; } x << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let byte = x as u8; x }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let x = x; x }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let b = x as u8; let y = { let b = x; b }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let mut b = x & 0xff; b = x; b }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let b = x & 0xff; { let b = x; b } }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { if x > 255 { let z = 1; } x }; y << 56 }",
        "internal fn p(x: u64, c: bool) -> u64 { let y = { if c { require!(x < 256, \"big\"); } x }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { const M: u64 = 0xffff; x & M }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let b = x as u8; let z = (x << 56) as u8; b }; y as u64 }",
        "internal fn p(x: u64, c: bool) -> u64 { let y = if c { let b = x as u8; b as u64 } else { let b = x; b }; y << 56 }",
        "internal fn p(x: u64) -> u64 { let y = { let z = { if x > 255 { 1 } else { 2 } }; x }; y << 56 }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; let all = b.iter(); for x in all { n |= *x << 56; } n }",
        "internal fn p(b: [u8; 8], c: [u64; 8]) -> u64 { let mut n = 0u64; let all = b.iter().zip(c.iter()); for (x, y) in all { n |= (*x as u64) << 56 | *y << 48; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let all = b.iter().map(|x| *x as u64 * 1000); for x in all { n |= x << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let all = b.iter().enumerate(); for (i, x) in all { n |= (i as u64) << 56; } n }",
        "internal fn p(b: [u64; 8], d: [u64; 8], c: bool) -> u64 { let mut n = 0u64; let all = if c { b.iter() } else { d.iter() }; for x in all { n |= *x << 56; } n }",
        "internal fn p(y: u64) -> u64 { let mut b = [1u64, 2]; let all = b.iter_mut(); for x in all { *x = y; return *x << 56; } 0 }",
        "internal fn p(y: u64) -> u64 { for x in [1u64, 2].iter_mut() { *x = y; return *x << 56; } 0 }",
        "internal fn p(y: u64) -> u64 { let all = [y, 1]; let mut all = all.iter(); *all.next().unwrap() << 56 }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; let places = 0..=256u64; for i in places { n |= i << 56; } n }",
        "internal fn p(y: u64) -> u64 { let mut n = 0u64; for i in (0..y).rev() { n |= i << 56; } n }",
        "internal fn p(y: u64) -> u64 { let all = y..; for i in all { return i << 56; } 0 }",
        "impl Two { fn iter(&self) -> Vec<u64> { vec![u64::MAX] } } internal fn p(t: Two) -> u64 { let all = t.iter(); for x in all { return x << 56; } 0 }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; for x in b.iter().map(|x| *x >> 8) { n |= x << 56; } n }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; for x in b.iter().map(|x| { if *x > 9 { return *x; } *x & 0xff }) { n |= x << 56; } n }",
        "internal fn p(b: [u8; 8], y: u64) -> u64 { let mut n = 0u64; for x in b.iter().map(|x| *x as u64 | y) { n |= x << 56; } n }",
        "internal fn p(b: [u8; 8]) -> u64 { let mut n = 0u64; for x in b.iter().copied().map(u64::from) { n |= x << 57; } n }",
        "internal fn p(b: [u8; 8], c: [u64; 2]) -> u64 { let mut n = 0u64; for x in b.iter().map(|x| *x as u64).chain(c.into_iter()) { n |= x << 56; } n }",
        "internal fn p(b: [u64; 8]) -> u64 { let mut n = 0u64; let odd = b.iter().map(|x| odd_of(*x)); for x in odd { n |= x << 56; } n }",
        "internal fn p(x: Option<u64>, y: u64) -> u64 { x.map_or(y, |a| a & 0xff) << 56 }",
        "internal fn p(x: Option<u64>) -> u64 { x.map_or(0, |a| a) << 56 }",
        "internal fn p(x: i32) -> i128 { (-(x as i128)) << 96 }",
        "internal fn p(x: i32) -> i64 { (-(x as i64)) << 32 }",
        "internal fn p(x: i32) -> i64 { (!(x as i64)) << 33 }",
        "internal fn p(x: i32, y: i32) -> i64 { (x as i64 - y as i64) << 32 }",
        "internal fn p(x: i32, y: i32) -> i128 { (x as i128 * y as i128) << 65 }",
        "internal fn p(x: i32) -> i64 { (x as i64).abs() << 32 }",
        "internal fn p(x: i64) -> u64 { (x.unsigned_abs() as u64) << 1 }",
        "internal fn p(x: i64) -> i64 { x.clamp(-200, 100) << 56 }",
        "internal fn p(x: i64) -> i64 { x.rem_euclid(200) << 56 }",
        "internal fn p(x: i64, c: bool) -> i64 { let y = if c { x } else { -1i64 }; y << 32 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let bs = xs.into_iter().collect::<Vec<u64>>(); bs[0] << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let bs = xs.into_iter().collect::<Vec<_>>(); bs[0] << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let mut bs = xs.iter().map(|x| x & 15).collect::<Vec<_>>(); bs.push(u64::MAX); bs[0] << 60 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs = xs.into_iter().collect::<Vec<u8>>(); (bs[0] as u64) << 57 }",
        "internal fn p(xs: [u8; 8]) -> u64 { xs.iter().map(|x| *x as u64).sum::<u64>() << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let v: Vec<_> = xs.iter().map(|x| x & 1).collect(); v.iter().sum::<u64>() << 63 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs = xs.iter().copied().enumerate().collect::<Vec<_>>(); (bs[0].0 as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let bs = xs.iter().collect::<Mine<u8>>(); (bs[0] as u64) << 56 }",
        "trait Take { fn collect<T>(self) -> u64; } impl Take for [u8; 8] { fn collect<T>(self) -> u64 { u64::MAX } } internal fn p(xs: [u8; 8]) -> u64 { xs.collect::<u8>() << 8 }",
        "internal fn p(x: u64) -> u64 { let mut v = Vec::<u64>::new(); v.push(x); v[0] << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let bs = xs.iter().map(|x| x & 15).collect::<Vec<u64>>(); let mut c = bs.clone(); c[0] = u64::MAX; c[0] << 60 }",
        "internal fn p(xs: [u16; 8]) -> u64 { let m = xs.iter().enumerate().collect::<BTreeMap<_, _>>(); (*m[&0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v = xs.iter().map(|x| (*x, *x as u64)).collect::<Vec<(_, u64)>>(); v[0].1 << 57 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let v = Vec::from(xs); v[0] << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let v = xs.iter().map(|x| x & 1).collect::<Vec<_>>(); (v.iter().fold::<u64, _>(0, |a, b| a + b)) << 63 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let v = xs.iter().map(|x| x & 1).collect::<Vec<_>>(); (v.iter().sum::<u64>()) << 63 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let mut v = Vec::from_iter(xs.iter().map(|x| x & 1)); v[0] = u64::MAX; v[0] << 63 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v = Vec::<u64>::from_iter(xs.iter().map(|x| *x as u64 * 256)); v[0] << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v = xs.into_iter().collect(); take(&v); (v[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v = xs.into_iter().collect::<_>(); take(&v); (v[0] as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let v: Mine<_> = xs.into_iter().collect(); (v[0] as u64) << 56 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let v: Vec<_> = xs.into_iter().collect(); v[0] << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let mut v: Vec<_> = xs.iter().map(|x| x & 1).collect(); v.push(u64::MAX); v[0] << 63 }",
        "internal fn p(x: Option<u64>) -> u64 { *x.as_ref().unwrap() << 8 }",
        "internal fn p(x: Option<u8>, y: Option<u64>) -> u64 { (x.map(u64::from).or(y).unwrap()) << 56 }",
        "internal fn p(x: Option<u8>, y: u64) -> u64 { x.map(u64::from).unwrap_or_else(|| y) << 56 }",
        "internal fn p(x: Option<u8>, y: u64) -> u64 { x.map_or_else(|| y, |b| b as u64) << 56 }",
        "internal fn p(x: Option<u64>, y: u64) -> u64 { let mut z = x.map(|a| a & 1); *z.get_or_insert(y) << 63 }",
        "internal fn p(x: Option<u64>, y: u64) -> u64 { let mut z = x.map(|a| a & 1); z.replace(y); z.unwrap() << 63 }",
        "internal fn p(x: Option<u64>, y: u64) -> u64 { let mut z = x.map(|a| a & 1); *z.as_mut().unwrap() = y; z.unwrap() << 63 }",
        "internal fn p(x: i128) -> i128 { (x >> 64) << 65 }",
        "internal fn p(x: i128) -> i128 { (x >> 63) << 64 }",
        "internal fn p(x: i128, n: u32) -> i128 { (x >> n) << 64 }",
        "internal fn p(x: i64) -> i64 { (x / 256) << 9 }",
        "internal fn p(x: i64) -> i64 { (x / -1) << 1 }",
        "internal fn p(x: i64) -> i64 { (x % 256) << 56 }",
        "internal fn p(x: i64, y: i64) -> i64 { (x % y) << 8 }",
        "internal fn p(x: i64) -> i64 { (x & -256) << 8 }",
        "internal fn p(x: i64) -> i64 { (x & 0xff) << 56 }",
        "internal fn p(x: i64) -> i64 { x.wrapping_shr(64) << 32 }",
        "internal fn p(x: i64) -> i64 { (x ^ 1) << 8 }",
    ] {
        assert_eq!(found(&format!("{BESIDE} {f}"), "").len(), 1, "{f}");
    }
}

#[test]
fn blocks_inside_blocks_are_read_once() {
    for (open, close) in [
        ("{ let a = ", "; a }"),
        ("if { let a = ", "; a > 1 } { 1u64 } else { 2u64 }"),
        ("match 1u64 { b if { let a = ", "; a > b } => 1u64, _ => 2u64 }"),
        ("Some(", ").map(|a| a & 0xff).unwrap_or(1).min(9)"),
        ("[1u64].iter().map(|b| ", ").max().unwrap_or(1)"),
        ("", ".checked_add(1).map(|a| a & 0xff).filter(|a| *a > 1).unwrap_or(1)"),
        ("-(", " + 1)"),
    ] {
        let deep = format!("{}x{}", open.repeat(24), close.repeat(24));
        let start = std::time::Instant::now();
        let p = format!("internal fn p(x: u64) -> u64 {{ let y = {deep}; y << 1 }}");
        let _ = transpile(&program(&p, ""), &Options::default());
        assert!(start.elapsed().as_secs() < 5, "{open}");
    }
}

/// How many bits are set is at most how many there are, `Self` is the type of the `impl` it is written in, and
/// `Same<u8>` is a `u8` when `type Same<T> = T`.
#[test]
fn a_count_of_bits_self_and_an_alias_are_read_for_what_they_are() {
    for items in [
        "internal fn p(x: u8) -> u16 { (x as u16) << x.count_ones() }",
        "internal fn p(x: u8) -> u16 { (x as u16) << x.leading_zeros() }",
        "internal fn p(x: u8) -> u16 { (x as u16) << x.trailing_zeros() }",
        "internal fn p(x: u8) -> u16 { (x as u16) << x.count_zeros() }",
        "internal fn p(x: u8) -> u16 { (x as u16) << x.leading_ones() }",
        "internal fn p(x: u64) -> u16 { 1u16 << (x & 15).count_ones() }",
        "struct Byte { v: u8 } impl Byte { fn new(v: u8) -> Self { Self { v } } } internal fn p(x: u8) -> u64 { let b = Byte::new(x); (b.v as u64) << 56 }",
        "struct Byte { v: u8 } impl Byte { fn new(v: u8) -> Option<Self> { Some(Self { v }) } } internal fn p(x: u8) -> u64 { let b = Byte::new(x).unwrap(); (b.v as u64) << 56 }",
        "struct Byte { v: u8 } impl Byte { fn two(v: u8) -> (Self, u8) { (Self { v }, v) } } internal fn p(x: u8) -> u64 { let b = Byte::two(x); (b.0.v as u64) << 56 }",
        "struct Byte { v: u8 } impl Byte { fn me(&self) -> &Self { self } } internal fn p(b: Byte) -> u64 { (b.me().v as u64) << 56 }",
        "struct Byte(u8); struct Wide(u64); impl Byte { fn new(v: u8) -> Self { Self(v) } } impl Wide { fn new(v: u64) -> Self { Self(v) } } internal fn p(x: u8) -> u64 { (Byte::new(x).0 as u64) << 56 }",
        "type Res<T> = core::result::Result<T, Error>; internal fn b() -> Res<u8> { Ok(1) } internal fn p() -> u64 { (b().unwrap() as u64) << 56 }",
        "type Same<T> = T; internal fn p(x: Same<u8>) -> u64 { (x as u64) << 56 }",
        "type Few<T, const N: usize> = [T; N]; internal fn p(x: Few<u8, 4>) -> u64 { (x[0] as u64) << 56 }",
        "internal fn p<T: Copy>(x: T, y: u8) -> u64 { (y as u64) << 56 }",
        "type Two = (u8, u8); internal fn p(x: Two) -> u64 { (x.0 as u64) << 56 }",
    ] {
        assert!(found(items, "").is_empty(), "{items}: {:?}", found(items, ""));
    }
    for items in [
        "internal fn p(x: u8) -> u8 { x << x.count_ones() }",
        "internal fn p(x: u16) -> u16 { (x & 255) << x.count_ones() }",
        "internal fn p(x: u8) -> u16 { (x as u16) << (x.count_ones() + 1) }",
        "internal fn p(x: i8) -> u16 { ((x as u8) as u16) << (x.count_ones() + 1) }",
        "internal fn p(x: u8) -> u16 { (x as u16) << (x as u16).leading_zeros() }",
        "struct Byte(u8); struct Wide(u64); impl Byte { fn new(v: u8) -> Self { Self(v) } } impl Wide { fn new(v: u64) -> Self { Self(v) } } internal fn p(x: u64) -> u64 { Wide::new(x).0 << 8 }",
        "struct Wide { v: u64 } impl Wide { fn new(v: u64) -> Self { Self { v } } } internal fn p(x: u64) -> u64 { Wide::new(x).v << 8 }",
        "struct Byte { v: u8 } struct Wide { v: u64 } impl Wide { fn new(v: u64) -> Self { Self { v } } } impl Byte { fn go(x: u64) -> u64 { Wide::new(x).v << 8 } } internal fn p(x: u64) -> u64 { 1 }",
        "type Same<T> = T; internal fn p(x: Same<u64>) -> u64 { x << 8 }",
        "type Pick<A, B> = B; internal fn p(x: Pick<u8, u64>) -> u64 { x << 8 }",
        "type Or<T = u64> = T; internal fn p(x: Or) -> u64 { x << 8 }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

/// `find` gives one of what it looks through, and so do the others that pick one.
#[test]
fn one_picked_out_of_a_list_is_as_large_as_any_in_it() {
    for items in [
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().find(|&&x| x != 0).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().copied().find(|x| *x != 0).unwrap_or(0); (b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().rfind(|x| **x != 0).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().max_by_key(|x| **x).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().min_by_key(|x| **x).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().max_by(|a, b| a.cmp(b)).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().min_by(|a, b| a.cmp(b)).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().nth_back(1).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let (i, b) = xs.iter().enumerate().find(|(_, x)| **x != 0).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().map(|x| x & 255).find(|x| *x != 0).unwrap(); b << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.iter().filter(|x| **x != 0).find(|x| **x > 3).unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { if let Some(b) = xs.iter().find(|x| **x != 0) { return (*b as u64) << 56; } 0 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().find_map(|x| if *x > 3 { Some(x & 255) } else { None }).unwrap(); b << 56 }",
        "internal fn p(x: u64) -> u64 { let b = if x > 3 { Some(x & 255) } else { None }; b.unwrap() << 56 }",
        "internal fn p(x: u64) -> u64 { let b = if x > 3 { None } else { Some(x & 255) }; b.unwrap() << 56 }",
        "internal fn p(x: u64) -> u64 { let b = match x { 0 => None, _ => Some(x & 255) }; b.unwrap() << 56 }",
        "internal fn p(xs: Vec<u8>) -> u64 { let b = xs.first_mut().unwrap(); (*b as u64) << 56 }",
        "internal fn p(xs: Vec<u8>) -> u64 { let b = xs.swap_remove(0); (b as u64) << 56 }",
        "internal fn p(xs: Vec<u8>) -> u64 { let b = xs.remove(0); (b as u64) << 56 }",
        "internal fn p(xs: [u8; 8]) -> u64 { let b = xs.last_mut().unwrap(); (*b as u64) << 56 }",
    ] {
        assert!(found(items, "").is_empty(), "{items}: {:?}", found(items, ""));
    }
    for items in [
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().find(|x| **x != 0).unwrap(); b << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().find(|x| { let y = 1u64; y != 0 }).unwrap(); b << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().max_by_key(|x| (**x as u8)).unwrap(); b << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().max_by(|a, b| a.cmp(b)).unwrap(); b << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().nth_back(1).unwrap(); b << 8 }",
        "internal fn p(xs: [u64; 8]) -> u64 { let b = xs.iter().find_map(|x| if *x > 3 { Some(*x) } else { Some(1) }).unwrap(); b << 8 }",
        "internal fn p(x: u64) -> u64 { let b = if x > 300 { Some(x) } else { None }; b.unwrap() << 8 }",
        "internal fn p(x: u64) -> u64 { let b = if x > 300 { None } else { Some(x) }; b.unwrap() << 56 }",
        "internal fn p(x: u64) -> u64 { let b = if x > 3 { Some(x & 255) } else if x > 2 { Some(x) } else { None }; b.unwrap() << 57 }",
        "internal fn p(x: u64) -> u64 { let b = match x { 0 => None, 1 => Some(1), _ => Some(x) }; b.unwrap() << 8 }",
        "internal fn p(xs: Vec<u64>) -> u64 { let b = xs.swap_remove(0); b << 8 }",
        "internal fn p(xs: [u8; 8]) -> u8 { let b = xs.iter().find(|x| **x != 0).unwrap(); *b << 1 }",
        "internal fn p(xs: [u64; 8]) -> bool { xs.iter().find(|x| (**x << 8) != 0).is_some() }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

/// `reduce` and `fold` give a number of the type they work on, and a field of type `T` is what the struct is given.
#[test]
fn what_a_fold_gives_and_what_a_struct_is_given_have_a_type() {
    for items in [
        "internal fn pack(xs: [u8; 8]) -> u64 { let b = xs.into_iter().reduce(|a, b| a.max(b)).unwrap(); (b as u64) << 56 }",
        "internal fn pack(xs: [u8; 8]) -> u64 { let b = xs.iter().copied().reduce(|a, b| a ^ b).unwrap_or(0); (b as u64) << 56 }",
        "internal fn pack(xs: [u8; 8]) -> u64 { let b = xs.iter().fold(0u8, |a, b| a.max(*b)); (b as u64) << 56 }",
        "struct Byte<T> { v: T } internal fn pack(b: Byte<u8>) -> u64 { (b.v as u64) << 56 }",
        "struct Byte<T> { v: T } internal fn pack(b: &Byte<u8>) -> u64 { (b.v as u64) << 56 }",
        "struct Byte<T> { v: Vec<T> } internal fn pack(b: Byte<u8>) -> u64 { (b.v[0] as u64) << 56 }",
        "struct Byte<const N: usize> { v: [u8; N] } internal fn pack(b: Byte<4>) -> u64 { (b.v[0] as u64) << 56 }",
        "struct Two<A, B> { a: A, b: B } internal fn pack(t: Two<u64, u8>) -> u64 { (t.b as u64) << 56 }",
        "struct In<T> { v: T } struct Out<T> { i: In<T> } internal fn pack(o: Out<u8>) -> u64 { (o.i.v as u64) << 56 }",
        "struct Byte<T>(T); internal fn pack(b: Byte<u8>) -> u64 { (b.0 as u64) << 56 }",
        "struct Byte<T> { v: T } type B = Byte<u8>; internal fn pack(b: B) -> u64 { (b.v as u64) << 56 }",
        "struct Byte<T> { v: T } internal fn pack(b: Option<Byte<u8>>) -> u64 { let b = b.unwrap(); (b.v as u64) << 56 }",
        "struct Byte<T> { v: T } internal fn pack(bs: Vec<Byte<u8>>) -> u64 { let mut n = 0u64; for b in &bs { n = (b.v as u64) << 56; } n }",
    ] {
        assert!(found(items, "").is_empty(), "{items}: {:?}", found(items, ""));
    }
    for items in [
        "internal fn pack(xs: [u8; 8]) -> u64 { let b = xs.iter().fold(0u64, |a, b| a + *b as u64); b << 56 }",
        "internal fn pack(xs: [u8; 8]) -> u64 { let b = xs.iter().fold(0, |a, b| a + *b as u64); b << 56 }",
        "internal fn pack(xs: [u64; 8]) -> u64 { let b = xs.into_iter().reduce(|a, b| a.max(b)).unwrap(); b << 56 }",
        "internal fn pack(xs: [u8; 8]) -> u64 { let b = xs.iter().map(|x| *x as u64).reduce(|a, b| a * b).unwrap(); b << 56 }",
        "internal fn pack(xs: [u8; 8]) -> u64 { let b = xs.iter().map(|x| (*x & 1) as u64).reduce(|a, b| a + b * 9).unwrap(); b << 60 }",
        "struct Byte<T> { v: T } internal fn pack(b: Byte<u64>) -> u64 { b.v << 56 }",
        "struct Two<A, B> { a: A, b: B } internal fn pack(t: Two<u64, u8>) -> u64 { t.a << 56 }",
        "struct In<T> { v: T } struct Out<T> { i: In<T> } internal fn pack(o: Out<u64>) -> u64 { o.i.v << 56 }",
        "struct Byte<T = u8> { v: T } internal fn pack(b: Byte<u64>) -> u64 { b.v << 56 }",
        "struct Byte<T> { v: T } internal fn pack<T: Into<u64>>(b: Byte<T>) -> u64 { let n: u64 = b.v.into(); n << 56 }",
        "struct Byte<T> { v: T } internal fn pack(x: u64) -> u64 { let b = Byte { v: x }; b.v << 56 }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

/// What is in a variant has the type its `enum` says.
#[test]
fn what_is_in_a_variant_has_the_type_it_is_declared_with() {
    for items in [
        "enum Byte { Value(u8) } internal fn pack(b: Byte) -> u64 { match b { Byte::Value(v) => (v as u64) << 56 } }",
        "enum Byte { Value(u8), None } internal fn pack(b: &Byte) -> u64 { match b { Byte::Value(v) => (*v as u64) << 56, Byte::None => 0 } }",
        "enum Byte { Value { v: u8 } } internal fn pack(b: Byte) -> u64 { match b { Byte::Value { v } => (v as u64) << 56 } }",
        "enum Byte { Two(u64, u8) } internal fn pack(b: Byte) -> u64 { match b { Byte::Two(_, v) => (v as u64) << 56 } }",
        "enum Byte<T> { Value(T) } internal fn pack(b: Byte<u8>) -> u64 { match b { Byte::Value(v) => (v as u64) << 56 } }",
        "enum Byte { Value(u8), Other } internal fn pack(b: Byte) -> u64 { if let Byte::Value(v) = b { return (v as u64) << 56; } 0 }",
        "enum Byte { Value(u8) } internal fn pack(b: Option<Byte>) -> u64 { if let Some(Byte::Value(v)) = b { return (v as u64) << 56; } 0 }",
        "enum Byte { Value(u8) } type B = Byte; internal fn pack(b: B) -> u64 { match b { B::Value(v) => (v as u64) << 56 } }",
        "enum Byte { Value(u8) } impl Byte { fn pack(&self) -> u64 { match self { Self::Value(v) => (*v as u64) << 56 } } }",
        "enum Byte { Value([u8; 4]) } internal fn pack(b: Byte) -> u64 { match b { Byte::Value(v) => (v[0] as u64) << 56 } }",
        "struct In { n: u8 } enum Byte { Value(In) } internal fn pack(b: Byte) -> u64 { match b { Byte::Value(i) => (i.n as u64) << 56 } }",
    ] {
        assert!(found(items, "").is_empty(), "{items}: {:?}", found(items, ""));
    }
    for items in [
        "enum Byte { Value(u64) } internal fn pack(b: Byte) -> u64 { match b { Byte::Value(v) => v << 56 } }",
        "enum Byte { Value { v: u64 } } internal fn pack(b: Byte) -> u64 { match b { Byte::Value { v } => v << 56 } }",
        "enum Byte { Two(u64, u8) } internal fn pack(b: Byte) -> u64 { match b { Byte::Two(v, _) => v << 56 } }",
        "enum Byte<T> { Value(T) } internal fn pack(b: Byte<u64>) -> u64 { match b { Byte::Value(v) => v << 56 } }",
        "enum Byte<T> { Value(T) } internal fn pack(x: u64) -> u64 { let b = Byte::Value(x); match b { Byte::Value(v) => v << 56 } }",
        "enum Byte { A(u8), B(u64) } internal fn pack(b: Byte) -> u64 { match b { Byte::A(v) => (v as u64) << 56, Byte::B(v) => v << 56 } }",
        "enum Byte { A(u8), B(u64) } internal fn pack(b: Byte) -> u64 { match b { Byte::A(v) => 1, Byte::B(v) => v << 56 } }",
        "enum Byte { Two(u8, u64, u8) } internal fn pack(b: Byte) -> u64 { match b { Byte::Two(.., v, _) => v << 56 } }",
        "enum One { V(u8) } enum Two { V(u64) } internal fn pack(b: Two) -> u64 { match b { Two::V(v) => v << 56 } }",
        "enum Byte { Value(u8) } internal fn pack(b: Option<u64>) -> u64 { if let Some(v) = b { return v << 56; } 0 }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

/// `(a, ..)` counts from the front and `(.., a)` from the end, and `.map(byte)` gives what `byte` does.
#[test]
fn a_rest_and_a_function_by_its_name_keep_their_types() {
    for items in [
        "internal fn pack(b: (u8, u8, u8)) -> u64 { let (a, ..) = b; (a as u64) << 56 }",
        "internal fn pack(b: (u64, u8, u8)) -> u64 { let (.., a) = b; (a as u64) << 56 }",
        "internal fn pack(b: (u8, u64, u8)) -> u64 { let (a, .., c) = b; ((a as u64) << 56) | ((c as u64) << 48) }",
        "internal fn pack(b: (u8, u64)) -> u64 { let (a, .., _) = b; (a as u64) << 56 }",
        "struct Three(u64, u8, u8); internal fn pack(b: Three) -> u64 { let Three(.., c) = b; (c as u64) << 56 }",
        "struct Three(u8, u64, u64); internal fn pack(b: Three) -> u64 { let Three(a, ..) = b; (a as u64) << 56 }",
        "enum Of { Three(u64, u64, u8) } internal fn pack(b: Of) -> u64 { match b { Of::Three(.., c) => (c as u64) << 56 } }",
        "enum Of { Three(u64, u64, u8), Two(u8, u64) } internal fn pack(b: Of) -> u64 { match b { Of::Three(.., c) => (c as u64) << 56, Of::Two(a, ..) => (a as u64) << 56 } }",
        "internal fn byte(x: u64) -> u8 { x as u8 } internal fn pack(xs: Vec<u64>) -> u64 { let mut t = 0; for b in xs.into_iter().map(byte) { t |= (b as u64) << 56; } t }",
        "internal fn byte(x: u64) -> u8 { x as u8 } internal fn pack(x: Option<u64>) -> u64 { let b = x.map(byte).unwrap_or(0); (b as u64) << 56 }",
        "internal fn byte(x: u64) -> u8 { x as u8 } internal fn pack(x: Option<u64>) -> u64 { let b = x.map_or(0, byte); (b as u64) << 56 }",
        "internal fn byte(x: u64) -> Option<u8> { Some(x as u8) } internal fn pack(xs: Vec<u64>) -> u64 { let mut t = 0; for b in xs.into_iter().filter_map(byte) { t |= (b as u64) << 56; } t }",
        "mod m { pub fn byte(x: u64) -> u8 { x as u8 } } internal fn pack(x: Option<u64>) -> u64 { let b = x.map(m::byte).unwrap_or(0); (b as u64) << 56 }",
        "struct Byte(u8); internal fn pack(x: Option<u8>) -> u64 { let b = x.map(Byte).unwrap(); (b.0 as u64) << 56 }",
        "internal fn zero() -> u8 { 0 } internal fn byte(x: u64) -> u8 { x as u8 } internal fn pack(x: Option<u64>) -> u64 { let b = x.map_or_else(zero, byte); (b as u64) << 56 }",
        "internal fn pack(xs: [u8; 4]) -> u64 { let mut t = 0; for b in xs.into_iter().map(u64::from) { t |= b << 56; } t }",
    ] {
        assert!(found(items, "").is_empty(), "{items}: {:?}", found(items, ""));
    }
    for items in [
        "internal fn pack(b: (u8, u8, u64)) -> u64 { let (.., a) = b; a << 56 }",
        "internal fn pack(b: (u64, u8, u8)) -> u64 { let (a, ..) = b; a << 56 }",
        "internal fn pack(b: (u8, u64, u8)) -> u64 { let (.., c, _) = b; c << 56 }",
        "struct Three(u8, u8, u64); internal fn pack(b: Three) -> u64 { let Three(.., c) = b; c << 56 }",
        "enum Of { Three(u8, u8, u64) } internal fn pack(b: Of) -> u64 { match b { Of::Three(.., c) => c << 56 } }",
        "enum Of { Three(u8, u8, u64) } internal fn pack(b: Of) -> u64 { match b { Of::Three(.., c, _) => (c as u64) << 56, Of::Three(.., c) => c << 56 } }",
        "mod a { pub struct T(pub u64, pub u8); } mod b { pub struct T(pub u64); } internal fn pack(t: b::T) -> u64 { let b::T(.., x) = t; x << 56 }",
        "internal fn wide(x: u8) -> u64 { x as u64 * 1000 } internal fn pack(xs: [u8; 4]) -> u64 { let mut t = 0; for b in xs.into_iter().map(wide) { t |= b << 56; } t }",
        "internal fn wide(x: u8) -> u64 { x as u64 * 1000 } internal fn pack(x: Option<u8>) -> u64 { let b = x.map_or(0, wide); b << 56 }",
        "internal fn wide() -> u64 { 1000 } internal fn byte(x: u64) -> u64 { x & 1 } internal fn pack(x: Option<u64>) -> u64 { let b = x.map_or_else(wide, byte); b << 56 }",
        "internal fn byte(x: u64) -> u8 { x as u8 } internal fn pack(x: Option<u64>) -> u64 { let byte = |x: u64| x; let b = x.map(byte).unwrap_or(0); b << 56 }",
        "internal fn byte(x: u64) -> u8 { x as u8 } internal fn pack(x: u64) -> u64 { let byte = |x: u64| x; let b = byte(x); b << 56 }",
        "internal fn byte(x: u64) -> u8 { x as u8 } internal fn pack(x: u64, byte: fn(u64) -> u64) -> u64 { let b = byte(x); b << 56 }",
        "mod a { pub fn f(x: u64) -> u8 { x as u8 } } mod b { pub fn f(x: u64) -> u64 { x } } internal fn pack(x: Option<u64>) -> u64 { let v = x.map(b::f).unwrap_or(0); v << 56 }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

/// `A(v) | B(v)` gives `v` once, and what a function or a type is given is put in its place: `T` in `fn first<T>`.
#[test]
fn alternatives_and_generics_keep_their_types() {
    for items in [
        "enum Byte { A(u8), B(u8) } internal fn pack(x: Byte) -> u64 { match x { Byte::A(v) | Byte::B(v) => (v as u64) << 56 } }",
        "enum Byte { A(u8), B { v: u8 }, C(u64, u8) } internal fn pack(x: Byte) -> u64 { match x { Byte::A(v) | Byte::B { v } | Byte::C(_, v) => (v as u64) << 56 } }",
        "internal fn pack(x: (u8, u8)) -> u64 { let ((v, 0) | (_, v)) = x; (v as u64) << 56 }",
        "mod helper { pub fn identity<T>(v: T) -> T { v } } internal fn pack(x: u8) -> u64 { (helper::identity::<u8>(x) as u64) << 56 }",
        "internal fn identity<T>(v: T) -> T { v } internal fn pack(x: u8) -> u64 { (identity(x) as u64) << 56 }",
        "internal fn first<T: Copy>(v: &[T]) -> T { v[0] } internal fn pack(x: [u8; 4]) -> u64 { (first(&x) as u64) << 56 }",
        "internal fn first<T: Copy>(v: &[T]) -> Option<T> { v.first().copied() } internal fn pack(x: Vec<u8>) -> u64 { (first(&x).unwrap() as u64) << 56 }",
        "internal fn two<A, B>(a: A, b: B) -> (B, A) { (b, a) } internal fn pack(x: u8, y: u64) -> u64 { let (_, a) = two(x, y); (a as u64) << 56 }",
        "struct Byte<T> { v: T } impl<T: Copy> Byte<T> { fn get(&self) -> T { self.v } } internal fn pack(b: Byte<u8>) -> u64 { (b.get() as u64) << 56 }",
        "struct Byte<T> { v: T } impl<U: Copy> Byte<U> { fn get(&self) -> U { self.v } } internal fn pack(b: Byte<u8>) -> u64 { (b.get() as u64) << 56 }",
        "struct In { n: u8 } internal fn identity<T>(v: T) -> T { v } internal fn pack(x: In) -> u64 { (identity(x).n as u64) << 56 }",
        "internal fn identity<T>(v: T) -> T { v } internal fn pack(x: Option<u8>) -> u64 { let b = x.map(identity).unwrap(); (b as u64) << 56 }",
        "struct Two<A, B> { a: A, b: B } impl<B: Copy, A: Copy> Two<A, B> { fn get(&self) -> B { self.b } } internal fn pack(t: Two<u64, u8>) -> u64 { (t.get() as u64) << 56 }",
    ] {
        assert!(found(items, "").is_empty(), "{items}: {:?}", found(items, ""));
    }
    for items in [
        "enum Byte { A(u8), B(u64) } internal fn pack(x: Byte) -> u64 { match x { Byte::A(v) => 1, Byte::B(v) => v << 56 } }",
        "enum Byte { A(u64), B(u64) } internal fn pack(x: Byte) -> u64 { match x { Byte::A(v) | Byte::B(v) => v << 56 } }",
        "enum Byte { A(u8, u64), B(u64, u8) } internal fn pack(x: Byte) -> u64 { match x { Byte::A(_, v) | Byte::B(v, _) => v << 56 } }",
        "internal fn identity<T>(v: T) -> T { v } internal fn pack(x: u64) -> u64 { identity::<u64>(x) << 56 }",
        "internal fn identity<T>(v: T) -> T { v } internal fn pack(x: u64) -> u64 { identity(x) << 56 }",
        "internal fn two<A, B>(a: A, b: B) -> (B, A) { (b, a) } internal fn pack(x: u8, y: u64) -> u64 { let (b, _) = two(x, y); b << 56 }",
        "internal fn make<T: Default>() -> T { T::default() } internal fn pack() -> u64 { let x: u64 = make(); x << 56 }",
        "struct Byte<T> { v: T } impl<T: Copy> Byte<T> { fn get(&self) -> T { self.v } } internal fn pack(b: Byte<u64>) -> u64 { b.get() << 56 }",
        "struct Two<A, B> { a: A, b: B } impl<B: Copy, A: Copy> Two<A, B> { fn get(&self) -> B { self.b } } internal fn pack(t: Two<u8, u64>) -> u64 { t.get() << 56 }",
    ] {
        assert_eq!(found(items, "").len(), 1, "{items}");
    }
}

/// Every method a `u8` and an `i16` have in Rust 1.100, what each takes and what it gives, as the compiler says.
#[test]
fn every_method_of_a_number_gives_what_rust_says() {
    let small = [
        "ilog",
        "count_",
        "leading_",
        "trailing_",
        "bit_width",
        "highest_one",
        "lowest_one",
    ];
    let (mut fit, mut lose) = (0, 0);
    for line in include_str!("fixtures/numbers.txt").lines() {
        let [on, name, takes, gives] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let takes: Vec<&str> = takes.split(',').collect();
        let params: Vec<String> = takes
            .iter()
            .zip("xyzw".chars())
            .map(|(t, n)| format!("{n}: {}", t.replace('&', "")))
            .collect();
        let args: Vec<String> = takes
            .iter()
            .zip("xyzw".chars())
            .map(|(t, n)| format!("{}{n}", if t.starts_with('&') { "&" } else { "" }))
            .collect();
        let (one, after) = match gives.chars().next() {
            Some('(') => (&gives[1..gives.find(',').unwrap()], ".0"),
            Some('[') => ("u8", "[0]"),
            Some('O') => (&gives[7..gives.len() - 1], ".unwrap()"),
            _ => (gives, ""),
        };
        let fits = matches!(one, "u8" | "bool") || small.iter().any(|s| name.contains(s) && !name.contains("isolate"));
        *(if fits { &mut fit } else { &mut lose }) += 1;
        for call in [
            format!("x.{name}({})", args[1..].join(", ")),
            format!("{on}::{name}({})", args.join(", ")),
        ] {
            let items = format!(
                "internal fn pack({}) -> u64 {{ ({call}{after} as u64) << 56 }}",
                params.join(", ")
            );
            assert_eq!(found(&items, "").is_empty(), fits, "{items}");
        }
    }
    assert!(fit > 90 && lose > 50, "{fit} {lose}");
    // tighter than the type, and one a trait from elsewhere may give
    for (items, want) in [
        ("internal fn pack(x: u16) -> u64 { (x.isqrt() as u64) << 56 }", 0),
        ("internal fn pack(x: u8, y: u64) -> u64 { (x as u64).div_ceil(y) << 56 }", 0),
        ("internal fn pack(x: Option<u8>) -> u64 { (x.map(u8::to_be).unwrap() as u64) << 56 }", 0),
        ("internal fn pack(x: Option<u8>) -> u64 { (x.map(u8::cast_signed).unwrap() as u64) << 56 }", 1),
        ("use other::Widen; internal fn pack(x: u8) -> u64 { (u8::widen(x) as u64) << 56 }", 1),
        ("use other::Widen; internal fn pack(x: u8) -> u64 { (x.widen() as u64) << 56 }", 1),
        ("trait Flip { fn to_be_wide(self) -> u64; } impl Flip for u8 { fn to_be_wide(self) -> u64 { u64::MAX } } internal fn pack(x: u8) -> u64 { u8::to_be_wide(x) << 56 }", 1),
    ] {
        assert_eq!(found(items, "").len(), want, "{items}");
    }
}

/// Every line of `lists.txt` compiles as Rust. `both` has `@` for the type of one element, and fits with a `u8` there
/// and not with a `u64`: it is how a program gets to one of a list, to what is in an `Option`, or to what a closure or
/// a pointer to a function gives. In `loses` and `fits` one value is written after it is checked, or isn't.
#[test]
fn one_of_a_list_and_what_a_function_gives_keep_their_type() {
    let mut seen = [0; 3];
    for line in include_str!("fixtures/lists.txt").lines() {
        let [kind, params, body] = line.splitn(3, '|').collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let fits = |one: &str| {
            let items = format!("internal fn pack({params}) -> u64 {{ {body} }}").replace('@', one);
            found(&items, "").is_empty()
        };
        match kind {
            "both" => {
                assert!(fits("u8"), "refused, and loses nothing: {line}");
                assert!(!fits("u64"), "passed, and loses bits: {line}");
                seen[0] += 1;
            }
            "loses" => {
                assert!(!fits(""), "passed, and loses bits: {line}");
                seen[1] += 1;
            }
            "fits" => {
                assert!(fits(""), "refused, and loses nothing: {line}");
                seen[2] += 1;
            }
            _ => panic!("{line}"),
        }
    }
    assert_eq!(seen, [134, 75, 16]);
}

/// Every line of `results.txt` compiles as Rust. What `Err` holds has its own type, and is never taken for what `Ok` holds.
/// What a `break` takes out of a loop or a named block has the type of that value where the `break` is.
#[test]
fn what_went_wrong_and_what_a_break_gives_have_their_own_types() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/results.txt").lines() {
        let [kind, params, body] = line.splitn(3, '|').collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let refused = !found(&format!("internal fn pack({params}) -> u64 {{ {body} }}"), "").is_empty();
        assert_eq!(refused, kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [54, 36]);
    for (items, want) in [
        ("struct Row { r: Result<u8, u64> } internal fn pack(x: Row) -> u64 { match x.r { Err(b) => (b as u64) << 56, _ => 0 } }", 1),
        ("struct Row { r: Result<u64, u8> } internal fn pack(x: Row) -> u64 { match x.r { Err(b) => (b as u64) << 56, _ => 0 } }", 0),
        ("internal fn read(x: u64) -> Result<u8, u64> { Err(x) } internal fn pack(x: u64) -> u64 { match read(x) { Err(b) => (b as u64) << 56, _ => 0 } }", 1),
        ("internal fn read(x: u8) -> Result<u64, u8> { Err(x) } internal fn pack(x: u8) -> u64 { match read(x) { Err(b) => (b as u64) << 56, _ => 0 } }", 0),
        ("type Read = Result<u8, u64>; internal fn pack(x: Read) -> u64 { match x { Err(b) => (b as u64) << 56, _ => 0 } }", 1),
        ("type Read = Result<u64, u8>; internal fn pack(x: Read) -> u64 { match x { Err(b) => (b as u64) << 56, _ => 0 } }", 0),
        ("type Read<T> = core::result::Result<T, u64>; internal fn pack(x: Read<u8>) -> u64 { match x { Err(b) => (b as u64) << 56, _ => 0 } }", 1),
        ("type Read<T> = core::result::Result<u64, T>; internal fn pack(x: Read<u8>) -> u64 { match x { Err(b) => (b as u64) << 56, _ => 0 } }", 0),
        // a type of its own with one of these names
        ("enum Got { Ok(u8), Err(u64) } internal fn pack(x: Got) -> u64 { match x { Got::Err(b) => (b as u64) << 56, _ => 0 } }", 1),
        ("enum Got { Ok(u64), Err(u8) } internal fn pack(x: Got) -> u64 { match x { Got::Err(b) => (b as u64) << 56, _ => 0 } }", 0),
    ] {
        assert_eq!(found(items, "").len(), want, "{items}");
    }
}

/// Every line of `literals.txt` compiles as Rust. `Byte { v: x }` and `Value::A(x)` are given what `x` is, and
/// `bytes[r]` is a list when `r` is a range.
#[test]
fn a_literal_is_given_what_is_in_it() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/literals.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        assert_eq!(!found(items, "").is_empty(), kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [41, 55]);
}

/// Every line of `maps.txt` compiles as Rust. What is kept under a key is of the type the map names second, a key of the
/// first, and going over one gives both.
#[test]
fn a_map_gives_what_its_type_says_it_holds() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/maps.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        assert_eq!(!found(items, "").is_empty(), kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [49, 52]);
}

/// Every line of `wrapped.txt` compiles as Rust. A type that is left out is the one its `struct` says, where somebody
/// wrote the type, and is not known where nobody did. A `NonZeroU8` holds a `u8`, a `Wrapping<u8>` too.
#[test]
fn a_type_that_is_left_out_is_the_default_only_where_a_type_is_written() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/wrapped.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        assert_eq!(!found(items, "").is_empty(), kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [53, 36]);
}

/// Every line of `paired.txt` compiles as Rust: a list of pairs, taken apart in every way.
#[test]
fn what_is_in_a_pair_is_known_however_it_is_taken_out() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/paired.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        assert_eq!(!found(items, "").is_empty(), kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [47, 47]);
}

/// Every line of `held_in.txt` compiles as Rust: what an iterator gives, when only its type says so, and what is in a
/// cell, and what a closure makes of each when it has a `return` in it. A branch that never gives a value says nothing of it.
#[test]
fn what_an_iterator_or_a_cell_holds_is_what_its_type_says() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/held_in.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        assert_eq!(!found(items, "").is_empty(), kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [134, 99]);
}

/// Every line of `later.txt` compiles as Rust: `let b;` is of the type of what is put in it later. What only names an
/// argument of a macro, or is put in another `b`, says nothing of it.
#[test]
fn a_name_is_of_the_type_of_what_is_put_in_it_later() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/later.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        assert_eq!(!found(items, "").is_empty(), kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [36, 19]);
}

/// Every line of `filled.txt` compiles as Rust: a list or a map made empty holds what is put in it.
#[test]
fn a_list_made_empty_holds_what_is_put_in_it() {
    let mut seen = [0; 2];
    for line in include_str!("fixtures/filled.txt").lines() {
        let (kind, items) = line.split_once('|').expect(line);
        assert_eq!(!found(items, "").is_empty(), kind == "loses", "{line}");
        seen[usize::from(kind == "fits")] += 1;
    }
    assert_eq!(seen, [19, 20]);
}

/// Every line of `mine.txt` compiles as Rust: how many an iterator gives is a `usize`, and in `impl Byte<u8>` the
/// type's own `T` is a `u8`.
#[test]
fn a_count_is_a_usize_and_an_impl_says_what_its_type_holds() {
    let wrong: Vec<_> = (include_str!("fixtures/mine.txt").lines())
        .filter(|line| {
            let (kind, items) = line.split_once('|').expect(line);
            assert!(["fits", "loses"].contains(&kind), "{line}");
            found(items, "").is_empty() != (kind == "fits")
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each step of a chain is read once. Twice would be 2^40 times here, and no test would end.
#[test]
fn a_long_chain_of_lookups_is_read_once() {
    for (of, step) in [
        ("std::collections::HashMap<u8, ", ".get(&1).unwrap()"),
        ("std::collections::BTreeMap<u8, ", "[&1]"),
        ("Vec<", ".get(1).unwrap()"),
    ] {
        for (last, want) in [("u8", 0), ("u64", 1)] {
            let ty = format!("{}{last}{}", of.repeat(40), ">".repeat(40));
            let body = format!("(m{} as u64) << 56", step.repeat(40));
            let items = format!("internal fn pack(m: {ty}) -> u64 {{ {body} }}");
            assert_eq!(found(&items, "").len(), want, "{step} {last}");
        }
    }
}

#[test]
fn a_function_kept_under_a_name_gives_what_its_type_says() {
    for (items, want) in [
        // the program's own function of that name is not the one called
        ("internal fn f(v: u8) -> u8 { v } internal fn pack(x: u64, f: fn(u64) -> u64) -> u64 { f(x) << 8 }", 1),
        ("internal fn f(v: u64) -> u64 { v } internal fn pack(x: u8, f: fn(u8) -> u8) -> u64 { (f(x) as u64) << 56 }", 0),
        ("internal fn low(v: u64) -> u8 { v as u8 } internal fn pack(x: u64) -> u64 { let f: fn(u64) -> u8 = low; (f(x) as u64) << 56 }", 0),
        ("struct Ops { pick: fn(u64) -> u8 } internal fn pack(x: u64, o: Ops) -> u64 { ((o.pick)(x) as u64) << 56 }", 0),
        ("struct Ops { pick: fn(u8) -> u64 } internal fn pack(x: u8, o: Ops) -> u64 { (o.pick)(x) << 8 }", 1),
        ("type Pick = fn(u64) -> u8; internal fn pack(x: u64, f: Pick) -> u64 { (f(x) as u64) << 56 }", 0),
        ("type Pick = fn(u8) -> u64; internal fn pack(x: u8, f: Pick) -> u64 { f(x) << 8 }", 1),
    ] {
        assert_eq!(found(items, "").len(), want, "{items}");
    }
}

/// `small` next to a `small` in some other module: what a `use` brings in is not what the other one is.
#[test]
fn a_renamed_function_is_not_the_one_that_had_the_name() {
    for items in [
        "mod h { pub fn wide(x: u64) -> u64 { x } } mod d { pub fn small(x: u64) -> u8 { 1 } } use h::wide as small; internal fn pack(y: u64) -> u64 { (small(y) as u64) << 8 }",
        "extern crate self as me; mod h { pub fn wide(x: u64) -> u64 { x } } mod d { pub mod h { pub fn wide(x: u64) -> u8 { 1 } } } internal fn pack(y: u64) -> u64 { (me::h::wide(y) as u64) << 8 }",
        "mod o { pub fn small(x: u64) -> u64 { x } } use core::mem::size_of_val as small; mod d { pub fn small(x: u64) -> u8 { 1 } } internal fn pack(y: u64) -> u64 { (small(&y) as u64) << 62 }",
    ] {
        assert!(!found(items, "").is_empty(), "{items}");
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
        assert!(found(items, "").is_empty(), "{items}");
    }
}
