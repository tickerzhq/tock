# The mark is a program, and a card for every page, Dec 28 2026

The mark is a disk cut once into two pieces that fit, a T and its socket. `brand/mark.tock` draws it in whole numbers, and every icon, the header, the share cards and the pictures in `brand/` use its answer. The interpreter and the compiled program must draw the same thing or `npm test` fails. The language's six kinds of value each have a cut of their own, shown on `/built`.

It replaces `fn` on a teal tile, which stayed behind when the site turned to carved stone. How it was chosen, with the scores it got and the marks that beat it, is in `site/DESIGN.md`.

Every page but a shared program now shares a carved object and its headline. A lesson's card also says which lesson it is to a reader who can't see it.

The home page now runs programs. "Change the logo." opens on `brand/mark.tock`: edit a number and the mark redraws, in a worker in the reader's browser, on the interpreter the model wrote for its own redesign of the language (`g1b`, not the shipped `.shi` dialect). Two smaller programs sit beside it. A program that never ends is stopped, and a mistake keeps the last drawing. `site/scripts/run.mjs` writes the programs, their answers and the interpreter, and `npm test` fails when they are stale.

Labs shared one picture for every page: a screenshot of the site before its redesign, with tock's old name on it. Each of its five pages now has its own card, a manifest and Tickerz's blue icon, which tickerz.com took on Dec 25 and Labs had missed.

Under it the home page races five languages: tock, Blood, Rust, Go and TypeScript on the same 14 programs, one task or all of them. `bench/compiler/hand/results.json` is the only source, `site/scripts/run.mjs` copies it into the page, and a test fails when the headline stops being true of the newest timing. On Dec 28 tock beat TypeScript and was behind Go, Rust and Blood. On Dec 29 it passed Go: 0.129 microseconds an input against 0.191, with Rust at 0.112 and Blood at 0.100. The compiler got 2.1 times as fast on these tasks on the first day and 1.6 times on the second; `bench/compiler/README.md` says how.

Later on Dec 29 the race grew to 23 languages and eight measures (`bench/compiler/hand/wide`). In that run tock takes 0.097 microseconds an input: third, behind C at 0.077 and Zig at 0.079, ahead of Blood at 0.103 and Rust at 0.120. In the five-language run, timed apart, it is 0.096 against 0.100 for Blood and 0.112 for Rust. It is 19th of 23 in the size of a program and 10th of 16 in build time, and the page shows those too.

Under the race the page shows the loop at labs.tickerz.com, live (Dec 29): its biggest saving so far, 102 characters down to 55 on that day, one disk for each of its last 32 rounds, and the counts. The server reads the feed at most every two minutes, and shows a dated copy when the feed does not answer.

Codex found three faults in review, fixed Dec 29. The compiler gave a wrong answer when a function kept in a variable, a parameter or a list changed the list a loop was reading. Leaving a program in the runner did not stop it. A deeply nested answer could break the page.

`film/` is a 39 second film for X, made from the same files: the mark's program run once for each number it shows, the race with tock's earlier time and its new one, and one rewrite from the loop on labs.tickerz.com. `film/README.md` says how to render it.
