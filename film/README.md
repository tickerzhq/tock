# The launch film

39 seconds, 1920 by 1080. It opens on the logo's own program: someone changes a number and the logo redraws.

```sh
cd film && npm ci
npm run render        # data, then sound, then out/tock.mp4
npm run stills        # pictures of a few seconds into out/, to look at
```

It needs `ffmpeg` and Chrome.

- **The mark.** `data.mjs` runs `brand/mark.tock` once for every number the opening passes. No frame of it is drawn by hand or tweened.
- **The race.** The times are `bench/compiler/hand/results.json` through the home page's own copy, and tock's earlier time is `before.json`. Lanes fill in proportion to them, so the fastest language is home first. The film says Blood, Rust and Go are still ahead.
- **The rewrite.** `loop.json` is one reading of the live record at labs.tickerz.com, with the time it was read and the median minutes between its last 32 rounds. `data.mjs` stops unless both programs give the same answer on all 256 inputs. `node data.mjs --live` reads it again.
- **The sound.** `sound.mjs` writes it: struck wood, tuned to the logo's numbers. No samples and nothing to license.
- **The clock.** `src/beats.json` holds the scenes, and `src/timing.js` gives the picture and the sound the same times.
