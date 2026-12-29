@fieldwise_init
struct In(Copyable):
    var cards: List[Int]
    var steps: List[String]


def solve(x: In) raises -> List[Int]:
    var cards = x.cards.copy()
    for step in x.steps:
        var size = len(cards)
        var out = List[Int]()
        if step.startswith("cut "):
            var n = Int(step[byte=4:])
            var at = size + n if n < 0 else n
            out.extend(cards[at:])
            out.extend(cards[:at])
            cards = out^
        elif step.startswith("deal "):
            var n = Int(step[byte=5:])
            for pile in range(min(n, size)):
                for i in range(pile + (size - 1 - pile) // n * n, -1, -n):
                    out.append(cards[i])
            cards = out^
        elif step == "flip":
            cards.reverse()
        elif step == "burn":
            if size > 0:
                _ = cards.pop(0)
        else:
            var half = (size + 1) // 2
            for i in range(half):
                out.append(cards[i])
                if half + i < size:
                    out.append(cards[half + i])
            cards = out^
    return cards^
