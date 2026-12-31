#[derive(Deserialize, Clone)]
pub struct Bid {
    who: String,
    amount: i64,
}

#[derive(Deserialize, Clone)]
pub struct In {
    reserve: i64,
    bids: Vec<Bid>,
}

#[derive(Serialize)]
pub struct Sale<'a> {
    winner: &'a str,
    pays: i64,
}

pub fn solve(x: &In) -> Option<Sale<'_>> {
    let mut last: HashMap<&str, usize> = HashMap::new();
    for (i, bid) in x.bids.iter().enumerate() {
        last.insert(&bid.who, i);
    }
    let mut best: Option<&Bid> = None;
    let mut second = x.reserve;
    for (i, bid) in x.bids.iter().enumerate() {
        if bid.amount < x.reserve || last[bid.who.as_str()] != i {
            continue;
        }
        match best {
            None => best = Some(bid),
            Some(b) if bid.amount > b.amount => {
                second = b.amount;
                best = Some(bid);
            }
            Some(_) => second = second.max(bid.amount),
        }
    }
    best.map(|b| Sale { winner: &b.who, pays: second })
}
