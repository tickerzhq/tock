class Move(val what: String, val n: Long, val price: Long)
class Lot(var n: Long, val price: Long)
class Out(val profit: Long, val missed: Long, val left: List<Lot>)

fun solve(moves: List<Move>): Out {
  val stock = ArrayList<Lot>()
  var head = 0
  var held = 0L
  var profit = 0L
  var missed = 0L
  for (m in moves) {
    var left = m.n
    if (m.what == "buy") {
      stock.add(Lot(m.n, m.price))
      held += m.n
    } else if (m.what == "sell") {
      if (held < m.n) {
        missed++
        continue
      }
      held -= m.n
      while (left > 0) {
        val lot = stock[head]
        val take = minOf(left, lot.n)
        profit += take * (m.price - lot.price)
        lot.n -= take
        left -= take
        if (lot.n == 0L) head++
      }
    } else {
      while (left > 0 && stock.size > head) {
        val lot = stock.last()
        val take = minOf(left, lot.n)
        profit -= take * lot.price
        lot.n -= take
        left -= take
        held -= take
        if (lot.n == 0L) stock.removeAt(stock.size - 1)
      }
    }
  }
  return Out(profit, missed, stock.subList(head, stock.size))
}
