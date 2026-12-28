type Input = { links: [string, string, number][]; start: string; off: string[] };

const byName = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

export function solve({ links, start, off }: Input) {
  const times = new Map<string, number>([[start, 0]]);
  const pass = (x: string, y: string, minutes: number) => {
    const at = times.get(x);
    if (at === undefined || (x !== start && off.includes(x))) return false;
    const known = times.get(y);
    if (known !== undefined && known <= at + minutes) return false;
    times.set(y, at + minutes);
    return true;
  };
  let changed = true;
  while (changed) {
    changed = false;
    for (const [a, b, minutes] of links) {
      if (pass(a, b, minutes)) changed = true;
      if (pass(b, a, minutes)) changed = true;
    }
  }
  const missed: string[] = [];
  for (const [a, b] of links) {
    if (!times.has(a) && !missed.includes(a)) missed.push(a);
    if (!times.has(b) && !missed.includes(b)) missed.push(b);
  }
  return {
    times: [...times].sort((p, q) => p[1] - q[1] || byName(p[0], q[0])),
    missed: missed.sort(byName),
  };
}
