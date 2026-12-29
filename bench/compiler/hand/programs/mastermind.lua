local function fits(letters, secret, turn)
  local guess = turn.guess
  local exact = 0
  for i = 1, 3 do
    if guess[i] == secret[i] then exact = exact + 1 end
  end
  if exact ~= turn.black then return false end
  local shared = 0
  for j = 1, #letters do
    local c, g, s = letters[j], 0, 0
    for i = 1, 3 do
      if guess[i] == c then g = g + 1 end
      if secret[i] == c then s = s + 1 end
    end
    shared = shared + math.min(g, s)
  end
  return shared - exact == turn.white
end

local function fits_all(letters, secret, guesses)
  for i = 1, #guesses do
    if not fits(letters, secret, guesses[i]) then return false end
  end
  return true
end

return function(x)
  local letters = { x.colors:byte(1, -1) }
  table.sort(letters)
  local guesses = {}
  for i, g in ipairs(x.guesses) do guesses[i] = { guess = { g[1]:byte(1, 3) }, black = g[2], white = g[3] } end
  local left = 0
  local first
  local secret = {}
  for _, a in ipairs(letters) do
    secret[1] = a
    for _, b in ipairs(letters) do
      secret[2] = b
      for _, c in ipairs(letters) do
        secret[3] = c
        if fits_all(letters, secret, guesses) then
          left = left + 1
          first = first or string.char(a, b, c)
        end
      end
    end
  end
  return { left = left, first = first }
end
