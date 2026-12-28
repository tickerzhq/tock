type Input = { debt: number; percent: number; pay: number; extra: Record<string, number> };

export function solve(input: Input) {
  const extra = new Map<number, number>();
  let lastExtra = 0;
  for (const text in input.extra) {
    const year = Number(text);
    extra.set(year, input.extra[text]);
    lastExtra = Math.max(lastExtra, year);
  }
  let debt = input.debt;
  let years = 0;
  let interest = 0;
  let last = 0;
  while (debt > 0) {
    const before = debt;
    years++;
    const added = Math.floor((debt * input.percent * 2 + 100) / 200);
    interest += added;
    debt += added;
    last = Math.min(debt, input.pay + (extra.get(years) ?? 0));
    debt -= last;
    if (debt >= before && lastExtra <= years) return null;
  }
  return { years, interest, last };
}
