@fieldwise_init
struct Patient(Copyable):
    var name: String
    var arrives: Int
    var urgency: Int
    var needs: Int


@fieldwise_init
struct Visit(Copyable):
    var name: String
    var at: Int


def solve(patients: List[Patient]) raises -> List[Visit]:
    var seen = List[Bool](length=len(patients), fill=False)
    var visits = List[Visit]()
    var now = 0
    while len(visits) < len(patients):
        var pick = -1
        var top = 0
        var next = -1
        for i in range(len(patients)):
            if seen[i]:
                continue
            ref p = patients[i]
            if p.arrives > now:
                if next < 0 or p.arrives < next:
                    next = p.arrives
                continue
            var level = p.urgency + (now - p.arrives) // 10
            if pick < 0 or level > top or (level == top and p.arrives < patients[pick].arrives):
                pick = i
                top = level
        if pick < 0:
            now = next
            continue
        seen[pick] = True
        visits.append(Visit(patients[pick].name, now))
        now += patients[pick].needs
    return visits^
