```js
function run(program, list) {
  const re = /(\?!?[><=%]|[+\-*^↓↑~↗↘⇄∑#])(\|*)/gu;
  let a = list.slice();
  for (const m of program.matchAll(re)) {
    const op = m[1];
    const n = m[2].length;
    if (op[0] === "?") {
      const neg = op[1] === "!";
      const c = op[op.length - 1];
      a = a.filter((x) => {
        let ok;
        if (c === ">") ok = x > n;
        else if (c === "<") ok = x < n;
        else if (c === "=") ok = x === n;
        else ok = x % (n || 2) === 0;
        return neg ? !ok : ok;
      });
      continue;
    }
    const k = n || 1;
    switch (op) {
      case "+": a = a.map((x) => x + k); break;
      case "-": a = a.map((x) => x - k); break;
      case "*": a = a.map((x) => x * k); break;
      case "^": a = a.map((x) => Math.pow(x, k)); break;
      case "~": a = a.map((x) => -x); break;
      case "↓": a = a.slice(k); break;
      case "↑": a = a.slice(0, k); break;
      case "↗": a = a.slice().sort((x, y) => x - y); break;
      case "↘": a = a.slice().sort((x, y) => y - x); break;
      case "⇄": a = a.slice().reverse(); break;
      case "∑": a = [a.reduce((s, x) => s + x, 0)]; break;
      case "#": a = [a.length]; break;
    }
  }
  return a.map((x) => (x === 0 ? 0 : x));
}
```

```json
[
  "+|",
  "*||",
  "~",
  "?>",
  "?%||",
  "↗",
  "∑",
  "+|^||",
  "*||+|",
  "↘",
  "⇄~",
  "?>#",
  "↓|∑",
  "↗↓|",
  "?%||∑"
]
```