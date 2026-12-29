type
  Event = object
    at: int
    what, car: string
  In = object
    places: int
    events: seq[Event]
  Out = object
    earned, refused: int
    inside: seq[string]
  Parked = object
    car: string
    since: int

func find(inside: seq[Parked], car: string): int =
  for i, p in inside:
    if p.car == car: return i
  -1

func solve(x: In): Out =
  var inside: seq[Parked]
  for e in x.events:
    let i = inside.find(e.car)
    if e.what == "in":
      if i >= 0 or inside.len >= x.places: inc result.refused
      else: inside.add Parked(car: e.car, since: e.at)
    elif i >= 0:
      let stay = e.at - inside[i].since
      if stay > 15: result.earned += min(12, 2 * ((stay + 59) div 60))
      inside.delete i
  for p in inside: result.inside.add p.car
