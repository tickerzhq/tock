class In(val cards: LongArray, val steps: List<String>)

fun solve(x: In): LongArray {
  var cards = x.cards.copyOf()
  for (step in x.steps) {
    val size = cards.size
    if (step.startsWith("cut ")) {
      val n = step.substring(4).toInt()
      val at = if (n < 0) size + n else n
      cards = cards.copyOfRange(at, size) + cards.copyOfRange(0, at)
    } else if (step.startsWith("deal ")) {
      val n = step.substring(5).toInt()
      val out = LongArray(size)
      var k = 0
      for (pile in 0 until minOf(n, size)) {
        for (i in pile + (size - 1 - pile) / n * n downTo 0 step n) out[k++] = cards[i]
      }
      cards = out
    } else if (step == "flip") {
      cards.reverse()
    } else if (step == "burn") {
      if (size > 0) cards = cards.copyOfRange(1, size)
    } else {
      val half = (size + 1) / 2
      val out = LongArray(size)
      var k = 0
      for (i in 0 until half) {
        out[k++] = cards[i]
        if (half + i < size) out[k++] = cards[half + i]
      }
      cards = out
    }
  }
  return cards
}
