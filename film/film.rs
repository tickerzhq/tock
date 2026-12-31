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
        let total = h * 48; let mut mix: Vec<f64> = Vec::new(); let mut at = 0; let room = a.len() > 5; let mut past = String::from("[]");
        // a film that talks has its voice beside it, 24,000 whole numbers a second; every piece is given its own part and a few on each side
        let voice: Vec<i16> = a.get(6).map(|f| std::fs::read(f).unwrap().chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect()).unwrap_or_default();
        let heard = |at: usize, n: usize| if voice.is_empty() { String::new() } else { format!(",\"voice\":[{}]", (0..n / 2 + 9).map(|i| (at / 2 + i).checked_sub(3).and_then(|k| voice.get(k)).copied().unwrap_or(0).to_string()).collect::<Vec<_>>().join(",")) };
        let ask = |raw: String| { unsafe { rt::reset() } Program::run(&order, rt::from_json(raw.as_bytes()), raw.as_bytes()).ok().map(|v| String::from_utf8(rt::to_json(v)).unwrap()) };
        let numbers = |text: &str| text.split(',').map(|x| x.parse::<f64>().unwrap()).collect::<Vec<f64>>();
        while at < total { let mut n = tile.min(total - at); // where many things sound at once, a shorter piece
            let text = loop { match ask(format!("{{\"sound\":{at},\"n\":{n}{}}}", heard(at, n))) { Some(t) => break t, None if n > 3 => n = n / 4 * 2, None => panic!("the sound stopped at {at}") } }; let dry = numbers(&text[1..text.len() - 1]);
            if room { // with a room, a third number of every sample is what the room hears; it gives back its echo and its past
                let sent: Vec<String> = dry.chunks(3).map(|c| format!("{}", c[2] as i64)).collect(); let back = ask(format!("{{\"room\":[{}],\"state\":{past}}}", sent.join(","))).expect("the room stopped"); let (wet, next) = back[2..back.len() - 1].split_once("],").unwrap(); past = next.to_string();
                mix.extend(dry.chunks(3).zip(numbers(wet).chunks(2)).flat_map(|(d, w)| [d[0] + w[0], d[1] + w[1]]));
            } else { mix.extend(dry); }
            at += n }
        let top = mix.iter().fold(1f64, |a, x| a.max(x.abs())); eprintln!("loudest {top}"); std::fs::write(&a[4], mix.iter().flat_map(|x| ((x / top * 32000.0) as i16).to_le_bytes()).collect::<Vec<u8>>()).unwrap(); return
    }
    for f in std::fs::read_to_string(&a[4]).unwrap().lines() { let (name, scene) = f.split_once('\t').unwrap(); let mut px = vec![0u8; w * h * 3]; let clock = std::time::Instant::now();
        for y in 0..h { for x in (0..w).step_by(tile) { strip(&order, scene, w, h, x, y, tile.min(w - x), &mut px[y * w * 3..(y + 1) * w * 3]) } }
        if name == "-" { std::io::Write::write_all(&mut std::io::stdout(), &px).unwrap() } else { std::fs::write(name, px).unwrap(); eprintln!("{name} {:.2} s", clock.elapsed().as_secs_f64()) } }
}
