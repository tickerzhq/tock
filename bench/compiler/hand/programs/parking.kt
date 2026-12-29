class Event(val at: Long, val what: String, val car: String)
class In(val places: Long, val events: List<Event>)
class Out(val earned: Long, val refused: Long, val inside: List<String>)
class Parked(val car: String, val since: Long)

fun solve(x: In): Out {
  val inside = ArrayList<Parked>()
  var earned = 0L
  var refused = 0L
  for (e in x.events) {
    val i = inside.indexOfFirst { it.car == e.car }
    if (e.what == "in") {
      if (i >= 0 || inside.size >= x.places) refused++ else inside.add(Parked(e.car, e.at))
    } else if (i >= 0) {
      val stay = e.at - inside[i].since
      if (stay > 15) earned += minOf(12L, 2 * ((stay + 59) / 60))
      inside.removeAt(i)
    }
  }
  return Out(earned, refused, inside.map { it.car })
}
