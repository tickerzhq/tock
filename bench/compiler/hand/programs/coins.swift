struct In { let coins: [String: Int], pay: Int }
struct Coin { let value: Int, have: Int }
struct Best { var n = -1, counts: [Int] = [] }
struct Used { let value: Int, count: Int }

func search(_ coins: [Coin], _ i: Int, _ left: Int, _ n: Int, _ used: inout [Int], _ best: inout Best) {
  if best.n >= 0 && n >= best.n { return }
  if left == 0 {
    best = Best(n: n, counts: used)
    return
  }
  if i == coins.count { return }
  let coin = coins[i]
  for k in stride(from: min(coin.have, left / coin.value), through: 0, by: -1) {
    used[i] = k
    search(coins, i + 1, left - k * coin.value, n + k, &used, &best)
  }
}

func solve(_ x: In) -> [Used]? {
  var coins = x.coins.map { Coin(value: Int($0.key)!, have: $0.value) }
  coins.sort { $0.value > $1.value }
  var used = [Int](repeating: 0, count: coins.count)
  var best = Best()
  search(coins, 0, x.pay, 0, &used, &best)
  if best.n < 0 { return nil }
  var out: [Used] = []
  for (coin, count) in zip(coins, best.counts) where count > 0 { out.append(Used(value: coin.value, count: count)) }
  return out
}
