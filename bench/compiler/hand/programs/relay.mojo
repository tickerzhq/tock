@fieldwise_init
struct Link(Copyable):
    var a: String
    var b: String
    var minutes: Int


@fieldwise_init
struct In(Copyable):
    var links: List[Link]
    var start: String
    var off: List[String]


@fieldwise_init
struct Reached(Copyable):
    var name: String
    var at: Int


@fieldwise_init
struct Out(Copyable):
    var times: List[Reached]
    var missed: List[String]


def reach(mut times: Dict[String, Int], x: In, a: String, b: String, minutes: Int) -> Bool:
    var at = times.get(a, -1)
    if at < 0 or (a != x.start and a in x.off):
        return False
    var known = times.get(b, -1)
    if known >= 0 and known <= at + minutes:
        return False
    times[b] = at + minutes
    return True


def by_time(p: Reached, q: Reached) -> Bool:
    return p.at < q.at if p.at != q.at else p.name < q.name


def solve(x: In) raises -> Out:
    var times: Dict[String, Int] = {x.start: 0}
    var changed = True
    while changed:
        changed = False
        for l in x.links:
            if reach(times, x, l.a, l.b, l.minutes):
                changed = True
            if reach(times, x, l.b, l.a, l.minutes):
                changed = True
    var missed = List[String]()
    for l in x.links:
        if l.a not in times and l.a not in missed:
            missed.append(l.a)
        if l.b not in times and l.b not in missed:
            missed.append(l.b)
    var reached = List[Reached]()
    for t in times.items():
        reached.append(Reached(t.key, t.value))
    sort(reached, by_time)
    sort(missed)
    return Out(reached^, missed^)
