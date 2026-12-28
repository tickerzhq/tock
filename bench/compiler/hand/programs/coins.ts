type Input = { coins: Record<string, number>; pay: number };
type Coin = { value: number; have: number };
type Best = { n: number; counts: number[] };

function search(coins: Coin[], i: number, left: number, n: number, used: number[], best: Best) {
  if (best.n >= 0 && n >= best.n) return;
  if (left === 0) {
    best.n = n;
    best.counts = used.slice();
    return;
  }
  if (i === coins.length) return;
  const { value, have } = coins[i];
  for (let k = Math.min(have, Math.floor(left / value)); k >= 0; k--) {
    used[i] = k;
    search(coins, i + 1, left - k * value, n + k, used, best);
  }
}

export function solve(input: Input) {
  const coins: Coin[] = [];
  for (const value in input.coins) coins.push({ value: Number(value), have: input.coins[value] });
  coins.sort((a, b) => b.value - a.value);
  const best: Best = { n: -1, counts: [] };
  search(coins, 0, input.pay, 0, coins.map(() => 0), best);
  if (best.n < 0) return null;
  const out: [number, number][] = [];
  for (let i = 0; i < coins.length; i++) if (best.counts[i] > 0) out.push([coins[i].value, best.counts[i]]);
  return out;
}
