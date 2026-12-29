JUMPS = [[1, 2], [2, 1], [-1, 2], [-2, 1], [1, -2], [2, -1], [-1, -2], [-2, -1]].freeze

def solve(x)
  rows = x["rows"]
  from_r, from_c = x["from"]
  to_r, to_c = x["to"]
  return 0 if from_r == to_r && from_c == to_c
  h = rows.size
  w = rows[0].size
  seen = Array.new(h) { Array.new(w, false) }
  seen[from_r][from_c] = true
  queue = [[from_r, from_c, 0, false]]
  queue.each do |r, c, moves, wait|
    if wait
      queue << [r, c, moves + 1, false]
      next
    end
    JUMPS.each do |dr, dc|
      y = r + dr
      z = c + dc
      next if y < 0 || y >= h || z < 0 || z >= w || seen[y][z]
      cell = rows[y][z]
      next if cell == "#"
      return moves + 1 if y == to_r && z == to_c
      seen[y][z] = true
      queue << [y, z, moves + 1, cell == "~"]
    end
  end
  -1
end
