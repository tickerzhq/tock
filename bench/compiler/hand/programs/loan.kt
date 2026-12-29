class In(val debt: Long, val percent: Long, val pay: Long, val extra: Map<String, Long>)
class Plan(val years: Long, val interest: Long, val last: Long)

fun solve(x: In): Plan? {
  val extra = HashMap<Long, Long>()
  var lastExtra = 0L
  for ((text, amount) in x.extra) {
    val year = text.toLong()
    extra[year] = amount
    lastExtra = maxOf(lastExtra, year)
  }
  var debt = x.debt
  var years = 0L
  var interest = 0L
  var last = 0L
  while (debt > 0) {
    val before = debt
    years++
    val added = (debt * x.percent * 2 + 100) / 200
    interest += added
    debt += added
    last = minOf(debt, x.pay + (extra[years] ?: 0))
    debt -= last
    if (debt >= before && lastExtra <= years) return null
  }
  return Plan(years, interest, last)
}
