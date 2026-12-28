pub type In = Vec<i64>;

pub fn solve(balls: &In) -> Vec<i64> {
    let mut totals = Vec::new();
    let mut i = 0;
    let mut total = 0;
    for _ in 0..10 {
        let strike = i < balls.len() && balls[i] == 10;
        let spare = !strike && i + 1 < balls.len() && balls[i] + balls[i + 1] == 10;
        let n = if strike || spare { 3 } else { 2 };
        if i + n > balls.len() {
            break;
        }
        for b in &balls[i..i + n] {
            total += b;
        }
        totals.push(total);
        i += if strike { 1 } else { 2 };
    }
    totals
}
