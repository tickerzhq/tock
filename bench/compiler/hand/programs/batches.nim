type
  Move = object
    what: string
    n, price: int
  In = seq[Move]
  Lot = object
    n, price: int
  Out = object
    profit, missed: int
    left: seq[Lot]

func solve(moves: In): Out =
  var stock: seq[Lot]
  var head, held = 0
  for m in moves:
    var left = m.n
    if m.what == "buy":
      stock.add Lot(n: m.n, price: m.price)
      held += m.n
    elif m.what == "sell":
      if held < m.n:
        inc result.missed
        continue
      held -= m.n
      while left > 0:
        let take = min(left, stock[head].n)
        result.profit += take * (m.price - stock[head].price)
        stock[head].n -= take
        left -= take
        if stock[head].n == 0: inc head
    else:
      while left > 0 and stock.len > head:
        let take = min(left, stock[^1].n)
        result.profit -= take * stock[^1].price
        stock[^1].n -= take
        left -= take
        held -= take
        if stock[^1].n == 0: stock.setLen(stock.len - 1)
  result.left = stock[head .. ^1]
