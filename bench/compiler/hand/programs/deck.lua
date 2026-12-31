return function(x)
  local cards = {}
  for i = 1, #x.cards do cards[i] = x.cards[i] end
  for _, step in ipairs(x["do"]) do
    local size = #cards
    local out = {}
    if step:sub(1, 4) == "cut " then
      local n = tonumber(step:sub(5))
      local at = n < 0 and size + n or n
      for i = at + 1, size do out[#out + 1] = cards[i] end
      for i = 1, at do out[#out + 1] = cards[i] end
      cards = out
    elseif step:sub(1, 5) == "deal " then
      local n = tonumber(step:sub(6))
      for pile = 1, math.min(n, size) do
        for i = pile + math.floor((size - pile) / n) * n, 1, -n do out[#out + 1] = cards[i] end
      end
      cards = out
    elseif step == "flip" then
      for i = 1, math.floor(size / 2) do
        cards[i], cards[size + 1 - i] = cards[size + 1 - i], cards[i]
      end
    elseif step == "burn" then
      table.remove(cards, 1)
    else
      local half = math.floor((size + 1) / 2)
      for i = 1, half do
        out[#out + 1] = cards[i]
        if half + i <= size then out[#out + 1] = cards[half + i] end
      end
      cards = out
    end
  end
  return cards
end
