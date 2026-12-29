# The film

There are two. This one has no words. [launch/](launch/README.md) says in English how tock compares, how it talks and what the loop tries.

23.5 seconds, 1920 by 1080, with no words in it but the address at the end. Two small networks agree on a signal nobody
gave them. A stranger can't read it. After four examples it can.

```sh
node film/make.mjs                       # out/tock.mp4, 60 frames a second. Slow: about 10 seconds of one core a frame
node film/make.mjs --width 320 --fps 15  # a small one in about a minute, to look at the motion
node film/make.mjs --at 5000,19200       # single moments, as pictures in out/
```

It needs `rustc`, `ffmpeg` and Node 22.18 or newer.

- **One program draws it.** `film.tock` gets a time and a strip of a row, and gives back colors. It holds the camera, the
  light, the shadows, the wall and the shapes. It uses whole numbers only, and no library. The same program gives the
  sound: struck stone, one strike where a mark closes.
- **What is not tock.** tock is compiled through Rust. `film.rs` joins the strips into frames. `ffmpeg` packs them and sets
  the loudness. The letters of the address are Geist (SIL Open Font License), kept in `font.json` as a table of distances.
- **What it shows happened.** `round.json` is one round of the loop that runs at labs.tickerz.com, with the loop's own
  record of it. `round.mjs` makes it again from its seed with the loop's code, and `bench/test/film.test.mjs` fails if it differs.
  1. Eight lights, the signal cut for them, and what the partner heard: 4 lights wrong, then 2, 1 and 0.
  2. 64 things it never practised on. A mark closes when the partner names that thing right: 0, 14, 40, 64.
  3. A stranger, trained the same way with another partner: 0 of 64. The four small marks at the left are the examples.
     After each one it gets 0, 0, 6 and then 64.
  4. One mark for each round the loop had run, in the largest full disk that is not more than the count.
- **What it does not show.** Each round starts with new networks. What the loop keeps between rounds is its shorter
  programs, not one mind that grows.
