// Holds the numbers of speak.tock and asks it for them, a piece at a time. It works out nothing itself: it reads the weights and the
// lines, asks for the wiring, then goes step by step. The language stops a run at about 3 million steps, so a piece that needs more is
// asked for again in halves: fewer moments, and then fewer channels.
//   speak weights lines.txt out/ hands [keep]     a line: name, voice, then its sounds as numbers. A song has four more numbers for each sound, after a slash. For each, out/name.pcm: 24,000 numbers a second
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
use rt::*;
use std::collections::HashMap;
unsafe extern "C" { fn fork() -> i32; fn wait(s: *mut i32) -> i32; }
fn main() { std::thread::Builder::new().stack_size(1 << 30).spawn(go).unwrap().join().unwrap() }
#[derive(Clone, Copy)] struct Tensor { v: V, rows: usize, wide: usize }
struct Step { op: String, out: String, xs: Vec<String>, ws: Vec<String>, p: V, len: (String, i64, i64, i64), wide: usize }
fn at(v: V, i: usize) -> V { list_at(v, i as i64) }
fn size(v: V) -> usize { len(v).n() as usize }
fn text(v: V) -> String { let j = String::from_utf8(to_json(v)).unwrap(); j.trim_matches('"').to_string() }
fn texts(v: V) -> Vec<String> { (0..size(v)).map(|i| text(at(v, i))).collect() }
fn ask(order: &[Main], input: V) -> Result<V, String> { match attempt(order[0], input, b"null", 3_000_000) { v if order[0].at.load(std::sync::atomic::Ordering::Relaxed) > 0 => Err("a wrong guess".into()), Ok(v) => Ok(v), Err(e) => { let n = order[0].at.load(std::sync::atomic::Ordering::Relaxed); if n > 0 { Err(format!("a wrong guess {n}")) } else { Err(format!("{e:?}")) } } } }
/// A map, one key at a time.
fn map(all: &[(&str, V)]) -> V { let m = map_new(16); for (k, v) in all { map_set(m, from_str(k), *v) } V::Map(m) }
fn go() { unsafe {
    let a: Vec<String> = std::env::args().collect(); let hands: usize = a[4].parse().unwrap(); let keep = a.len() > 5; let order = prog::PROGRAM.order().unwrap();
    // the weights, once, outside of what a run may use
    let raw = std::fs::read(format!("{}/weights.bin", a[1])).unwrap(); let mut w: HashMap<String, V> = HashMap::new(); let mut n = 0;
    for l in std::fs::read_to_string(format!("{}/weights.txt", a[1])).unwrap().lines() { let f: Vec<&str> = l.split(' ').collect(); let (s, k): (usize, usize) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        w.insert(f[0].into(), kept(k, |i| i32::from_le_bytes(raw[(s + i) * 4..(s + i) * 4 + 4].try_into().unwrap()) as i64)); n += k }
    drop(raw);
    let wires = ask(&order, map(&[("do", from_str("wiring"))])).unwrap();
    let steps: Vec<Step> = (0..size(wires)).map(|i| { let s = at(wires, i); let l = at(s, 5); Step { op: text(at(s, 0)), out: text(at(s, 1)), xs: texts(at(s, 2)), ws: texts(at(s, 3)), p: { let p = at(s, 4); kept(size(p), |i| at(p, i).n()) }, len: (text(at(l, 0)), at(l, 1).n(), at(l, 2).n(), at(l, 3).n()), wide: at(s, 6).n() as usize } }).collect();
    let mut last: HashMap<&str, usize> = HashMap::new(); for (i, s) in steps.iter().enumerate() { for x in &s.xs { last.insert(x, i); } last.entry(&s.out).or_insert(i); }
    let mut lines: Vec<(String, String, Vec<i64>, Vec<i64>)> = std::fs::read_to_string(&a[2]).unwrap().lines().map(|l| { let (said, song) = l.split_once(" / ").unwrap_or((l, "")); let mut f = said.split(' '); (f.next().unwrap().into(), f.next().unwrap().into(), f.map(|x| x.parse().unwrap()).collect(), song.split_whitespace().map(|x| x.parse().unwrap()).collect()) }).collect();
    lines.sort_by_key(|l| std::cmp::Reverse(l.2.len()));
    for l in &lines { let _ = std::fs::remove_file(format!("{}/{}.busy", a[3], l.0)); } // left by a run that was stopped
    for h in 0..hands { if hands == 1 || fork() == 0 {
        for l in &lines {
            let to = format!("{}/{}.pcm", a[3], l.0); if std::path::Path::new(&to).exists() { continue }
            if std::fs::OpenOptions::new().write(true).create_new(true).open(format!("{}/{}.busy", a[3], l.0)).is_err() { continue } // another hand has it
            let clock = std::time::Instant::now(); let sound = line(&order, &steps, &last, &w, l, if keep { Some(&a[3]) } else { None });
            std::fs::write(&to, &sound).unwrap(); println!("{} {:.1} s of sound in {:.0} s", l.0, sound.len() as f64 / 192000.0, clock.elapsed().as_secs_f64());
        }
        if hands > 1 { std::process::exit(0) } } }
    if hands > 1 { for _ in 0..hands { let mut s = 0; wait(&mut s); assert_eq!(s, 0, "a hand stopped") } }
} }
unsafe fn line(order: &[Main], steps: &[Step], last: &HashMap<&str, usize>, w: &HashMap<String, V>, l: &(String, String, Vec<i64>, Vec<i64>), keep: Option<&String>) -> Vec<u8> { unsafe {
    let mut t: HashMap<String, Tensor> = HashMap::new(); let sounds = l.2.len(); let voice = w[&format!("voice.{}", l.1)]; let row = (sounds - 2) * 256; // a voice has a style for every length, the two ends not counted
    t.insert("said".into(), Tensor { v: kept(sounds, |i| l.2[i]), rows: sounds, wide: 1 });
    t.insert("song".into(), Tensor { v: kept(sounds * 4, |i| l.3.get(i).copied().unwrap_or(0)), rows: sounds, wide: 4 });
    t.insert("who".into(), Tensor { v: kept(128, |i| at(voice, row + i).n()), rows: 1, wide: 128 }); t.insert("how".into(), Tensor { v: kept(128, |i| at(voice, row + 128 + i).n()), rows: 1, wide: 128 });
    let mut frames = 0i64; let mut spent: HashMap<&str, f64> = HashMap::new();
    for (i, s) in steps.iter().enumerate() {
        let clock = std::time::Instant::now(); let of = match s.len.0.as_str() { "T" => sounds as i64, "F" => frames, _ => 1 }; let rows = ((of * s.len.1 + s.len.2 + s.len.3 - 1) / s.len.3) as usize; let wide = s.wide;
        let out = Tensor { v: kept(rows * wide, |_| 0), rows, wide }; t.insert(s.out.clone(), out);
        let xs: Vec<Tensor> = s.xs.iter().map(|x| match x.strip_prefix("long.") { None => *t.get(x).unwrap_or_else(|| panic!("{}: no {x}", s.out)), Some(f) => { let f: Vec<&str> = f.split('.').collect(); let of = match f[0] { "T" => sounds as i64, "F" => frames, _ => 1 }; let n = of * f[1].parse::<i64>().unwrap() + f[2].parse::<i64>().unwrap(); Tensor { v: kept(1, |_| n), rows: 1, wide: 1 } } }).collect();
        let grain = match s.op.as_str() { "conv" | "spread" => 4, "attend" => 64, "mean" | "width" => 1, _ => wide }; let (mut n, mut cn) = (if s.xs.contains(&s.out) { 1 } else { rows.min(4096) }, wide); let mut from = 0;
        while from < rows { let m = n.min(rows - from); let mut c = 0; let mut again = false;
            while c < wide { let k = cn.min(wide - c); reset();
                let input = map(&[("do", from_str(&s.op)), ("x", list(&xs.iter().map(|x| x.v).collect::<Vec<_>>())), ("w", list(&s.ws.iter().map(|x| *w.get(x).unwrap_or_else(|| panic!("{}: no weight {x}", s.out))).collect::<Vec<_>>())), ("p", s.p),
                    ("size", list(&xs.iter().map(|x| V::Num(x.wide as i64)).collect::<Vec<_>>())), ("rows", V::Num(xs[0..].first().map_or(1, |x| x.rows) as i64)), ("from", V::Num(from as i64)), ("n", V::Num(m as i64)), ("c", V::Num(c as i64)), ("cn", V::Num(k as i64))]);
                match ask(order, input) {
                    Ok(v) => { assert_eq!(size(v), m * k, "{} gave a wrong number of numbers", s.out); for r in 0..m { for q in 0..k { set(out.v, (from + r) * wide + c + q, at(v, r * k + q)) } } c += k }
                    Err(e) if e != "None" => panic!("{}: {e}", s.out),
                    Err(_) if m > 1 => { n = (m + 1) / 2; again = true; break }
                    Err(_) if cn > grain => { cn = (cn / 2 + grain - 1) / grain * grain; c = 0 }
                    Err(e) => panic!("{} stopped at {from}, {c}: {e}", s.out),
                }
            }
            if !again { from += m }
        }
        *spent.entry(s.op.as_str()).or_default() += clock.elapsed().as_secs_f64();
        if s.op == "total" { frames = at(out.v, 0).n() }
        if let Some(d) = keep { std::fs::write(format!("{d}/{}.{}.i64", l.0, s.out), (0..rows * wide).flat_map(|i| at(out.v, i).n().to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
        for (x, &z) in last { if z == i && *x != "sound" { if let Some(g) = t.remove(*x) { free_kept(g.v, g.rows * g.wide) } } }
    }
    if keep.is_some() { let mut s: Vec<_> = spent.into_iter().collect(); s.sort_by(|a, b| b.1.total_cmp(&a.1)); println!("{:?}", s.iter().map(|x| format!("{} {:.1}", x.0, x.1)).collect::<Vec<_>>()); }
    let s = t["sound"]; (0..s.rows).flat_map(|i| at(s.v, i).n().to_le_bytes()).collect()
} }
