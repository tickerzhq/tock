#[derive(Deserialize, Clone)]
pub struct Move {
    what: String,
    n: i64,
    price: i64,
}

pub type In = Vec<Move>;

#[derive(Serialize, Clone)]
pub struct Lot {
    n: i64,
    price: i64,
}

#[derive(Serialize)]
pub struct Out {
    profit: i64,
    missed: i64,
    left: Vec<Lot>,
}

pub fn solve(moves: &In) -> Out {
    let mut stock: Vec<Lot> = Vec::new();
    let (mut head, mut held, mut profit, mut missed) = (0, 0, 0, 0);
    for m in moves {
        let mut left = m.n;
        if m.what == "buy" {
            stock.push(Lot { n: m.n, price: m.price });
            held += m.n;
        } else if m.what == "sell" {
            if held < m.n {
                missed += 1;
                continue;
            }
            held -= m.n;
            while left > 0 {
                let lot = &mut stock[head];
                let take = left.min(lot.n);
                profit += take * (m.price - lot.price);
                lot.n -= take;
                left -= take;
                if lot.n == 0 {
                    head += 1;
                }
            }
        } else {
            while left > 0 && stock.len() > head {
                let end = stock.len() - 1;
                let lot = &mut stock[end];
                let take = left.min(lot.n);
                profit -= take * lot.price;
                lot.n -= take;
                left -= take;
                held -= take;
                if lot.n == 0 {
                    stock.pop();
                }
            }
        }
    }
    Out { profit, missed, left: stock[head..].to_vec() }
}
