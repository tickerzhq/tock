```js
function run(program, list) {
  const re = /\?(?:%(-?●+))?([><=≠≥≤])(○|-?●+)|([+\-×^%÷✂])(○|-?●+)|([↗↘⇄∑#])|(\|)/gu;
  const num = s => {
    if (s === "○") return 0;
    const n = (s.match(/●/gu) || []).length;
    return s[0] === "-" ? -n : n;
  };
  const mod = (a, b) => (b === 0 ? 0 : (((a % b) + b) % b) + 0);
  const tests = {
    ">": (a, b) => a > b,
    "<": (a, b) => a < b,
    "=": (a, b) => a === b,
    "≠": (a, b) => a !== b,
    "≥": (a, b) => a >= b,
    "≤": (a, b) => a <= b
  };
  const maps = {
    "+": (a, b) => a + b,
    "-": (a, b) => a - b,
    "×": (a, b) => a * b,
    "^": (a, b) => Math.pow(a, b),
    "%": mod,
    "÷": (a, b) => (b === 0 ? 0 : Math.floor(a / b))
  };
  let out = list.slice();
  for (const m of program.matchAll(re)) {
    if (m[2]) {
      const t = tests[m[2]];
      const n = num(m[3]);
      const d = m[1] ? num(m[1]) : null;
      out = out.filter(x => t(d === null ? x : mod(x, d), n));
    } else if (m[4]) {
      const n = num(m[5]);
      if (m[4] === "✂") out = out.slice(Math.max(0, n));
      else out = out.map(x => maps[m[4]](x, n) + 0);
    } else if (m[6]) {
      if (m[6] === "↗") out = out.slice().sort((a, b) => a - b);
      else if (m[6] === "↘") out = out.slice().sort((a, b) => b - a);
      else if (m[6] === "⇄") out = out.slice().reverse();
      else if (m[6] === "∑") out = [out.reduce((a, b) => a + b, 0)];
      else out = [out.length];
    }
  }
  return out;
}
```

```json
[
  "+●",
  "×●●",
  "×-●",
  "?>○",
  "?%●●=○",
  "↗",
  "∑",
  "+●|^●●",
  "×●●|+●",
  "↘",
  "⇄|×-●",
  "?>○|#",
  "✂●|∑",
  "↗|✂●",
  "?%●●=○|∑"
]
```