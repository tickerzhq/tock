# @tickerz/tock

A small language an AI can write and your app can run. A program takes one JSON value and gives one back. It has no files, network, clock or
randomness, so the same input gives the same answer every time. One file, no dependencies.

```sh
npm i https://tock.tickerz.com/js/tock-0.1.0.tgz
```

```js
import { run } from "@tickerz/tock";
await run("fn main(n) { return n * 2 }", 21); // 42
```

[Every function and limit](https://tock.tickerz.com/docs/use). The language is experimental: an AI redesigned it for itself, and
[how that went](https://tock.tickerz.com/research) is written down. It is not the tock that compiles Solana contracts.

`tock.js` is written by `site/scripts/package.mjs` from the interpreter and `api.js`. Edit `api.js`, never `tock.js`.
