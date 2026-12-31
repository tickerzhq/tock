import std/[algorithm, tables]

type
  Link = object
    a, b: string
    minutes: int
  In = object
    links: seq[Link]
    start: string
    off: seq[string]
  Reached = object
    name: string
    at: int
  Out = object
    times: seq[Reached]
    missed: seq[string]

func pass(times: var Table[string, int], x: In, a, b: string, minutes: int): bool =
  let at = times.getOrDefault(a, -1)
  if at < 0 or (a != x.start and a in x.off): return false
  let known = times.getOrDefault(b, -1)
  if known >= 0 and known <= at + minutes: return false
  times[b] = at + minutes
  true

func solve(x: In): Out =
  var times = {x.start: 0}.toTable
  var changed = true
  while changed:
    changed = false
    for l in x.links:
      if pass(times, x, l.a, l.b, l.minutes): changed = true
      if pass(times, x, l.b, l.a, l.minutes): changed = true
  for l in x.links:
    if l.a notin times and l.a notin result.missed: result.missed.add l.a
    if l.b notin times and l.b notin result.missed: result.missed.add l.b
  for name, at in times: result.times.add Reached(name: name, at: at)
  result.times.sort(func (p, q: Reached): int =
    if p.at != q.at: cmp(p.at, q.at) else: cmp(p.name, q.name))
  result.missed.sort()
