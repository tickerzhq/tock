# Dec 29 2026: a launch film with words in it

- **Film.** `film/launch/` is a second film for X, 50 seconds with sound: one claim at a time, a number, and the language it is
  measured against. Then the signal with no words, and what the loop has tried. One tock program draws it and makes the sound.
  `node film/make.mjs --film launch`.
- **Numbers.** `film/launch/program.mjs` takes them from `wide.json`, `round.json` and `loop.json` and stops if a claim no longer
  holds. `bench/test/film.test.mjs` pins them. tock is the only one of the 23 languages in the top three for speed and for tokens: C and
  Zig are faster and the two longest, Python and Ruby are shorter and the two slowest.
- **Warm-up study.** Run again on a quieter machine (`wide/warm.json`). No place changes: it is not part of the ranking.
