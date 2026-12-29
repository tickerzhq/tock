struct In { let cards: [Int], steps: [String] }

func solve(_ x: In) -> [Int] {
  var cards = x.cards
  for step in x.steps {
    let words = step.split(separator: " ")
    let size = cards.count
    switch words[0] {
    case "cut":
      let n = Int(words[1])!
      let at = n < 0 ? size + n : n
      cards = Array(cards[at...] + cards[..<at])
    case "deal":
      let n = Int(words[1])!
      var out: [Int] = []
      for pile in 0..<min(n, size) {
        for i in stride(from: pile + (size - 1 - pile) / n * n, through: 0, by: -n) { out.append(cards[i]) }
      }
      cards = out
    case "flip":
      cards.reverse()
    case "burn":
      if size > 0 { cards.removeFirst() }
    default:
      let half = (size + 1) / 2
      var out: [Int] = []
      for i in 0..<half {
        out.append(cards[i])
        if half + i < size { out.append(cards[half + i]) }
      }
      cards = out
    }
  }
  return cards
}
