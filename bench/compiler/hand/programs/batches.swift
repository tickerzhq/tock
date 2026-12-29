struct Move { let what: String, n: Int, price: Int }
typealias In = [Move]
struct Lot { var n: Int, price: Int }
struct Out { let profit: Int, missed: Int, left: ArraySlice<Lot> }

func solve(_ moves: In) -> Out {
  var stock: [Lot] = []
  var head = 0
  var held = 0
  var profit = 0
  var missed = 0
  for m in moves {
    var left = m.n
    if m.what == "buy" {
      stock.append(Lot(n: m.n, price: m.price))
      held += m.n
    } else if m.what == "sell" {
      if held < m.n {
        missed += 1
        continue
      }
      held -= m.n
      while left > 0 {
        let take = min(left, stock[head].n)
        profit += take * (m.price - stock[head].price)
        stock[head].n -= take
        left -= take
        if stock[head].n == 0 { head += 1 }
      }
    } else {
      while left > 0 && stock.count > head {
        let end = stock.count - 1
        let take = min(left, stock[end].n)
        profit -= take * stock[end].price
        stock[end].n -= take
        left -= take
        held -= take
        if stock[end].n == 0 { stock.removeLast() }
      }
    }
  }
  return Out(profit: profit, missed: missed, left: stock[head...])
}
