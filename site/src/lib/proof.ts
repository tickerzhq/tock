/** A proof as `proof/prove.mjs` writes it. `answer` and `inputs` are what it says of itself: a page shows neither before the proof holds. */
export type Proof = { program: string; id: string; source: string; inputs: string[]; answer: string; proof: string };
type Checker = { memory: WebAssembly.Memory; room(n: number): number; check(proof: number, n: number, id: number): number; said(): number; said_len(): number };

const bytes = (base64: string) => Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
const unhex = (hex: string) => Uint8Array.from(hex.match(/../g) ?? [], (h) => parseInt(h, 16));

/** The checker, proof/check compiled to WebAssembly. It says what a proof says when the proof holds for that program, and null when it does not. */
export function checker(exports: WebAssembly.Exports) {
  const x = exports as unknown as Checker;
  const put = (b: Uint8Array) => { const at = x.room(b.length); new Uint8Array(x.memory.buffer).set(b, at); return at; };
  return ({ proof, id }: Pick<Proof, "proof" | "id">, bend?: (proof: Uint8Array) => void): { answer: string; inputs: string[] } | null => {
    const b = bytes(proof), key = unhex(id);
    if (key.length !== 32) return null;
    bend?.(b);
    if (x.check(put(b), b.length, put(key)) !== 1) return null;
    const said = new Uint8Array(x.memory.buffer).slice(x.said(), x.said() + x.said_len());
    const hex = (from: number) => Array.from(said.subarray(from, from + 32), (n) => n.toString(16).padStart(2, "0")).join("");
    return { inputs: Array.from({ length: said[0] }, (_, i) => hex(1 + 32 * i)), answer: new TextDecoder().decode(said.subarray(1 + 32 * said[0])) };
  };
}
/** The place in a proof where its answer is written, so one digit of it can be changed. */
export function answerAt(b: Uint8Array, answer: string) {
  const want = new TextEncoder().encode(answer);
  for (let i = b.length - want.length; i >= 0; i--) if (want.every((c, j) => b[i + j] === c)) return i;
  return -1;
}
