data class Cell(val r: Long, val c: Long)
class In(val rows: List<String>, val start: Cell, val goal: Cell)
class Spot(val r: Int, val c: Int, val moves: Int, val wait: Boolean)

val JUMPS = arrayOf(intArrayOf(1, 2), intArrayOf(2, 1), intArrayOf(-1, 2), intArrayOf(-2, 1), intArrayOf(1, -2), intArrayOf(2, -1), intArrayOf(-1, -2), intArrayOf(-2, -1))

fun solve(x: In): Long {
  if (x.start == x.goal) return 0
  val startR = x.start.r.toInt()
  val startC = x.start.c.toInt()
  val goalR = x.goal.r.toInt()
  val goalC = x.goal.c.toInt()
  val h = x.rows.size
  val w = x.rows[0].length
  val seen = Array(h) { BooleanArray(w) }
  seen[startR][startC] = true
  val queue = arrayListOf(Spot(startR, startC, 0, false))
  var head = 0
  while (head < queue.size) {
    val s = queue[head++]
    if (s.wait) {
      queue.add(Spot(s.r, s.c, s.moves + 1, false))
      continue
    }
    for ((dr, dc) in JUMPS) {
      val y = s.r + dr
      val z = s.c + dc
      if (y < 0 || y >= h || z < 0 || z >= w || seen[y][z]) continue
      val cell = x.rows[y][z]
      if (cell == '#') continue
      if (y == goalR && z == goalC) return s.moves + 1L
      seen[y][z] = true
      queue.add(Spot(y, z, s.moves + 1, cell == '~'))
    }
  }
  return -1
}
