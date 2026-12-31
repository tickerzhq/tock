# tock's voice

A neural network that turns text into speech, computed in tock. It speaks the narration of [the film "talk"](../launch/README.md),
and it sings.

- **speak.tock** is the whole network: attention, memory cells, convolutions, the throat (nine waves at the pitch and its multiples)
  and the turn from frequencies back into sound. Every number is a whole number: tock has no fractions. 81,142,712 weights.
- **The weights and the design are not ours.** They are [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M), Apache 2.0.
  `weights.py` writes them as whole numbers. The film uses two of its voices, `af_heart` and `am_michael`. The weights are not in this repository.
- **What is not tock.** tock is compiled through Rust. `speak.rs` holds the numbers between steps and works nothing out itself.
  `lines.py` has [espeak](https://github.com/espeak-ng/espeak-ng) turn letters into sounds, and asks the original network when each word starts.
  `voice.mjs` sets the lines on the beat and makes them equally loud.
- **How close it is.** On the line it was checked with, the sound follows the original's with a correlation of 0.985.
- **How slow it is.** About half a minute of one core for a second of speech.
- **The song.** `script.json` gives "Daisy Bell" (Harry Dacre, 1892) its notes. The network still decides how each sound is made; the notes decide
  how long it lasts and how high it is (`do_sing`). An IBM 704 at Bell Labs sang the same song in 1961, the
  [earliest known recording of a computer singing](https://www.loc.gov/programs/national-recording-preservation-board/recording-registry/descriptions-and-essays).

```sh
# kokoro.onnx and voices.bin: the release files of github.com/thewh1teagle/kokoro-onnx
python film/speak/weights.py kokoro.onnx voices.bin w/
python film/speak/lines.py kokoro.onnx voices.bin out/          # needs onnx, onnxruntime, kokoro-onnx
node film/speak/build.mjs                                       # film/out/speak
film/out/speak w/ out/lines.txt out/ 4                          # 4 lines at a time, about 700 MB each
node film/speak/voice.mjs out/lines.json out/ w/weights.txt     # film/launch/voice.json and film/out/voice.raw
node film/make.mjs --film talk
```
