struct Guess { let letters: String, black: Int, white: Int }
struct In { let colors: String, guesses: [Guess] }
struct Out { var left = 0, first: String? }

func fits(_ letters: [UInt8], _ secret: [UInt8], _ guess: [UInt8], _ turn: Guess) -> Bool {
  var exact = 0
  for i in 0..<3 where guess[i] == secret[i] { exact += 1 }
  if exact != turn.black { return false }
  var shared = 0
  for c in letters {
    var g = 0
    var s = 0
    for i in 0..<3 {
      if guess[i] == c { g += 1 }
      if secret[i] == c { s += 1 }
    }
    shared += min(g, s)
  }
  return shared - exact == turn.white
}

func solve(_ x: In) -> Out {
  let letters = x.colors.utf8.sorted()
  let guesses = x.guesses.map { (letters: Array($0.letters.utf8), turn: $0) }
  var out = Out()
  var secret: [UInt8] = [0, 0, 0]
  for a in letters {
    secret[0] = a
    for b in letters {
      secret[1] = b
      for c in letters {
        secret[2] = c
        if !guesses.allSatisfy({ fits(letters, secret, $0.letters, $0.turn) }) { continue }
        out.left += 1
        if out.first == nil { out.first = String(decoding: secret, as: UTF8.self) }
      }
    }
  }
  return out
}
