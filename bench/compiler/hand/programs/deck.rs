#[derive(Deserialize, Clone)]
pub struct In {
    cards: Vec<i64>,
    steps: Vec<String>,
}

pub fn solve(x: &In) -> Vec<i64> {
    let mut cards = x.cards.clone();
    for step in &x.steps {
        let (what, arg) = step.split_once(' ').unwrap_or((step, ""));
        let size = cards.len();
        if what == "cut" {
            let n: i64 = arg.parse().unwrap();
            let at = if n < 0 { size as i64 + n } else { n } as usize;
            cards = [&cards[at..], &cards[..at]].concat();
        } else if what == "deal" {
            let n: usize = arg.parse().unwrap();
            let mut out = Vec::new();
            for pile in 0..n.min(size) {
                let mut i = pile + (size - 1 - pile) / n * n;
                loop {
                    out.push(cards[i]);
                    if i < n {
                        break;
                    }
                    i -= n;
                }
            }
            cards = out;
        } else if what == "flip" {
            cards.reverse();
        } else if what == "burn" {
            if size > 0 {
                cards.remove(0);
            }
        } else {
            let half = (size + 1) / 2;
            let mut out = Vec::new();
            for i in 0..half {
                out.push(cards[i]);
                if half + i < size {
                    out.push(cards[half + i]);
                }
            }
            cards = out;
        }
    }
    cards
}
