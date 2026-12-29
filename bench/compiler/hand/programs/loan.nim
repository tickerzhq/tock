import std/[options, strutils, tables]

type
  In = object
    debt, percent, pay: int
    extra: Table[string, int]
  Plan = object
    years, interest, last: int

func solve(x: In): Option[Plan] =
  var extra: Table[int, int]
  var lastExtra = 0
  for text, amount in x.extra:
    let year = parseInt(text)
    extra[year] = amount
    lastExtra = max(lastExtra, year)
  var debt = x.debt
  var plan: Plan
  while debt > 0:
    let before = debt
    inc plan.years
    let added = (debt * x.percent * 2 + 100) div 200
    plan.interest += added
    debt += added
    plan.last = min(debt, x.pay + extra.getOrDefault(plan.years))
    debt -= plan.last
    if debt >= before and lastExtra <= plan.years: return none(Plan)
  some(plan)
