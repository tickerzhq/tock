class In(val coins: Map<String, Long>, val pay: Long)
class Coin(val value: Long, val have: Long)
class Best(var n: Long = -1, var counts: LongArray = LongArray(0))
class Used(val value: Long, val count: Long)

fun search(coins: List<Coin>, i: Int, left: Long, n: Long, used: LongArray, best: Best) {
  if (best.n >= 0 && n >= best.n) return
  if (left == 0L) {
    best.n = n
    best.counts = used.copyOf()
    return
  }
  if (i == coins.size) return
  val coin = coins[i]
  for (k in minOf(coin.have, left / coin.value) downTo 0) {
    used[i] = k
    search(coins, i + 1, left - k * coin.value, n + k, used, best)
  }
}

fun solve(x: In): List<Used>? {
  val coins = ArrayList<Coin>()
  for ((value, have) in x.coins) coins.add(Coin(value.toLong(), have))
  coins.sortByDescending { it.value }
  val best = Best()
  search(coins, 0, x.pay, 0, LongArray(coins.size), best)
  if (best.n < 0) return null
  val out = ArrayList<Used>()
  for (i in coins.indices) if (best.counts[i] > 0) out.add(Used(coins[i].value, best.counts[i]))
  return out
}
