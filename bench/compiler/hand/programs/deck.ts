type Input = { cards: number[]; do: string[] };

export function solve(input: Input) {
  let cards = input.cards.slice();
  for (const step of input.do) {
    const [what, arg] = step.split(" ");
    const size = cards.length;
    if (what === "cut") {
      const n = Number(arg);
      const at = n < 0 ? size + n : n;
      cards = [...cards.slice(at), ...cards.slice(0, at)];
    } else if (what === "deal") {
      const n = Number(arg);
      const out: number[] = [];
      for (let pile = 0; pile < Math.min(n, size); pile++) {
        for (let i = pile + Math.floor((size - 1 - pile) / n) * n; i >= 0; i -= n) out.push(cards[i]);
      }
      cards = out;
    } else if (what === "flip") {
      cards.reverse();
    } else if (what === "burn") {
      if (size > 0) cards.shift();
    } else {
      const half = Math.floor((size + 1) / 2);
      const out: number[] = [];
      for (let i = 0; i < half; i++) {
        out.push(cards[i]);
        if (half + i < size) out.push(cards[half + i]);
      }
      cards = out;
    }
  }
  return cards;
}
