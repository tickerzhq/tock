class Patient(val name: String, val arrives: Long, val urgency: Long, val needs: Long)
class Visit(val name: String, val at: Long)

fun solve(patients: List<Patient>): List<Visit> {
  val seen = BooleanArray(patients.size)
  val visits = ArrayList<Visit>()
  var now = 0L
  while (visits.size < patients.size) {
    var pick = -1
    var top = 0L
    var next = -1L
    for (i in patients.indices) {
      if (seen[i]) continue
      val p = patients[i]
      if (p.arrives > now) {
        if (next < 0 || p.arrives < next) next = p.arrives
        continue
      }
      val level = p.urgency + (now - p.arrives) / 10
      if (pick < 0 || level > top || (level == top && p.arrives < patients[pick].arrives)) {
        pick = i
        top = level
      }
    }
    if (pick < 0) {
      now = next
      continue
    }
    seen[pick] = true
    visits.add(Visit(patients[pick].name, now))
    now += patients[pick].needs
  }
  return visits
}
