struct Cost { let by: String, amount: Int, shared: [String]? }
struct In { let people: [String], costs: [Cost] }
struct Payment { let payer: String, payee: String, cents: Int }

func solve(_ x: In) -> [Payment] {
  var balance: [String: Int] = [:]
  for name in x.people { balance[name] = 0 }
  for cost in x.costs {
    let shared = cost.shared ?? x.people
    let (each, extra) = cost.amount.quotientAndRemainder(dividingBy: shared.count)
    balance[cost.by]! += cost.amount
    for (i, name) in shared.enumerated() { balance[name]! -= each + (i < extra ? 1 : 0) }
  }
  let names = x.people.sorted()
  var payments: [Payment] = []
  while true {
    var payer: String?
    var payee: String?
    var owes = 0
    var owed = 0
    for name in names {
      let b = balance[name]!
      if b < owes {
        payer = name
        owes = b
      }
      if b > owed {
        payee = name
        owed = b
      }
    }
    guard let payer, let payee else { return payments }
    let cents = min(-owes, owed)
    balance[payer] = owes + cents
    balance[payee] = owed - cents
    payments.append(Payment(payer: payer, payee: payee, cents: cents))
  }
}
