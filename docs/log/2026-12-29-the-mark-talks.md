# Dec 29 2026: the mark talks, and how the language came to be

- **The mark talks.** On the home page the logo says the signal, one knock a sign, and a stranger that has learned it says it back.
  `site/run/voice.tock` draws both speakers and makes the knocks in the reader's browser, with the launch film's kit in front of it.
  `npm run voice` compiles it to WebAssembly; `scripts/voice.test.mjs` fails when the committed file is not that program.
- **How it came to be.** `Block::Evolve` in `site/web/home.shi`: five steps from a signal to a compiler. `scripts/run.mjs` reads every
  figure and program from the kept runs into `src/generated/evolution.json`.
- **Budget.** The home page may now be 9.25 screens tall on a desktop and 10.75 on a phone. It was 7.5 on both.
- **The scoreboard opens on the race.** `Block::Places` in `site/web/reading.shi`: every language's place on all eight measures, in one
  table that sorts by any of them. The places come from `src/generated/race.json`, and the ones tock loses are there too.
- **Fix a hack.** `/exploits` opens on `Block::Fix`: pick one of the eight, see the line the compiler refuses, press Fix it and the
  repair from `docs/exploits/fixed` builds in the reader's browser. `npm run sync` fails when a repair stops compiling.
- **The films are on the site.** `/built` opens on both, 3 MB each, loaded only when a reader presses play. `npm run films` makes the
  copies from the full renders and `scripts/films.test.mjs` fails when they are not the ones on record.
