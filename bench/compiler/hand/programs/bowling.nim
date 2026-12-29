type In = seq[int]

func solve(balls: In): seq[int] =
  var i, total = 0
  for frame in 0 ..< 10:
    let strike = i < balls.len and balls[i] == 10
    let spare = not strike and i + 1 < balls.len and balls[i] + balls[i + 1] == 10
    let n = if strike or spare: 3 else: 2
    if i + n > balls.len: break
    for j in i ..< i + n: total += balls[j]
    result.add total
    i += (if strike: 1 else: 2)
