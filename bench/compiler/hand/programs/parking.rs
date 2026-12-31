#[derive(Deserialize, Clone)]
pub struct Event {
    at: i64,
    what: String,
    car: String,
}

#[derive(Deserialize, Clone)]
pub struct In {
    places: usize,
    events: Vec<Event>,
}

#[derive(Serialize)]
pub struct Out<'a> {
    earned: i64,
    refused: i64,
    inside: Vec<&'a str>,
}

pub fn solve(x: &In) -> Out<'_> {
    let mut inside: Vec<(&str, i64)> = Vec::new();
    let mut earned = 0;
    let mut refused = 0;
    for e in &x.events {
        let i = inside.iter().position(|(car, _)| *car == e.car);
        if e.what == "in" {
            if i.is_some() || inside.len() >= x.places {
                refused += 1;
            } else {
                inside.push((&e.car, e.at));
            }
        } else if let Some(i) = i {
            let stay = e.at - inside[i].1;
            if stay > 15 {
                earned += 12.min(2 * ((stay + 59) / 60));
            }
            inside.remove(i);
        }
    }
    Out { earned, refused, inside: inside.into_iter().map(|(car, _)| car).collect() }
}
