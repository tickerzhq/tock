struct In { let debt: Int, percent: Int, pay: Int, extra: [String: Int] }
struct Plan { var years = 0, interest = 0, last = 0 }

func solve(_ x: In) -> Plan? {
  var extra: [Int: Int] = [:]
  var lastExtra = 0
  for (text, amount) in x.extra {
    let year = Int(text)!
    extra[year] = amount
    lastExtra = max(lastExtra, year)
  }
  var debt = x.debt
  var plan = Plan()
  while debt > 0 {
    let before = debt
    plan.years += 1
    let added = (debt * x.percent * 2 + 100) / 200
    plan.interest += added
    debt += added
    plan.last = min(debt, x.pay + (extra[plan.years] ?? 0))
    debt -= plan.last
    if debt >= before && lastExtra <= plan.years { return nil }
  }
  return plan
}
