@fieldwise_init
struct Bid(Copyable):
    var who: String
    var amount: Int


@fieldwise_init
struct In(Copyable):
    var reserve: Int
    var bids: List[Bid]


@fieldwise_init
struct Sale(Copyable):
    var winner: String
    var pays: Int


def solve(x: In) raises -> Optional[Sale]:
    var last = Dict[String, Int]()
    for i in range(len(x.bids)):
        last[x.bids[i].who] = i
    var best = -1
    var second = x.reserve
    for i in range(len(x.bids)):
        ref bid = x.bids[i]
        if bid.amount < x.reserve or last[bid.who] != i:
            continue
        if best < 0:
            best = i
        elif bid.amount > x.bids[best].amount:
            second = x.bids[best].amount
            best = i
        else:
            second = max(second, bid.amount)
    if best < 0:
        return None
    return Sale(x.bids[best].who, second)
