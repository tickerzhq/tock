struct Link { let a: String, b: String, minutes: Int }
struct In { let links: [Link], start: String, off: [String] }
struct Reached { let name: String, at: Int }
struct Out { let times: [Reached], missed: [String] }

func pass(_ times: inout [String: Int], _ x: In, _ from: String, _ to: String, _ minutes: Int) -> Bool {
  guard let at = times[from] else { return false }
  if from != x.start && x.off.contains(from) { return false }
  if let known = times[to], known <= at + minutes { return false }
  times[to] = at + minutes
  return true
}

func solve(_ x: In) -> Out {
  var times = [x.start: 0]
  var changed = true
  while changed {
    changed = false
    for l in x.links {
      if pass(&times, x, l.a, l.b, l.minutes) { changed = true }
      if pass(&times, x, l.b, l.a, l.minutes) { changed = true }
    }
  }
  var missed: [String] = []
  for l in x.links {
    for name in [l.a, l.b] where times[name] == nil && !missed.contains(name) { missed.append(name) }
  }
  var reached = times.map { Reached(name: $0.key, at: $0.value) }
  reached.sort { $0.at != $1.at ? $0.at < $1.at : $0.name < $1.name }
  missed.sort()
  return Out(times: reached, missed: missed)
}
