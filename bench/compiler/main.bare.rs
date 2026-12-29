// What main.rs is, without Rust's standard library: main <inputs.json> <repeats>, writes out.json. `start` and all it stands on are made ahead, with rt.rs.
/// The items of a JSON list, as they are written.
fn split(s: &'static [u8]) -> Vec<&'static [u8]> {
    let (mut out, mut d, mut q, mut from, mut i) = (Vec::new(), 0, false, 1, 0);
    while let Some(&c) = s.get(i) { let end = match c { b'\\' if q => { i += 1; false } b'"' => { q = !q; false } b'[' | b'{' if !q => { d += 1; false } b']' | b'}' if !q => { d -= 1; d == 0 && i > from } b',' if !q => d == 1, _ => false }; if end { out.push(s.get(from..i).unwrap_or(&[])); from = i + 1 } i += 1 } out
}
pub fn start(p: &'static Program) {
    let file = std::mem::ManuallyDrop::new(sys::read(sys::arg(1))); let file: &'static [u8] = unsafe { std::slice::from_raw_parts(file.as_ptr(), file.len()) };
    let raw = split(file); let reps = sys::arg(2).iter().fold(0, |n, c| n * 10 + (c - b'0') as usize); let mut out = Vec::new();
    let bad = |why: &str| { let mut o = Vec::new(); for s in ["{\"unsupported\":\"", why, "\"}"] { o.extend_from_slice(s.as_bytes()) } sys::write(b"out.json", &o) };
    let order = match p.order() { Ok(o) => o, Err(u) => return bad(u) };
    for r in raw.iter() { unsafe { reset() } if !out.is_empty() { out.push(b',') } match Program::run(&order, Program::read(&order, from_json(r)), r) { Ok(v) => { out.extend_from_slice(b"{\"ok\":"); out.extend_from_slice(&to_json(v)); out.push(b'}') } Err(None) => out.extend_from_slice(b"{\"err\":\"stopped\"}"), Err(Some(u)) => return bad(u) } }
    let mut ns = 0;
    for _ in 0..reps { unsafe { reset() } let xs: Vec<Given> = raw.iter().map(|r| Program::read(&order, from_json(r))).collect(); let t = sys::nanos(); for (x, r) in xs.iter().zip(raw.iter()) { let _ = std::hint::black_box(Program::run(&order, *x, r)); } ns += sys::nanos() - t }
    let mut o = Vec::new(); for s in [b"{\"ns\":", &*to_json(V::Num(ns as i64)), b",\"rows\":[", &out, b"]}"] { o.extend_from_slice(s) } sys::write(b"out.json", &o)
}
