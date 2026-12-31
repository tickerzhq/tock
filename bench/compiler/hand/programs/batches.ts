type Move = [string, number, number];

export function solve(moves: Move[]) {
  const stock: [number, number][] = [];
  let head = 0;
  let held = 0;
  let profit = 0;
  let missed = 0;
  for (const [what, n, price] of moves) {
    let left = n;
    if (what === "buy") {
      stock.push([n, price]);
      held += n;
    } else if (what === "sell") {
      if (held < n) {
        missed++;
        continue;
      }
      held -= n;
      while (left > 0) {
        const lot = stock[head];
        const take = Math.min(left, lot[0]);
        profit += take * (price - lot[1]);
        lot[0] -= take;
        left -= take;
        if (lot[0] === 0) head++;
      }
    } else {
      while (left > 0 && stock.length > head) {
        const lot = stock[stock.length - 1];
        const take = Math.min(left, lot[0]);
        profit -= take * lot[1];
        lot[0] -= take;
        left -= take;
        held -= take;
        if (lot[0] === 0) stock.pop();
      }
    }
  }
  return { profit, missed, left: stock.slice(head) };
}
