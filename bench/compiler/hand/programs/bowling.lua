return function(balls)
  local size = #balls
  local totals = {}
  local i, total = 1, 0
  for frame = 1, 10 do
    local strike = i <= size and balls[i] == 10
    local spare = not strike and i + 1 <= size and balls[i] + balls[i + 1] == 10
    local n = (strike or spare) and 3 or 2
    if i + n - 1 > size then break end
    for j = i, i + n - 1 do total = total + balls[j] end
    totals[frame] = total
    i = i + (strike and 1 or 2)
  end
  return totals
end
