type Guess = [string, number, number];
type Input = { colors: string; guesses: Guess[] };

function fits(letters: string[], secret: string[], [guess, black, white]: Guess) {
  let exact = 0;
  for (let i = 0; i < 3; i++) if (guess[i] === secret[i]) exact++;
  if (exact !== black) return false;
  let shared = 0;
  for (const c of letters) {
    let g = 0;
    let s = 0;
    for (let i = 0; i < 3; i++) {
      if (guess[i] === c) g++;
      if (secret[i] === c) s++;
    }
    shared += Math.min(g, s);
  }
  return shared - exact === white;
}

export function solve({ colors, guesses }: Input) {
  const letters = [...colors].sort();
  let left = 0;
  let first: string | null = null;
  for (const a of letters) {
    for (const b of letters) {
      for (const c of letters) {
        const secret = [a, b, c];
        let ok = true;
        for (const g of guesses) {
          if (!fits(letters, secret, g)) {
            ok = false;
            break;
          }
        }
        if (!ok) continue;
        left++;
        if (first === null) first = a + b + c;
      }
    }
  }
  return { left, first };
}
