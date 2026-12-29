struct Patient { let name: String, arrives: Int, urgency: Int, needs: Int }
typealias In = [Patient]
struct Visit { let name: String, at: Int }

func solve(_ patients: In) -> [Visit] {
  var seen = [Bool](repeating: false, count: patients.count)
  var visits: [Visit] = []
  var now = 0
  while visits.count < patients.count {
    var pick = -1
    var top = 0
    var next = -1
    for i in patients.indices {
      if seen[i] { continue }
      let arrives = patients[i].arrives
      if arrives > now {
        if next < 0 || arrives < next { next = arrives }
        continue
      }
      let level = patients[i].urgency + (now - arrives) / 10
      if pick < 0 || level > top || (level == top && arrives < patients[pick].arrives) {
        pick = i
        top = level
      }
    }
    if pick < 0 {
      now = next
      continue
    }
    seen[pick] = true
    visits.append(Visit(name: patients[pick].name, at: now))
    now += patients[pick].needs
  }
  return visits
}
