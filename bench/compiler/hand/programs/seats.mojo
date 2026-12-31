@fieldwise_init
struct In(Copyable):
    var seats: Int
    var votes: Dict[String, Int]
    var bar: Int


@fieldwise_init
struct Party(Copyable):
    var name: String
    var votes: Int
    var seats: Int


@fieldwise_init
struct Won(Copyable):
    var name: String
    var seats: Int


def by_name(a: Party, b: Party) -> Bool:
    return a.name < b.name


def by_seats(a: Won, b: Won) -> Bool:
    return a.seats > b.seats if a.seats != b.seats else a.name < b.name


def solve(x: In) raises -> List[Won]:
    var all = 0
    for n in x.votes.values():
        all += n
    var parties = List[Party]()
    for vote in x.votes.items():
        if vote.value * 100 >= x.bar * all:
            parties.append(Party(vote.key, vote.value, 0))
    var won = List[Won]()
    if len(parties) == 0:
        return won^
    sort(parties, by_name)
    for _ in range(x.seats):
        var best = 0
        for j in range(1, len(parties)):
            var l = parties[j].votes * (parties[best].seats + 1)
            var r = parties[best].votes * (parties[j].seats + 1)
            if l > r or (l == r and parties[j].votes > parties[best].votes):
                best = j
        parties[best].seats += 1
    for p in parties:
        if p.seats > 0:
            won.append(Won(p.name, p.seats))
    sort(won, by_seats)
    return won^
