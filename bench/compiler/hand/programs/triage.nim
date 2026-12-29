type
  Patient = object
    name: string
    arrives, urgency, needs: int
  In = seq[Patient]
  Visit = object
    name: string
    at: int

func solve(patients: In): seq[Visit] =
  var seen = newSeq[bool](patients.len)
  var now = 0
  while result.len < patients.len:
    var pick, next = -1
    var top = 0
    for i, p in patients:
      if seen[i]: continue
      if p.arrives > now:
        if next < 0 or p.arrives < next: next = p.arrives
        continue
      let level = p.urgency + (now - p.arrives) div 10
      if pick < 0 or level > top or (level == top and p.arrives < patients[pick].arrives):
        pick = i
        top = level
    if pick < 0:
      now = next
      continue
    seen[pick] = true
    result.add Visit(name: patients[pick].name, at: now)
    now += patients[pick].needs
