# The launch films

Three films with words, 1920 by 1080, 60 frames a second, with sound.

- **talk**, about four minutes. tock tells its own story in its own voice: two networks with no words, a stranger, dots, grammar, a compiler, a song,
  then the numbers and what is wrong with them. The voice is computed in tock too: [../speak](../speak/README.md).
- **numbers**, 58 seconds. How fast and how short tock is beside 22 other languages, what its compiler refuses, and how the film was
  made. It follows the order of the film the [Blood](https://blood-lang.org) language launched with: a character, the name on water,
  numbers one at a time, a joke, a proof, a plain card. The drawing, the words, the music and the numbers are ours.
- **evolve**, 51 seconds. How a language with no words came to be: two networks agree on a signal, a stranger learns it, other
  models write programs in marks, one rewrites tock three times, a grammar appears, it is compiled, and the loop goes on.

```sh
node film/make.mjs --film numbers                       # film/out/numbers.mp4. About a second of one core a frame
node film/make.mjs --film evolve --width 320 --fps 15   # a small one, to look at the motion
node film/make.mjs --film evolve --at 6400,26000        # single moments, as pictures
```

- **[kit.tock](kit.tock) is a library written in tock.** Letters from their outlines, clay stones and the mark lit by a lamp, water, a
  camera with a shutter, a band and the room it plays in. A film is the kit and a file of scenes. In every film the mark talks:
  its two pieces part and light comes out. In talk they open as far as the voice is loud.
- **What is not tock.** tock is compiled through Rust. `../film.rs` joins the strips, `ffmpeg` packs them and sets the loudness. The
  letters are Marcellus, Geist and Geist Mono (SIL Open Font License); `letters.py` turns the site's font files into lines.
- **No number is typed.** `program.mjs` puts them in front of the program and stops if a claim no longer holds. Colors are the site's tokens.
  - Speed and tokens: [race.json](race.json), the geometric mean of 14 programs, as [the race](../../bench/compiler/hand/wide/README.md) stood when the film was made. It has been run again since. tock there is the
    experimental compiler of `bench/`, tuned with these programs in view, and one AI wrote every program in every language.
  - Talk was recorded again after tock's later build passed Zig and tied C: it reads [race-talk.json](race-talk.json), the race on Dec 29 2026 with
    how fast each language starts, how much memory it takes, and the ten programs written after the tuning, where C is twice as fast.
  - The hacks: [docs/exploits](../../docs/exploits), rewritten in the dialect you install. Near misses that still compile are in `gaps/`.
  - The signal and the stranger: [round.json](../round.json), one recorded round of the live loop.
  - Programs in marks: [bench/wordless](../../bench/wordless/README.md) and [bench/nested](../../bench/nested/README.md). The rewrite: [bench/teach](../../bench/teach/README.md),
    where a rule file went from 269 to 123 tokens. The learners there solved every task in every version, so it shows shorter, not easier.
  - 325 times: [bench/compiler](../../bench/compiler/README.md), the same programs compiled and interpreted, on Dec 25 2026.
  - Programs tried and kept: `loop.json`, read from labs.tickerz.com/api/runs on the day it names. "Kept" counts rewrites the loop adopted.
- **What evolve does not show.** These are separate experiments on one language, told in the order they ran. The two networks are not
  the models that wrote the programs, and no single mind did all of it.
