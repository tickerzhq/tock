local function contains(names, name)
  for i = 1, #names do
    if names[i] == name then return true end
  end
  return false
end

local function pass(times, x, a, b, minutes)
  local at = times[a]
  if not at or (a ~= x.start and contains(x.off, a)) then return false end
  local known = times[b]
  if known and known <= at + minutes then return false end
  times[b] = at + minutes
  return true
end

return function(x)
  local links = x.links
  local times = { [x.start] = 0 }
  local changed = true
  while changed do
    changed = false
    for i = 1, #links do
      local a, b, minutes = links[i][1], links[i][2], links[i][3]
      if pass(times, x, a, b, minutes) then changed = true end
      if pass(times, x, b, a, minutes) then changed = true end
    end
  end
  local missed = {}
  for i = 1, #links do
    for j = 1, 2 do
      local name = links[i][j]
      if not times[name] and not contains(missed, name) then missed[#missed + 1] = name end
    end
  end
  local reached = {}
  for name, at in pairs(times) do reached[#reached + 1] = { name, at } end
  table.sort(reached, function(p, q)
    if p[2] ~= q[2] then return p[2] < q[2] end
    return p[1] < q[1]
  end)
  table.sort(missed)
  return { times = reached, missed = missed }
end
