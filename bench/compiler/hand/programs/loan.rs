#[derive(Deserialize, Clone)]
pub struct In {
    debt: i64,
    percent: i64,
    pay: i64,
    extra: HashMap<String, i64>,
}

#[derive(Serialize)]
pub struct Plan {
    years: i64,
    interest: i64,
    last: i64,
}

pub fn solve(x: &In) -> Option<Plan> {
    let mut extra: HashMap<i64, i64> = HashMap::new();
    let mut last_extra = 0;
    for (text, &amount) in &x.extra {
        let year = text.parse().unwrap();
        extra.insert(year, amount);
        last_extra = last_extra.max(year);
    }
    let mut debt = x.debt;
    let (mut years, mut interest, mut last) = (0, 0, 0);
    while debt > 0 {
        let before = debt;
        years += 1;
        let added = (debt * x.percent * 2 + 100) / 200;
        interest += added;
        debt += added;
        last = debt.min(x.pay + extra.get(&years).copied().unwrap_or(0));
        debt -= last;
        if debt >= before && last_extra <= years {
            return None;
        }
    }
    Some(Plan { years, interest, last })
}
