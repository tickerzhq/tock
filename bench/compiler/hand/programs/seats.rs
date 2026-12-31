#[derive(Deserialize, Clone)]
pub struct In {
    seats: i64,
    votes: HashMap<String, i64>,
    bar: i64,
}

struct Party<'a> {
    name: &'a str,
    votes: i64,
    seats: i64,
}

#[derive(Serialize)]
pub struct Won<'a> {
    name: &'a str,
    seats: i64,
}

pub fn solve(x: &In) -> Vec<Won<'_>> {
    let all: i64 = x.votes.values().sum();
    let mut parties: Vec<Party> = Vec::new();
    for (name, &votes) in &x.votes {
        if votes * 100 >= x.bar * all {
            parties.push(Party { name, votes, seats: 0 });
        }
    }
    if parties.is_empty() {
        return Vec::new();
    }
    parties.sort_by(|a, b| a.name.cmp(b.name));
    for _ in 0..x.seats {
        let mut best = 0;
        for j in 1..parties.len() {
            let (p, b) = (&parties[j], &parties[best]);
            let l = p.votes * (b.seats + 1);
            let r = b.votes * (p.seats + 1);
            if l > r || (l == r && p.votes > b.votes) {
                best = j;
            }
        }
        parties[best].seats += 1;
    }
    let mut out: Vec<Won> = Vec::new();
    for p in &parties {
        if p.seats > 0 {
            out.push(Won { name: p.name, seats: p.seats });
        }
    }
    out.sort_by(|a, b| b.seats.cmp(&a.seats).then_with(|| a.name.cmp(b.name)));
    out
}
