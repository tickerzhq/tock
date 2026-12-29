# The launch film

50 seconds, 1920 by 1080, 60 frames a second. What tock is, how fast and how short it is beside 22 other languages, how two
networks learn a signal with no words, and what the loop has tried.

```sh
node film/make.mjs --film launch                       # film/out/launch.mp4. About 1.5 seconds of one core a frame
node film/make.mjs --film launch --width 320 --fps 15  # a small one, to look at the motion
node film/make.mjs --film launch --at 6400,26000       # single moments, as pictures
```

- **One program draws it.** `film.tock` gets a time and a strip of a row, and gives back colors. The same program makes the
  sound: a drum, a bass, struck clay and wood, 120 beats a minute. tock is compiled through Rust; `../film.rs` joins the strips and `ffmpeg` packs them.
- **No number is typed.** `program.mjs` puts them in front of the program and stops if a claim no longer holds.
  - Speed and tokens: [wide.json](../../bench/compiler/hand/wide/wide.json), the geometric mean of 14 programs. tock there is the
    experimental compiler of `bench/`, tuned with these programs in view, and one AI wrote every program in every language.
    The lead over Blood is 6% there and 4% in [the run of five languages](../../bench/compiler/hand/README.md), and tock is the faster of the two on 8 of the 14 programs.
  - The signal and the stranger: [round.json](../round.json), one recorded round of the live loop.
  - Programs tried and kept: `loop.json`, read from labs.tickerz.com/api/runs on the day it names. "Kept" counts rewrites the loop adopted.
- **The letters** are Marcellus and Geist (SIL Open Font License), kept as tables of distances. `letters.mjs` makes the big ones again.
