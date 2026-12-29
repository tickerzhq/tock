def solve(x)
  reserve = x["reserve"]
  last = {}
  x["bids"].each_with_index { |(who, _), i| last[who] = i }
  winner = nil
  best = 0
  second = reserve
  x["bids"].each_with_index do |(who, amount), i|
    next if amount < reserve || last[who] != i
    if winner.nil?
      winner = who
      best = amount
    elsif amount > best
      second = best
      winner = who
      best = amount
    elsif amount > second
      second = amount
    end
  end
  winner && { "winner" => winner, "pays" => second }
end
