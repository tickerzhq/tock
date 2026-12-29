def solve(moves):
    stock = []
    head = held = profit = missed = 0
    for what, n, price in moves:
        left = n
        if what == "buy":
            stock.append([n, price])
            held += n
        elif what == "sell":
            if held < n:
                missed += 1
                continue
            held -= n
            while left > 0:
                lot = stock[head]
                take = min(left, lot[0])
                profit += take * (price - lot[1])
                lot[0] -= take
                left -= take
                if lot[0] == 0:
                    head += 1
        else:
            while left > 0 and len(stock) > head:
                lot = stock[-1]
                take = min(left, lot[0])
                profit -= take * lot[1]
                lot[0] -= take
                left -= take
                held -= take
                if lot[0] == 0:
                    stock.pop()
    return {"profit": profit, "missed": missed, "left": stock[head:]}
