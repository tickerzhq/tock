import std/[algorithm, tables]

type
  In = object
    seats: int
    votes: Table[string, int]
    bar: int
  Party = object
    name: string
    votes, seats: int
  Won = object
    name: string
    seats: int

func solve(x: In): seq[Won] =
  var all = 0
  for n in x.votes.values: all += n
  var parties: seq[Party]
  for name, n in x.votes:
    if n * 100 >= x.bar * all: parties.add Party(name: name, votes: n)
  if parties.len == 0: return
  parties.sort(func (a, b: Party): int = cmp(a.name, b.name))
  for _ in 1 .. x.seats:
    var best = 0
    for j in 1 ..< parties.len:
      let l = parties[j].votes * (parties[best].seats + 1)
      let r = parties[best].votes * (parties[j].seats + 1)
      if l > r or (l == r and parties[j].votes > parties[best].votes): best = j
    inc parties[best].seats
  for p in parties:
    if p.seats > 0: result.add Won(name: p.name, seats: p.seats)
  result.sort(func (a, b: Won): int =
    if a.seats != b.seats: cmp(b.seats, a.seats) else: cmp(a.name, b.name))
