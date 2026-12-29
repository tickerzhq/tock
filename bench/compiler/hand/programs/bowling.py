def solve(balls):
    totals = []
    i = total = 0
    for _ in range(10):
        strike = i < len(balls) and balls[i] == 10
        spare = not strike and i + 1 < len(balls) and balls[i] + balls[i + 1] == 10
        n = 3 if strike or spare else 2
        if i + n > len(balls):
            break
        total += sum(balls[i : i + n])
        totals.append(total)
        i += 1 if strike else 2
    return totals
