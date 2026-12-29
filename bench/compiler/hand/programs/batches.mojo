@fieldwise_init
struct Move(Copyable):
    var what: String
    var n: Int
    var price: Int


@fieldwise_init
struct Lot(ImplicitlyCopyable):
    var n: Int
    var price: Int


@fieldwise_init
struct Out(Copyable):
    var profit: Int
    var missed: Int
    var left: List[Lot]


def solve(moves: List[Move]) raises -> Out:
    var stock = List[Lot]()
    var head = 0
    var held = 0
    var profit = 0
    var missed = 0
    for m in moves:
        var left = m.n
        if m.what == "buy":
            stock.append(Lot(m.n, m.price))
            held += m.n
        elif m.what == "sell":
            if held < m.n:
                missed += 1
                continue
            held -= m.n
            while left > 0:
                ref lot = stock[head]
                var take = min(left, lot.n)
                profit += take * (m.price - lot.price)
                lot.n -= take
                left -= take
                if lot.n == 0:
                    head += 1
        else:
            while left > 0 and len(stock) > head:
                ref lot = stock[len(stock) - 1]
                var take = min(left, lot.n)
                profit -= take * lot.price
                lot.n -= take
                left -= take
                held -= take
                if lot.n == 0:
                    _ = stock.pop()
    return Out(profit, missed, List(stock[head:]))
