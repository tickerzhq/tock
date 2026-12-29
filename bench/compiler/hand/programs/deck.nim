import std/[algorithm, strutils]

type In = object
  cards: seq[int]
  steps: seq[string]

func solve(x: In): seq[int] =
  var cards = x.cards
  for step in x.steps:
    let size = cards.len
    if step.startsWith("cut "):
      let n = parseInt(step[4 .. ^1])
      let at = if n < 0: size + n else: n
      cards = cards[at .. ^1] & cards[0 ..< at]
    elif step.startsWith("deal "):
      let n = parseInt(step[5 .. ^1])
      var dealt: seq[int]
      for pile in 0 ..< min(n, size):
        for i in countdown(pile + (size - 1 - pile) div n * n, 0, n): dealt.add cards[i]
      cards = move dealt
    elif step == "flip":
      cards.reverse()
    elif step == "burn":
      if size > 0: cards.delete 0
    else:
      let half = (size + 1) div 2
      var mixed: seq[int]
      for i in 0 ..< half:
        mixed.add cards[i]
        if half + i < size: mixed.add cards[half + i]
      cards = move mixed
  cards
