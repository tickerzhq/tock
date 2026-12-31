class Link(val a: String, val b: String, val minutes: Long)
class In(val links: List<Link>, val start: String, val off: List<String>)
class Reached(val name: String, val at: Long)
class Out(val times: List<Reached>, val missed: List<String>)

fun pass(times: HashMap<String, Long>, x: In, from: String, to: String, minutes: Long): Boolean {
  val at = times[from] ?: return false
  if (from != x.start && from in x.off) return false
  val known = times[to]
  if (known != null && known <= at + minutes) return false
  times[to] = at + minutes
  return true
}

fun solve(x: In): Out {
  val times = hashMapOf(x.start to 0L)
  var changed = true
  while (changed) {
    changed = false
    for (l in x.links) {
      if (pass(times, x, l.a, l.b, l.minutes)) changed = true
      if (pass(times, x, l.b, l.a, l.minutes)) changed = true
    }
  }
  val missed = ArrayList<String>()
  for (l in x.links) {
    if (l.a !in times && l.a !in missed) missed.add(l.a)
    if (l.b !in times && l.b !in missed) missed.add(l.b)
  }
  val reached = ArrayList<Reached>(times.size)
  for ((name, at) in times) reached.add(Reached(name, at))
  reached.sortWith { p, q -> if (p.at != q.at) p.at.compareTo(q.at) else p.name.compareTo(q.name) }
  missed.sort()
  return Out(reached, missed)
}
