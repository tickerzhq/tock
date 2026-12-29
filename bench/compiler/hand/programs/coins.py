def solve(x):
    coins = sorted(((int(value), have) for value, have in x["coins"].items()), reverse=True)
    used = [0] * len(coins)
    best = None
    counts = []

    def search(i, left, n):
        nonlocal best, counts
        if best is not None and n >= best:
            return
        if left == 0:
            best = n
            counts = used[:]
            return
        if i == len(coins):
            return
        value, have = coins[i]
        for k in range(min(have, left // value), -1, -1):
            used[i] = k
            search(i + 1, left - k * value, n + k)

    search(0, x["pay"], 0)
    if best is None:
        return None
    return [(value, k) for (value, _), k in zip(coins, counts) if k > 0]
