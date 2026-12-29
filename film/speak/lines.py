# Turns script.json into what speak.tock reads: every line as sounds, and when each word starts.
#   python lines.py kokoro.onnx voices.bin out/    needs onnx, onnxruntime and kokoro-onnx (which brings espeak for the sounds)
# Writes out/lines.txt for speak, and out/lines.json for voice.mjs. The word times come from the reference network, as does out/ref.wav,
# the same script spoken by it, to compare with. None of its sound is in the film.
import json, os, sys, wave
import numpy as np, onnx, onnxruntime as ort
from kokoro_onnx.tokenizer import Tokenizer
HERE, (net, voices, out) = os.path.dirname(os.path.abspath(__file__)), sys.argv[1:4]
model = onnx.load(net); model.graph.output.append(onnx.helper.make_empty_tensor_value_info("/encoder/Clip_output_0"))
run, tok, styles = ort.InferenceSession(model.SerializeToString(), providers=["CPUExecutionProvider"]), Tokenizer(), np.load(voices)
WHO, bare = {"tock": "af_heart", "stranger": "am_michael"}, lambda w: w.strip(",.:")
at, said, sound = 400, [], []

def words(text, sounds, edge):
    """Each word's start and end. The sounds sometimes run two small words together, as in "in the": such a pair shares its time."""
    spans, start = [], None
    for i, c in enumerate(sounds + " "):
        if c != " ": start = edge[i + 1] if start is None else start
        elif start is not None: spans.append((round(start), round(edge[i + 1]))); start = None
    text, found, j = text.split(), [], 0
    while len(found) < len(text):
        i, (a, b), left = len(found), spans[j], len(text) - len(found) - (len(spans) - j)
        if left > 0 and i + 1 < len(text) and text[i][-1] not in ",.:" and " " not in tok.phonemize(f"{bare(text[i])} {bare(text[i + 1])}", "en-us").strip():
            mid = round(a + (b - a) * len(text[i]) / len(text[i] + text[i + 1])); found += [(a, mid), (mid, b)]
        else: found.append((a, b))
        j += 1
    assert j == len(spans), text
    return [[w, a, b] for w, (a, b) in zip(text, found)]

def notes(sounds, song, beat=10):
    """A tune for a line: [half steps as a piano numbers them, beats of ten fortieths of a second] for each syllable. The vowel starts on the beat and
    takes what the sounds before the next vowel leave of it. Gives four numbers for each sound: frames, hertz in 65536ths, whether it has a voice, whether a note starts."""
    vowels, heads, i = "eiɪʊæɚuaɔəʌ", [], 0
    while i < len(sounds):
        if sounds[i] in vowels:
            j = i + 1
            while j < len(sounds) and sounds[j] in "ːɪ": j += 1
            heads.append((i, j)); i = j
        else: i += 1
    assert len(heads) == len(song), f"{len(heads)} vowels and {len(song)} notes"
    lasts = [8] + [1 if c in "ˈˌ ,." else 3 if c in "zsvfð" else 2 for c in sounds] + [8]; high, starts = [song[0][0]] * len(lasts), {a + 1 for a, _ in heads}
    for k, ((a, b), (note, beats)) in enumerate(zip(heads, song)):
        end = heads[k + 1][0] if k + 1 < len(heads) else len(sounds); left = beats * beat - (sum(lasts[b + 1 : end + 1]) if k + 1 < len(heads) else 0); last = min(6, left // 3) if sounds[b - 1] == "ɪ" else left // 2
        lasts[a + 1 : b + 1] = [left] if b - a == 1 else [left - last, last]
        for i in range(a + 1, len(lasts)): high[i] = note
    return [n for i, c in enumerate(" " + sounds + " ") for n in (lasts[i], round(65536 * 440 * 2 ** ((high[i] - 69) / 12)), int(c not in "sfkh"), int(i in starts))]

for line in json.load(open(f"{HERE}/script.json")):
    sounds = tok.phonemize(line["text"], "en-us"); ids = tok.tokenize(sounds)
    heard, frames = run.run(None, {"tokens": [[0, *ids, 0]], "style": styles[WHO[line["who"]]][len(ids)], "speed": np.array([1.0], np.float32)})
    heard, frames = heard.reshape(-1), np.array(frames).reshape(-1)
    edge, ms = np.concatenate([[0], np.cumsum(frames)]) * len(heard) / frames.sum() / 24, round(len(heard) / 24)
    song = notes(sounds, line["notes"]) if "notes" in line else []
    if song: # a song keeps its own time, and the reference doesn't know the tune: its sound is left out of ref.wav
        frames = np.array(song[::4]); heard = np.zeros(int(frames.sum()) * 600, np.float32); edge, ms = np.concatenate([[0], np.cumsum(frames)]) * 25, len(heard) // 24
    said.append({"id": line["id"], "voice": WHO[line["who"]], "tokens": [0, *ids, 0], "song": song, "at": at, "ms": ms, "words": [[w, at + a, at + b] for w, a, b in words(line["text"], sounds, edge)]})
    sound += [heard, np.zeros(line["gap"] * 24, np.float32)]; at += ms + line["gap"]
os.makedirs(out, exist_ok=True)
json.dump(said, open(f"{out}/lines.json", "w"))
open(f"{out}/lines.txt", "w").write("".join(f'{l["id"]} {l["voice"]} {" ".join(map(str, l["tokens"]))}{" / " + " ".join(map(str, l["song"])) if l["song"] else ""}\n' for l in said))
with wave.open(f"{out}/ref.wav", "w") as f: f.setparams((1, 2, 24000, 0, "NONE", "")); f.writeframes((np.concatenate(sound) * 32000).astype(np.int16).tobytes())
print(f"{len(said)} lines, {at / 1000:.1f} s")
