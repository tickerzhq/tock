def solve(x):
    votes = x["votes"]
    bar = x["bar"] * sum(votes.values())
    parties = [[name, n, 0] for name, n in sorted(votes.items()) if n * 100 >= bar]
    if not parties:
        return []
    for _ in range(x["seats"]):
        best = parties[0]
        for party in parties:
            a = party[1] * (best[2] + 1)
            b = best[1] * (party[2] + 1)
            if a > b or (a == b and party[1] > best[1]):
                best = party
        best[2] += 1
    won = [(name, seats) for name, _, seats in parties if seats > 0]
    won.sort(key=lambda p: (-p[1], p[0]))
    return won
