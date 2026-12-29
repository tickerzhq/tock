import std/[algorithm, options, tables]

type
  Cost = object
    by: string
    amount: int
    shared: Option[seq[string]]
  In = object
    people: seq[string]
    costs: seq[Cost]
  Payment = object
    payer, payee: string
    cents: int

func share(balance: var Table[string, int], cost: Cost, names: seq[string]) =
  let each = cost.amount div names.len
  let extra = cost.amount mod names.len
  balance[cost.by] += cost.amount
  for i, name in names: balance[name] -= each + ord(i < extra)

func solve(x: In): seq[Payment] =
  var balance: Table[string, int]
  for name in x.people: balance[name] = 0
  for cost in x.costs:
    balance.share(cost, if cost.shared.isSome: cost.shared.get else: x.people)
  let names = x.people.sorted
  while true:
    var payer, payee = -1
    var owes, owed = 0
    for i, name in names:
      let b = balance[name]
      if b < owes:
        payer = i
        owes = b
      if b > owed:
        payee = i
        owed = b
    if payer < 0 or payee < 0: return
    let cents = min(-owes, owed)
    balance[names[payer]] = owes + cents
    balance[names[payee]] = owed - cents
    result.add Payment(payer: names[payer], payee: names[payee], cents: cents)
