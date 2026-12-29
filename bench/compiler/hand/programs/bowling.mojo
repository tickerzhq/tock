def solve(balls: List[Int]) raises -> List[Int]:
    var size = len(balls)
    var totals = List[Int]()
    var i = 0
    var total = 0
    for _ in range(10):
        var strike = i < size and balls[i] == 10
        var spare = not strike and i + 1 < size and balls[i] + balls[i + 1] == 10
        var n = 3 if strike or spare else 2
        if i + n > size:
            break
        for j in range(i, i + n):
            total += balls[j]
        totals.append(total)
        i += 1 if strike else 2
    return totals^
