struct Cell: Equatable { let r: Int, c: Int }
struct In { let rows: [String], start: Cell, goal: Cell }

let jumps = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)]

func solve(_ x: In) -> Int {
  if x.start == x.goal { return 0 }
  let rows = x.rows.map { Array($0.utf8) }
  let h = rows.count
  let w = rows[0].count
  var seen = [[Bool]](repeating: [Bool](repeating: false, count: w), count: h)
  seen[x.start.r][x.start.c] = true
  var queue = [(r: x.start.r, c: x.start.c, moves: 0, wait: false)]
  var head = 0
  while head < queue.count {
    let s = queue[head]
    head += 1
    if s.wait {
      queue.append((s.r, s.c, s.moves + 1, false))
      continue
    }
    for (dr, dc) in jumps {
      let y = s.r + dr
      let z = s.c + dc
      if y < 0 || y >= h || z < 0 || z >= w || seen[y][z] { continue }
      let cell = rows[y][z]
      if cell == UInt8(ascii: "#") { continue }
      if y == x.goal.r && z == x.goal.c { return s.moves + 1 }
      seen[y][z] = true
      queue.append((y, z, s.moves + 1, cell == UInt8(ascii: "~")))
    }
  }
  return -1
}
