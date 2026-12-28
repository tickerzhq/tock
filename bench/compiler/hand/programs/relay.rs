#[derive(Deserialize, Clone)]
pub struct Link {
    a: String,
    b: String,
    minutes: i64,
}

#[derive(Deserialize, Clone)]
pub struct In {
    links: Vec<Link>,
    start: String,
    off: Vec<String>,
}

#[derive(Serialize)]
pub struct Reached<'a> {
    name: &'a str,
    at: i64,
}

#[derive(Serialize)]
pub struct Out<'a> {
    times: Vec<Reached<'a>>,
    missed: Vec<&'a str>,
}

fn pass<'a>(times: &mut HashMap<&'a str, i64>, x: &In, from: &str, to: &'a str, minutes: i64) -> bool {
    let Some(&at) = times.get(from) else { return false };
    if from != x.start && x.off.iter().any(|o| o == from) {
        return false;
    }
    if times.get(to).is_some_and(|&known| known <= at + minutes) {
        return false;
    }
    times.insert(to, at + minutes);
    true
}

pub fn solve(x: &In) -> Out<'_> {
    let mut times: HashMap<&str, i64> = HashMap::new();
    times.insert(&x.start, 0);
    let mut changed = true;
    while changed {
        changed = false;
        for l in &x.links {
            if pass(&mut times, x, &l.a, &l.b, l.minutes) {
                changed = true;
            }
            if pass(&mut times, x, &l.b, &l.a, l.minutes) {
                changed = true;
            }
        }
    }
    let mut missed: Vec<&str> = Vec::new();
    for l in &x.links {
        for name in [l.a.as_str(), l.b.as_str()] {
            if !times.contains_key(name) && !missed.contains(&name) {
                missed.push(name);
            }
        }
    }
    let mut times: Vec<Reached> = times.into_iter().map(|(name, at)| Reached { name, at }).collect();
    times.sort_by(|p, q| p.at.cmp(&q.at).then_with(|| p.name.cmp(q.name)));
    missed.sort();
    Out { times, missed }
}
