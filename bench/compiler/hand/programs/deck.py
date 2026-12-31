def solve(x):
    cards = x["cards"][:]
    for step in x["do"]:
        what, _, arg = step.partition(" ")
        if what == "cut":
            n = int(arg)
            cards = cards[n:] + cards[:n]
        elif what == "deal":
            n = int(arg)
            out = []
            for pile in range(min(n, len(cards))):
                out += cards[pile::n][::-1]
            cards = out
        elif what == "flip":
            cards.reverse()
        elif what == "burn":
            del cards[:1]
        else:
            half = (len(cards) + 1) // 2
            out = cards[:]
            out[::2] = cards[:half]
            out[1::2] = cards[half:]
            cards = out
    return cards
