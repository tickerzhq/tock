// main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
import { readFileSync, writeFileSync } from "node:fs";
import { solve } from "./prog.mjs";

let whole, at, out = "";
export let sink;
const text = () => { const end = whole.indexOf("\n", at), s = whole.slice(at, end); at = end + 1; return s; };
const num = () => Number(text());
const list = (one) => { const v = []; for (let n = num(); n > 0; n--) v.push(one()); return v; };
const dict = (one) => { const m = {}; for (let n = num(); n > 0; n--) { const k = text(); m[k] = one(); } return m; };
const put = (x) => { out += x + "\n"; };
//GLUE
const all = () => { at = 0; return list(readIn); };

whole = readFileSync(process.argv[2], "utf8");
const reps = Number(process.argv[3]), warm = Number(process.argv[4]), raw = all();
put(raw.length);
for (const x of raw) writeOut(solve(x));
writeFileSync("rows.txt", out);
let ns = 0n;
for (let k = 0; k < reps + warm; k++) {
  const xs = all(), t = process.hrtime.bigint();
  for (const x of xs) sink = solve(x);
  if (k >= warm) ns += process.hrtime.bigint() - t;
}
writeFileSync("ns.txt", ns + "\n");
