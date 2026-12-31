import std/[algorithm, options]

type
  Guess = object
    letters: string
    black, white: int
  In = object
    colors: string
    guesses: seq[Guess]
  Out = object
    left: int
    first: Option[string]

func fits(letters: string, secret: array[3, char], turn: Guess): bool =
  var exact, shared = 0
  for i in 0 .. 2:
    if turn.letters[i] == secret[i]: inc exact
  if exact != turn.black: return false
  for c in letters:
    var g, s = 0
    for i in 0 .. 2:
      if turn.letters[i] == c: inc g
      if secret[i] == c: inc s
    shared += min(g, s)
  shared - exact == turn.white

func fitsAll(letters: string, secret: array[3, char], guesses: seq[Guess]): bool =
  for g in guesses:
    if not fits(letters, secret, g): return false
  true

func solve(x: In): Out =
  var letters = x.colors
  letters.sort()
  for a in letters:
    for b in letters:
      for c in letters:
        if not fitsAll(letters, [a, b, c], x.guesses): continue
        inc result.left
        if result.first.isNone: result.first = some(a & b & c)
