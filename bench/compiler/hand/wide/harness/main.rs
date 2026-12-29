// main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
mod prog {
    use std::collections::HashMap;
    include!("prog.rs");
    use std::fmt::Write;
    use std::str::{FromStr, Lines};

    fn text(l: &mut Lines) -> String {
        l.next().unwrap().to_string()
    }
    fn num<T: FromStr>(l: &mut Lines) -> T {
        l.next().unwrap().parse().ok().unwrap()
    }
    fn list<T>(l: &mut Lines, read: fn(&mut Lines) -> T) -> Vec<T> {
        (0..num(l)).map(|_| read(l)).collect::<Vec<T>>()
    }
    fn map<T>(l: &mut Lines, read: fn(&mut Lines) -> T) -> HashMap<String, T> {
        (0..num::<usize>(l)).map(|_| (text(l), read(l))).collect()
    }
    fn opt<T>(l: &mut Lines, read: fn(&mut Lines) -> T) -> Option<T> {
        (num::<i64>(l) == 1).then(|| read(l))
    }
/*GLUE*/
    pub fn read_all(whole: &str) -> Vec<In> {
        list(&mut whole.lines(), read_in)
    }
}
use std::hint::black_box;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let whole = std::fs::read_to_string(&a[1]).unwrap();
    let (reps, warm): (usize, usize) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let raw = prog::read_all(&whole);
    let mut rows = format!("{}\n", raw.len());
    for x in &raw {
        prog::write_out(&mut rows, &prog::solve(x));
    }
    std::fs::write("rows.txt", rows).unwrap();
    let mut ns = 0;
    for k in 0..reps + warm {
        let xs = prog::read_all(&whole);
        let t = std::time::Instant::now();
        for x in &xs {
            black_box(prog::solve(black_box(x)));
        }
        if k >= warm {
            ns += t.elapsed().as_nanos();
        }
    }
    std::fs::write("ns.txt", format!("{ns}\n")).unwrap();
}
