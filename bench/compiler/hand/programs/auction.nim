import std/[options, tables]

type
  Bid = object
    who: string
    amount: int
  In = object
    reserve: int
    bids: seq[Bid]
  Sale = object
    winner: string
    pays: int

func solve(x: In): Option[Sale] =
  var last: Table[string, int]
  for i, bid in x.bids: last[bid.who] = i
  var best = -1
  var second = x.reserve
  for i, bid in x.bids:
    if bid.amount < x.reserve or last[bid.who] != i: continue
    if best < 0:
      best = i
    elif bid.amount > x.bids[best].amount:
      second = x.bids[best].amount
      best = i
    else:
      second = max(second, bid.amount)
  if best < 0: return none(Sale)
  some(Sale(winner: x.bids[best].who, pays: second))
