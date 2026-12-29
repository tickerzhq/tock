local function search(coins, i, left, n, used, best)
  if best.n and n >= best.n then return end
  if left == 0 then
    best.n = n
    for j = 1, #coins do best[j] = used[j] end
    return
  end
  if i > #coins then return end
  local value, have = coins[i][1], coins[i][2]
  for k = math.min(have, math.floor(left / value)), 0, -1 do
    used[i] = k
    search(coins, i + 1, left - k * value, n + k, used, best)
  end
end

return function(x)
  local coins, used = {}, {}
  for value, have in pairs(x.coins) do
    coins[#coins + 1] = { tonumber(value), have }
    used[#coins] = 0
  end
  table.sort(coins, function(a, b) return a[1] > b[1] end)
  local best = {}
  search(coins, 1, x.pay, 0, used, best)
  if not best.n then return nil end
  local out = {}
  for i = 1, #coins do
    if best[i] > 0 then out[#out + 1] = { coins[i][1], best[i] } end
  end
  return out
end
