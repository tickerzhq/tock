return function(moves)
  local stock, size = {}, 0
  local head = 1
  local held, profit, missed = 0, 0, 0
  for _, m in ipairs(moves) do
    local what, n, price = m[1], m[2], m[3]
    local left = n
    if what == "buy" then
      size = size + 1
      stock[size] = { n, price }
      held = held + n
    elseif what == "sell" then
      if held < n then
        missed = missed + 1
      else
        held = held - n
        while left > 0 do
          local lot = stock[head]
          local take = math.min(left, lot[1])
          profit = profit + take * (price - lot[2])
          lot[1] = lot[1] - take
          left = left - take
          if lot[1] == 0 then head = head + 1 end
        end
      end
    else
      while left > 0 and size >= head do
        local lot = stock[size]
        local take = math.min(left, lot[1])
        profit = profit - take * lot[2]
        lot[1] = lot[1] - take
        left = left - take
        held = held - take
        if lot[1] == 0 then size = size - 1 end
      end
    end
  end
  local rest = {}
  for i = head, size do rest[#rest + 1] = stock[i] end
  return { profit = profit, missed = missed, left = rest }
end
