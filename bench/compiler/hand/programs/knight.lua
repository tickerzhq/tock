local JUMPS = { { 1, 2 }, { 2, 1 }, { -1, 2 }, { -2, 1 }, { 1, -2 }, { 2, -1 }, { -1, -2 }, { -2, -1 } }
local WALL, MUD = ("#"):byte(), ("~"):byte()

return function(x)
  local rows = x.rows
  local from_r, from_c = x.from[1] + 1, x.from[2] + 1
  local to_r, to_c = x.to[1] + 1, x.to[2] + 1
  if from_r == to_r and from_c == to_c then return 0 end
  local h, w = #rows, #rows[1]
  local seen = {}
  for r = 1, h do seen[r] = {} end
  seen[from_r][from_c] = true
  local queue = { { from_r, from_c, 0, false } }
  local head, size = 1, 1
  while head <= size do
    local s = queue[head]
    local r, c, moves = s[1], s[2], s[3]
    head = head + 1
    if s[4] then
      size = size + 1
      queue[size] = { r, c, moves + 1, false }
    else
      for i = 1, 8 do
        local y, z = r + JUMPS[i][1], c + JUMPS[i][2]
        if y >= 1 and y <= h and z >= 1 and z <= w and not seen[y][z] then
          local cell = rows[y]:byte(z)
          if cell ~= WALL then
            if y == to_r and z == to_c then return moves + 1 end
            seen[y][z] = true
            size = size + 1
            queue[size] = { y, z, moves + 1, cell == MUD }
          end
        end
      end
    end
  end
  return -1
end
