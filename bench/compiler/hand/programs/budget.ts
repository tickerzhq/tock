type Input = { people: string[]; costs: { by: string; amount: number; for: string[] | null }[] };

const byName = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

export function solve({ people, costs }: Input) {
  const balance = new Map<string, number>();
  for (const name of people) balance.set(name, 0);
  for (const cost of costs) {
    const shared = cost.for ?? people;
    const each = Math.floor(cost.amount / shared.length);
    const extra = cost.amount % shared.length;
    balance.set(cost.by, balance.get(cost.by)! + cost.amount);
    for (let i = 0; i < shared.length; i++) {
      balance.set(shared[i], balance.get(shared[i])! - each - (i < extra ? 1 : 0));
    }
  }
  const names = people.slice().sort(byName);
  const payments: [string, string, number][] = [];
  while (true) {
    let payer: string | null = null;
    let payee: string | null = null;
    let owes = 0;
    let owed = 0;
    for (const name of names) {
      const b = balance.get(name)!;
      if (b < owes) {
        payer = name;
        owes = b;
      }
      if (b > owed) {
        payee = name;
        owed = b;
      }
    }
    if (payer === null || payee === null) return payments;
    const cents = Math.min(-owes, owed);
    balance.set(payer, owes + cents);
    balance.set(payee, owed - cents);
    payments.push([payer, payee, cents]);
  }
}
