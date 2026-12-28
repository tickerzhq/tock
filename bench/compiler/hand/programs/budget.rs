#[derive(Deserialize, Clone)]
pub struct Cost {
    by: String,
    amount: i64,
    shared: Option<Vec<String>>,
}

#[derive(Deserialize, Clone)]
pub struct In {
    people: Vec<String>,
    costs: Vec<Cost>,
}

#[derive(Serialize)]
pub struct Payment<'a> {
    payer: &'a str,
    payee: &'a str,
    cents: i64,
}

pub fn solve(x: &In) -> Vec<Payment<'_>> {
    let mut balance: HashMap<&str, i64> = HashMap::new();
    for name in &x.people {
        balance.insert(name, 0);
    }
    for cost in &x.costs {
        let shared = cost.shared.as_ref().unwrap_or(&x.people);
        let each = cost.amount / shared.len() as i64;
        let extra = cost.amount % shared.len() as i64;
        *balance.get_mut(cost.by.as_str()).unwrap() += cost.amount;
        for (i, name) in shared.iter().enumerate() {
            *balance.get_mut(name.as_str()).unwrap() -= each + if (i as i64) < extra { 1 } else { 0 };
        }
    }
    let mut names: Vec<&str> = x.people.iter().map(|n| n.as_str()).collect();
    names.sort();
    let mut payments = Vec::new();
    loop {
        let (mut payer, mut payee) = (None, None);
        let (mut owes, mut owed) = (0, 0);
        for &name in &names {
            let b = balance[name];
            if b < owes {
                payer = Some(name);
                owes = b;
            }
            if b > owed {
                payee = Some(name);
                owed = b;
            }
        }
        let (Some(payer), Some(payee)) = (payer, payee) else { return payments };
        let cents = owed.min(-owes);
        balance.insert(payer, owes + cents);
        balance.insert(payee, owed - cents);
        payments.push(Payment { payer, payee, cents });
    }
}
