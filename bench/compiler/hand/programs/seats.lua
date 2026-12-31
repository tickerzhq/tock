return function(x)
  local all = 0
  for _, n in pairs(x.votes) do all = all + n end
  local parties = {}
  for name, n in pairs(x.votes) do
    if n * 100 >= x.bar * all then parties[#parties + 1] = { name = name, votes = n, seats = 0 } end
  end
  if #parties == 0 then return {} end
  table.sort(parties, function(a, b) return a.name < b.name end)
  for _ = 1, x.seats do
    local best = parties[1]
    for j = 2, #parties do
      local p = parties[j]
      local l, r = p.votes * (best.seats + 1), best.votes * (p.seats + 1)
      if l > r or (l == r and p.votes > best.votes) then best = p end
    end
    best.seats = best.seats + 1
  end
  local won = {}
  for _, p in ipairs(parties) do
    if p.seats > 0 then won[#won + 1] = { p.name, p.seats } end
  end
  table.sort(won, function(a, b)
    if a[2] ~= b[2] then return a[2] > b[2] end
    return a[1] < b[1]
  end)
  return won
end
