return function(x)
  local reserve, bids = x.reserve, x.bids
  local last = {}
  for i = 1, #bids do last[bids[i][1]] = i end
  local winner
  local best, second = 0, reserve
  for i = 1, #bids do
    local who, amount = bids[i][1], bids[i][2]
    if amount >= reserve and last[who] == i then
      if not winner then
        winner, best = who, amount
      elseif amount > best then
        second = best
        winner, best = who, amount
      elseif amount > second then
        second = amount
      end
    end
  end
  return winner and { winner = winner, pays = second }
end
