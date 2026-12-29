Best = Struct.new(:n, :counts)

def search(coins, i, left, n, used, best)
  return if best.n && n >= best.n
  if left == 0
    best.n = n
    best.counts = used.dup
    return
  end
  return if i == coins.size
  value, have = coins[i]
  k = [have, left / value].min
  while k >= 0
    used[i] = k
    search(coins, i + 1, left - k * value, n + k, used, best)
    k -= 1
  end
end

def solve(x)
  coins = x["coins"].map { |value, have| [value.to_i, have] }
  coins.sort_by! { |value, _| -value }
  best = Best.new
  search(coins, 0, x["pay"], 0, Array.new(coins.size, 0), best)
  return nil if best.n.nil?
  out = []
  coins.each_with_index { |(value, _), i| out << [value, best.counts[i]] if best.counts[i] > 0 }
  out
end
