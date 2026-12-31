/** The mark that talks: run/voice.tock, compiled to public/voice.wasm by scripts/voice.mjs. No DOM here, so the script, its test and the worker share it. */
type Exports = { memory: WebAssembly.Memory; room(n: number): number; ask(at: number, n: number): bigint; done(at: number, n: number): void };

/** Who is talking. 0 is the first AI, bone and clay; 1 is a stranger, dark stone. */
export type Who = 0 | 1;
/** How far a mouth can be open. 4096 is all the way. */
export const WIDE = 4096;
export const RATE = 48_000;

export function voice(exports: WebAssembly.Exports) {
  const x = exports as unknown as Exports;
  function ask(question: unknown): number[] {
    const raw = new TextEncoder().encode(JSON.stringify(question)), at = x.room(raw.length);
    new Uint8Array(x.memory.buffer, at, raw.length).set(raw);
    const said = BigInt.asUintN(64, x.ask(at, raw.length));
    x.done(at, raw.length);
    if (!said) throw new Error("the voice stopped");
    const from = Number(said >> 32n), size = Number(said & 0xffffffffn);
    const answer = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, from, size)));
    x.done(from, size);
    return answer;
  }
  return {
    /** A square picture, `size` points a side: red, green, blue and alpha. */
    picture(who: Who, open: number, size: number) {
      const out = new Uint8ClampedArray(size * size * 4), view = new DataView(out.buffer);
      for (let y = 0; y < size; y++) ask({ row: { w: size, y, who, open } }).forEach((v, i) => view.setUint32((y * size + i) * 4, v));
      return out;
    },
    /** One knock, `n` samples of it, as loud as 0.6 at its loudest. A sign that is turned over knocks lower. */
    knock(turned: boolean, n: number) {
      const out = new Float32Array(n), step = 512;
      for (let at = 0; at < n; at += step) {
        const some = Math.min(step, n - at), said = ask({ sound: (turned ? RATE : 0) + at, n: some });
        for (let i = 0; i < some; i++) out[at + i] = said[i * 3] + said[i * 3 + 1];
      }
      const top = out.reduce((a, v) => Math.max(a, Math.abs(v)), 1);
      return out.map((v) => (v / top) * 0.6);
    },
  };
}
