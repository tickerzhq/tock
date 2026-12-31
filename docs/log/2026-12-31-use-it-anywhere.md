# 2026-12-31: tock in other people's code

Sami asked for a place where tock can be used in other people's code and agents.

- **The interpreter an AI wrote is now a package** (`js/`): one file, no dependencies, installed from tock.tickerz.com. Every program runs in a
  thread of its own with a limit on time and memory.
- **A thread was not enough.** A text doubled 28 times and then split ended the whole Node process from inside the thread, because V8 will not
  make a list that long. The package limits a text to 4 million characters and an answer to 5 million values, and `package.test.mjs` runs
  that program and others like it.
- **An MCP server, two HTTP addresses and a GitHub Action** use the same package and the site's own compiler. Nothing sent is stored.
- `/use` shows one shipping rule in all four, and its last box really sends the order.

Next: the package on npm.
