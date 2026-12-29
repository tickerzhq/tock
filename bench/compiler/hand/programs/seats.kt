class In(val seats: Long, val votes: Map<String, Long>, val bar: Long)
class Party(val name: String, val votes: Long, var seats: Long = 0)
class Won(val name: String, val seats: Long)

fun solve(x: In): List<Won> {
  val all = x.votes.values.sum()
  val parties = ArrayList<Party>()
  for ((name, n) in x.votes) if (n * 100 >= x.bar * all) parties.add(Party(name, n))
  val out = ArrayList<Won>()
  if (parties.isEmpty()) return out
  parties.sortBy { it.name }
  for (i in 0 until x.seats) {
    var best = parties[0]
    for (j in 1 until parties.size) {
      val p = parties[j]
      val l = p.votes * (best.seats + 1)
      val r = best.votes * (p.seats + 1)
      if (l > r || (l == r && p.votes > best.votes)) best = p
    }
    best.seats++
  }
  for (p in parties) if (p.seats > 0) out.add(Won(p.name, p.seats))
  out.sortWith { a, b -> if (a.seats != b.seats) b.seats.compareTo(a.seats) else a.name.compareTo(b.name) }
  return out
}
