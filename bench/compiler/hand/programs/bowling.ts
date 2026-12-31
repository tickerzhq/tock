export function solve(balls: number[]) {
  const totals: number[] = [];
  let i = 0;
  let total = 0;
  for (let frame = 0; frame < 10; frame++) {
    const strike = i < balls.length && balls[i] === 10;
    const spare = !strike && i + 1 < balls.length && balls[i] + balls[i + 1] === 10;
    const n = strike || spare ? 3 : 2;
    if (i + n > balls.length) break;
    for (let j = i; j < i + n; j++) total += balls[j];
    totals.push(total);
    i += strike ? 1 : 2;
  }
  return totals;
}
