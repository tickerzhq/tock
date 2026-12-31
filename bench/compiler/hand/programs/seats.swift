struct In { let seats: Int, votes: [String: Int], bar: Int }
struct Party { let name: String, votes: Int; var seats = 0 }
struct Won { let name: String, seats: Int }

func solve(_ x: In) -> [Won] {
  let all = x.votes.values.reduce(0, +)
  var parties: [Party] = []
  for (name, n) in x.votes where n * 100 >= x.bar * all {
    parties.append(Party(name: name, votes: n))
  }
  if parties.isEmpty { return [] }
  parties.sort { $0.name < $1.name }
  for _ in 0..<x.seats {
    var best = 0
    for j in parties.indices.dropFirst() {
      let l = parties[j].votes * (parties[best].seats + 1)
      let r = parties[best].votes * (parties[j].seats + 1)
      if l > r || (l == r && parties[j].votes > parties[best].votes) { best = j }
    }
    parties[best].seats += 1
  }
  var out: [Won] = []
  for p in parties where p.seats > 0 { out.append(Won(name: p.name, seats: p.seats)) }
  out.sort { $0.seats != $1.seats ? $0.seats > $1.seats : $0.name < $1.name }
  return out
}
