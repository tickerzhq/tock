fn main() {
    let n: i64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut i = 0i64;
    while n == 0 {
        i = std::hint::black_box(i.wrapping_add(1));
    }
    println!("{}", n + 1);
}
