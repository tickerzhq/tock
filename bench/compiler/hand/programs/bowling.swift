typealias In = [Int]

func solve(_ balls: In) -> [Int] {
  var totals: [Int] = []
  var i = 0
  var total = 0
  for _ in 0..<10 {
    let strike = i < balls.count && balls[i] == 10
    let spare = !strike && i + 1 < balls.count && balls[i] + balls[i + 1] == 10
    let n = strike || spare ? 3 : 2
    if i + n > balls.count { break }
    for j in i..<i + n { total += balls[j] }
    totals.append(total)
    i += strike ? 1 : 2
  }
  return totals
}
