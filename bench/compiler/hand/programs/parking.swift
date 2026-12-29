struct Event { let at: Int, what: String, car: String }
struct In { let places: Int, events: [Event] }
struct Out { var earned = 0, refused = 0, inside: [String] = [] }

func solve(_ x: In) -> Out {
  var inside: [(car: String, since: Int)] = []
  var out = Out()
  for e in x.events {
    let found = inside.firstIndex { $0.car == e.car }
    if e.what == "in" {
      if found != nil || inside.count >= x.places {
        out.refused += 1
      } else {
        inside.append((e.car, e.at))
      }
    } else if let i = found {
      let stay = e.at - inside[i].since
      if stay > 15 { out.earned += min(12, 2 * ((stay + 59) / 60)) }
      inside.remove(at: i)
    }
  }
  out.inside = inside.map(\.car)
  return out
}
