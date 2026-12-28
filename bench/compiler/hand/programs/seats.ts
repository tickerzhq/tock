type Input = { seats: number; votes: Record<string, number>; bar: number };

const byName = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

export function solve({ seats, votes, bar }: Input) {
  let all = 0;
  for (const name in votes) all += votes[name];
  const parties: { name: string; votes: number; seats: number }[] = [];
  for (const name in votes) {
    if (votes[name] * 100 >= bar * all) parties.push({ name, votes: votes[name], seats: 0 });
  }
  if (parties.length === 0) return [];
  parties.sort((a, b) => byName(a.name, b.name));
  for (let i = 0; i < seats; i++) {
    let best = parties[0];
    for (let j = 1; j < parties.length; j++) {
      const p = parties[j];
      const x = p.votes * (best.seats + 1);
      const y = best.votes * (p.seats + 1);
      if (x > y || (x === y && p.votes > best.votes)) best = p;
    }
    best.seats++;
  }
  const out: [string, number][] = [];
  for (const p of parties) if (p.seats > 0) out.push([p.name, p.seats]);
  return out.sort((a, b) => b[1] - a[1] || byName(a[0], b[0]));
}
