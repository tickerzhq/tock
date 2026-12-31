@fieldwise_init
struct Event(Copyable):
    var at: Int
    var what: String
    var car: String


@fieldwise_init
struct In(Copyable):
    var places: Int
    var events: List[Event]


@fieldwise_init
struct Out(Copyable):
    var earned: Int
    var refused: Int
    var inside: List[String]


@fieldwise_init
struct Parked(Copyable):
    var car: String
    var since: Int


def find(inside: List[Parked], car: String) -> Int:
    for i in range(len(inside)):
        if inside[i].car == car:
            return i
    return -1


def solve(x: In) raises -> Out:
    var inside = List[Parked]()
    var earned = 0
    var refused = 0
    for e in x.events:
        var i = find(inside, e.car)
        if e.what == "in":
            if i >= 0 or len(inside) >= x.places:
                refused += 1
            else:
                inside.append(Parked(e.car, e.at))
        elif i >= 0:
            var stay = e.at - inside[i].since
            if stay > 15:
                earned += min(12, 2 * ((stay + 59) // 60))
            _ = inside.pop(i)
    return Out(earned, refused, [p.car for p in inside])
