local function find(inside, car)
  for i = 1, #inside do
    if inside[i].car == car then return i end
  end
end

return function(x)
  local places = x.places
  local inside = {}
  local earned, refused = 0, 0
  for _, e in ipairs(x.events) do
    local at, what, car = e[1], e[2], e[3]
    local i = find(inside, car)
    if what == "in" then
      if i or #inside >= places then
        refused = refused + 1
      else
        inside[#inside + 1] = { car = car, since = at }
      end
    elseif i then
      local stay = at - inside[i].since
      if stay > 15 then earned = earned + math.min(12, 2 * math.floor((stay + 59) / 60)) end
      table.remove(inside, i)
    end
  end
  local cars = {}
  for i = 1, #inside do cars[i] = inside[i].car end
  return { earned = earned, refused = refused, inside = cars }
end
