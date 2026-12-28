type Input = { reserve: number; bids: [string, number][] };

export function solve({ reserve, bids }: Input) {
  const last = new Map<string, number>();
  for (let i = 0; i < bids.length; i++) last.set(bids[i][0], i);
  let winner: string | null = null;
  let best = 0;
  let second = reserve;
  for (let i = 0; i < bids.length; i++) {
    const [who, amount] = bids[i];
    if (amount < reserve || last.get(who) !== i) continue;
    if (winner === null) {
      winner = who;
      best = amount;
    } else if (amount > best) {
      second = best;
      winner = who;
      best = amount;
    } else if (amount > second) {
      second = amount;
    }
  }
  return winner === null ? null : { winner, pays: second };
}
