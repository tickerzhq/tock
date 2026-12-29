type
  Cell = object
    r, c: int
  In = object
    rows: seq[string]
    start, goal: Cell
  Spot = object
    r, c, moves: int
    wait: bool

const jumps = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)]

func solve(x: In): int =
  if x.start == x.goal: return 0
  let h = x.rows.len
  let w = x.rows[0].len
  var seen = newSeq[seq[bool]](h)
  for row in seen.mitems: row = newSeq[bool](w)
  seen[x.start.r][x.start.c] = true
  var queue = @[Spot(r: x.start.r, c: x.start.c)]
  var head = 0
  while head < queue.len:
    let s = queue[head]
    inc head
    if s.wait:
      queue.add Spot(r: s.r, c: s.c, moves: s.moves + 1)
      continue
    for (dr, dc) in jumps:
      let y = s.r + dr
      let z = s.c + dc
      if y < 0 or y >= h or z < 0 or z >= w or seen[y][z]: continue
      let cell = x.rows[y][z]
      if cell == '#': continue
      if y == x.goal.r and z == x.goal.c: return s.moves + 1
      seen[y][z] = true
      queue.add Spot(r: y, c: z, moves: s.moves + 1, wait: cell == '~')
  -1
