# Use tock in your own code, your agent or your checks

**A program in tock can run inside your app, your AI agent or a pull request, and it cannot reach anything you did not hand it.**

Two languages are called tock. The small one here is experimental: a program takes one JSON value and gives one back. The other compiles
Solana contracts and counting rules, and is what [`cargo install`](start.md) gives you. Each part below says which one it is for.

## In your code

For the small language. It needs Node 22.3 or later, or a browser. One file, no dependencies.

```sh
npm i https://tock.tickerz.com/js/tock-0.1.0.tgz
```

```js
import { run, test, primer } from "@tickerz/tock";

const rule = `
example {"total": 62, "items": 4} -> 0
example {"total": 20, "items": 3} -> 9
fn main(order) {
  if order["total"] >= 50 { return 0 }
  return 5 + 2 * (order["items"] - 1)
}`;

(await test(rule)).ok;                        // true: both examples came out right
await run(rule, { total: 20, items: 3 });     // 9
```

In a browser or Deno with no install: `import { run } from "https://tock.tickerz.com/js/tock-0.1.0.js"`. A version never changes once it is out.

| | what it does |
|---|---|
| `run(program, input, { ms, mb })` | runs it in a thread of its own. 1,000 ms and 64 MB when you do not say |
| `test(program, limits)` | runs the examples written in it. Not ok when one is wrong, or when there are none |
| `check(program)` | whether it can be read, without running it |
| `runSync(program, input)` | runs it right here, with no limit on time or memory. Only for programs you trust |
| `kind(source)` | `"program"`, `"rule"` or `"contract"` |
| `primer` | the language on one page, for your model's prompt |

What goes wrong is a `TockError` with a `reason`: `syntax`, `stopped`, `time` or `memory`.

**What a program cannot do.** The language has no word for a file, a network, a clock or a random number. A program stops after about 3
million steps, 400 calls inside each other, a text of 4 million characters or an answer of 5 million values. Numbers are whole, up to 9
quadrillion. A browser cannot limit memory, so there only the other limits hold. This is not an audited sandbox: a program somebody
hostile wrote still belongs in a process you can lose.

## In your agent

`https://tock.tickerz.com/mcp` is an MCP server with no key and no account. In Claude Code:

```sh
claude mcp add --transport http tock https://tock.tickerz.com/mcp
```

In Cursor and most others:

```json
{ "mcpServers": { "tock": { "url": "https://tock.tickerz.com/mcp" } } }
```

| tool | what it does |
|---|---|
| `learn_tock` | the small language on one page |
| `run_tock` | runs a program on one input |
| `check_tock` | any `.tock` file: runs a program's examples, compiles a contract to Rust or says which line is wrong, puts a rule in plain English with its hash |

## From any language

```sh
curl https://tock.tickerz.com/api/run -H 'Content-Type: application/json' \
  -d '{"program": "fn main(n) { return n * 2 }", "input": 21}'
```

It answers `{"ok":true,"answer":42}`, or `{"ok":false,"reason":"stopped","error":"..."}`. `POST /api/check` with `{"source": "..."}` does
what `check_tock` does. [OpenAPI](https://tock.tickerz.com/openapi.json).

A program can be 64 KB, an input 256 KB, an answer 1 MB, and it stops after a second. When the server is full it answers 429. It is free and
has no promise of being up, so an app that depends on it should run the package instead. What you send is run and dropped: we do not store it or log it.

## On every push

```yaml
- uses: actions/checkout@v7
- uses: tickerzhq/tock@main
```

It reads every `.tock` file and puts each error on its line. Contracts and rules go through the same compiler as `tock check`. Programs of
the small language run their examples. `with: { path: programs }` reads one folder. Pin a commit instead of `main` if a new check should not
turn your build red by itself. It downloads this whole repository, about 70 MB.

<!-- site: group=Start order=3 title="Use it in your code" -->
