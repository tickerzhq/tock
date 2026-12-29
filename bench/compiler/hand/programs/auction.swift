struct Bid { let who: String, amount: Int }
struct In { let reserve: Int, bids: [Bid] }
struct Sale { let winner: String, pays: Int }

func solve(_ x: In) -> Sale? {
  var last: [String: Int] = [:]
  for (i, bid) in x.bids.enumerated() { last[bid.who] = i }
  var best: Bid?
  var second = x.reserve
  for (i, bid) in x.bids.enumerated() {
    if bid.amount < x.reserve || last[bid.who] != i { continue }
    if let b = best {
      if bid.amount > b.amount {
        second = b.amount
        best = bid
      } else {
        second = max(second, bid.amount)
      }
    } else {
      best = bid
    }
  }
  return best.map { Sale(winner: $0.who, pays: second) }
}
