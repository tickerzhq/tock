#[derive(Deserialize, Clone)]
pub struct Patient {
    name: String,
    arrives: i64,
    urgency: i64,
    needs: i64,
}

pub type In = Vec<Patient>;

#[derive(Serialize)]
pub struct Visit<'a> {
    name: &'a str,
    at: i64,
}

pub fn solve(patients: &In) -> Vec<Visit<'_>> {
    let mut seen = vec![false; patients.len()];
    let mut visits = Vec::new();
    let mut now = 0;
    while visits.len() < patients.len() {
        let mut pick: Option<usize> = None;
        let mut top = 0;
        let mut next: Option<i64> = None;
        for (i, p) in patients.iter().enumerate() {
            if seen[i] {
                continue;
            }
            if p.arrives > now {
                if next.is_none_or(|n| p.arrives < n) {
                    next = Some(p.arrives);
                }
                continue;
            }
            let level = p.urgency + (now - p.arrives) / 10;
            if pick.is_none_or(|b| level > top || (level == top && p.arrives < patients[b].arrives)) {
                pick = Some(i);
                top = level;
            }
        }
        let Some(i) = pick else {
            now = next.unwrap();
            continue;
        };
        seen[i] = true;
        visits.push(Visit { name: &patients[i].name, at: now });
        now += patients[i].needs;
    }
    visits
}
