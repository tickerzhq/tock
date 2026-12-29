#[derive(Deserialize, Clone)]
pub struct In {
    coins: HashMap<String, i64>,
    pay: i64,
}

struct Coin {
    value: i64,
    have: i64,
}

struct Best {
    n: i64,
    counts: Vec<i64>,
}

#[derive(Serialize)]
pub struct Used {
    value: i64,
    count: i64,
}

fn search(coins: &[Coin], i: usize, left: i64, n: i64, used: &mut Vec<i64>, best: &mut Best) {
    if best.n >= 0 && n >= best.n {
        return;
    }
    if left == 0 {
        best.n = n;
        best.counts = used.clone();
        return;
    }
    if i == coins.len() {
        return;
    }
    let Coin { value, have } = coins[i];
    for k in (0..=have.min(left / value)).rev() {
        used[i] = k;
        search(coins, i + 1, left - k * value, n + k, used, best);
    }
}

pub fn solve(x: &In) -> Option<Vec<Used>> {
    let mut coins: Vec<Coin> = Vec::new();
    for (value, &have) in &x.coins {
        coins.push(Coin { value: value.parse().unwrap(), have });
    }
    coins.sort_by(|a, b| b.value.cmp(&a.value));
    let mut best = Best { n: -1, counts: Vec::new() };
    search(&coins, 0, x.pay, 0, &mut vec![0; coins.len()], &mut best);
    if best.n < 0 {
        return None;
    }
    let mut out = Vec::new();
    for (coin, &count) in coins.iter().zip(&best.counts) {
        if count > 0 {
            out.push(Used { value: coin.value, count });
        }
    }
    Some(out)
}
