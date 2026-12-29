// What the five mains share: the generated program, the file, and one run of the program under the clock.
use crate::{prog, rt};
pub use rt::V;
/// The language stops a run at 3,000,000 steps, a number its runtime is given with each run. These programs need billions, so more is given here, and the compiler is told so. Steps are still counted.
const STEPS: i64 = 1 << 40;
/// The file named on the command line, kept until the program ends.
pub fn file() -> &'static [u8] { std::fs::read(std::env::args().nth(1).expect("usage: main INPUT")).unwrap().leak() }
/// A file that holds one whole number.
pub fn number() -> i64 { std::str::from_utf8(file()).unwrap().trim().parse().unwrap() }
/// Bytes as a text of the language, one letter for each byte. Nothing is copied.
pub fn text(b: &'static [u8]) -> V { if b.len() <= 7 { rt::from_units(&b.iter().map(|&x| x as u16).collect::<Vec<_>>()) } else { rt::long(Box::leak(Box::new(rt::TextObj::of(b)))) } }
/// The letters of a text of one byte each.
pub fn bytes(v: &V) -> &[u8] { if let rt::K::Text(false, n, p) = v.k() { unsafe { std::slice::from_raw_parts(p, n as usize) } } else { panic!("not a text of bytes") } }
/// The items of a list.
pub fn items(v: V) -> Vec<V> { (0..rt::len(v).n()).map(|i| rt::at(v, V::Num(i))).collect() }
/// Whether a number further than 2^26 from 0 is in there: then the copy of the program that counts on there being none is not run.
fn far(v: V) -> bool { match v.k() { rt::K::Num(n) => n.abs() > 1 << 26, rt::K::List(_) => items(v).into_iter().any(far), rt::K::Map(_) => true, _ => false } }
/// Runs the program's main on one input. The time is that of the call and nothing else. A program that stops, for want of memory for example, ends here with an error.
pub fn run(input: V) -> (V, u128) {
    let order = prog::PROGRAM.order().ok().unwrap();
    unsafe { rt::FAR = far(input) }
    let start = std::time::Instant::now();
    let out = rt::attempt(order[0], input, b"null", STEPS);
    let ns = start.elapsed().as_nanos();
    // A run that guessed wrong about its input starts again from the input's text, which is not given here. It would be wrong, so it is refused.
    assert_eq!(order[0].at.load(std::sync::atomic::Ordering::Relaxed), 0, "a wrong guess about the input");
    match out { Ok(v) => (v, ns), Err(why) => { eprintln!("the program stopped{}", why.map_or(String::new(), |w| format!(": {w}"))); std::process::exit(1) } }
}
