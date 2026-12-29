def solve(balls)
  totals = []
  i = 0
  total = 0
  10.times do
    strike = i < balls.size && balls[i] == 10
    spare = !strike && i + 1 < balls.size && balls[i] + balls[i + 1] == 10
    n = strike || spare ? 3 : 2
    break if i + n > balls.size
    total += balls[i, n].sum
    totals << total
    i += strike ? 1 : 2
  end
  totals
end
