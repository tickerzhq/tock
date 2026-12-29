// Runs a compiled tock program for every strip of every row, and writes the colours it gives back. It draws nothing itself.
// The language stops a run at about 3 million steps, so a strip that needs more is asked for again in halves.
#![allow(warnings)]
#[path = "rt.rs"] mod rt;
#[path = "prog.rs"] mod prog;
use rt::Program;
fn main() { std::thread::Builder::new().stack_size(1 << 30).spawn(go).unwrap().join().unwrap() }
fn strip(order: &[rt::Main], scene: &str, w: usize, h: usize, x: usize, y: usize, n: usize, row: &mut [u8]) {
    let raw = format!("{{\"w\":{w},\"h\":{h},\"x\":{x},\"y\":{y},\"n\":{n},{}", &scene[1..]);
    unsafe { rt::reset() }
    match Program::run(order, rt::from_json(raw.as_bytes()), raw.as_bytes()) {
        Ok(v) => { let text = rt::to_json(v); for (i, c) in text[1..text.len() - 1].split(|&b| b == b',').enumerate() { let c = c.iter().fold(0u32, |a, &d| a * 10 + d as u32 - 48); row[(x + i) * 3..(x + i) * 3 + 3].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]) } }
        Err(_) if n > 1 => { strip(order, scene, w, h, x, y, n / 2, row); strip(order, scene, w, h, x + n / 2, y, n - n / 2, row) }
        Err(e) => panic!("stopped at {x},{y}: {e:?}"),
    }
}
fn go() {
    let a: Vec<String> = std::env::args().collect(); let (w, h, tile): (usize, usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let order = prog::PROGRAM.order().unwrap();
    if w == 0 { // the sound: h thousandths of a second of it, in pieces of `tile` samples
        let total = h * 48; let mut mix: Vec<f64> = Vec::new(); let mut at = 0;
        while at < total { let n = tile.min(total - at); let raw = format!("{{\"sound\":{at},\"n\":{n}}}"); unsafe { rt::reset() } let v = Program::run(&order, rt::from_json(raw.as_bytes()), raw.as_bytes()).unwrap_or_else(|e| panic!("the sound stopped at {at}: {e:?}")); let text = String::from_utf8(rt::to_json(v)).unwrap(); mix.extend(text[1..text.len() - 1].split(',').map(|x| x.parse::<f64>().unwrap())); at += n }
        let top = mix.iter().fold(1f64, |a, x| a.max(x.abs())); eprintln!("loudest {top}"); std::fs::write(&a[4], mix.iter().flat_map(|x| ((x / top * 32000.0) as i16).to_le_bytes()).collect::<Vec<u8>>()).unwrap(); return
    }
    for f in std::fs::read_to_string(&a[4]).unwrap().lines() { let (name, scene) = f.split_once('\t').unwrap(); let mut px = vec![0u8; w * h * 3]; let clock = std::time::Instant::now();
        for y in 0..h { for x in (0..w).step_by(tile) { strip(&order, scene, w, h, x, y, tile.min(w - x), &mut px[y * w * 3..(y + 1) * w * 3]) } }
        std::fs::write(name, px).unwrap(); eprintln!("{name} {:.2} s", clock.elapsed().as_secs_f64()); }
}
