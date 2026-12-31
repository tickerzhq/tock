def solve(x):
    bids, reserve = x["bids"], x["reserve"]
    last = {who: i for i, (who, _) in enumerate(bids)}
    winner = None
    best = 0
    second = reserve
    for i, (who, amount) in enumerate(bids):
        if amount < reserve or last[who] != i:
            continue
        if winner is None:
            winner, best = who, amount
        elif amount > best:
            second = best
            winner, best = who, amount
        elif amount > second:
            second = amount
    return None if winner is None else {"winner": winner, "pays": second}
