fun solve(balls: LongArray): LongArray {
  val totals = LongArray(10)
  var frames = 0
  var i = 0
  var total = 0L
  while (frames < 10) {
    val strike = i < balls.size && balls[i] == 10L
    val spare = !strike && i + 1 < balls.size && balls[i] + balls[i + 1] == 10L
    val n = if (strike || spare) 3 else 2
    if (i + n > balls.size) break
    for (j in i until i + n) total += balls[j]
    totals[frames++] = total
    i += if (strike) 1 else 2
  }
  return totals.copyOf(frames)
}
