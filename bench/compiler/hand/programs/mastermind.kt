class Guess(val letters: String, val black: Long, val white: Long)
class In(val colors: String, val guesses: List<Guess>)
class Out(val left: Long, val first: String?)

fun fits(letters: CharArray, secret: CharArray, turn: Guess): Boolean {
  val guess = turn.letters
  var exact = 0
  for (i in 0..2) if (guess[i] == secret[i]) exact++
  if (exact.toLong() != turn.black) return false
  var shared = 0
  for (c in letters) {
    var g = 0
    var s = 0
    for (i in 0..2) {
      if (guess[i] == c) g++
      if (secret[i] == c) s++
    }
    shared += minOf(g, s)
  }
  return (shared - exact).toLong() == turn.white
}

fun solve(x: In): Out {
  val letters = x.colors.toCharArray()
  letters.sort()
  var left = 0L
  var first: String? = null
  for (a in letters) {
    for (b in letters) {
      for (c in letters) {
        val secret = charArrayOf(a, b, c)
        if (!x.guesses.all { fits(letters, secret, it) }) continue
        left++
        if (first == null) first = String(secret)
      }
    }
  }
  return Out(left, first)
}
