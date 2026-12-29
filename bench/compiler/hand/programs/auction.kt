class Bid(val who: String, val amount: Long)
class In(val reserve: Long, val bids: List<Bid>)
class Sale(val winner: String, val pays: Long)

fun solve(x: In): Sale? {
  val last = HashMap<String, Int>()
  for ((i, bid) in x.bids.withIndex()) last[bid.who] = i
  var best: Bid? = null
  var second = x.reserve
  for ((i, bid) in x.bids.withIndex()) {
    if (bid.amount < x.reserve || last[bid.who] != i) continue
    if (best == null) {
      best = bid
    } else if (bid.amount > best.amount) {
      second = best.amount
      best = bid
    } else {
      second = maxOf(second, bid.amount)
    }
  }
  return best?.let { Sale(it.who, second) }
}
