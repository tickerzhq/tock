return function(patients)
  local seen = {}
  local visits = {}
  local now = 0
  while #visits < #patients do
    local pick, after
    local top = 0
    for i = 1, #patients do
      if not seen[i] then
        local p = patients[i]
        local arrives = p[2]
        if arrives > now then
          if not after or arrives < after then after = arrives end
        else
          local level = p[3] + math.floor((now - arrives) / 10)
          if not pick or level > top or (level == top and arrives < patients[pick][2]) then
            pick, top = i, level
          end
        end
      end
    end
    if pick then
      seen[pick] = true
      visits[#visits + 1] = { patients[pick][1], now }
      now = now + patients[pick][4]
    else
      now = after
    end
  end
  return visits
end
