# Takes the weights of Kokoro-82M (Apache 2.0) out of its onnx file and writes them as whole numbers, in 2^20ths, for speak.tock.
#   python weights.py kokoro.onnx voices.bin out/ [voice ...]     the film's two voices if none is named. Then: out/weights.bin, 4 bytes a number, and out/weights.txt, a line for each: name, first, how many
# No number is worked out here beyond turning a table on its side, rounding, and dividing by pi.
import sys, math, re, numpy as np, onnx
from onnx import numpy_helper as nh
m = onnx.load(sys.argv[1]); I = {i.name: nh.to_array(i) for i in m.graph.initializer}; N = {n.name: n for n in m.graph.node}; out = {}
def put(name, a, scale=2**20): out[name] = np.round(np.asarray(a, np.float64) * scale).astype(np.int64).reshape(-1)
def of(node, k): return I[N[node].input[k]]
def bias(name, b): put(name + ".b", b, 2**16)
def conv(name, node):  # [out, in, taps] to [out, taps, in]
    w = of(node + "/Conv", 1); put(name + ".w", w.transpose(0, 2, 1)); n = N[node + "/Conv"]; bias(name, I[n.input[2]] if len(n.input) > 2 else np.zeros(w.shape[0]))
def up(name, node):  # [in, out, taps] to [out, taps, in]
    w = of(node + "/ConvTranspose", 1); put(name + ".w", w.transpose(1, 2, 0)); bias(name, of(node + "/ConvTranspose", 2))
def pool(name, node): w = of(node + "/ConvTranspose", 1); put(name + ".w", w); bias(name, of(node + "/ConvTranspose", 2))
def dense(name, node):  # x times W, turned to W times x
    put(name + ".w", of(node + "/MatMul", 1).T); bias(name, of(node + "/Add", 0))
def style(name, node): put(name + ".w", of(node + "/fc/Gemm", 1)); bias(name, of(node + "/fc/Gemm", 2))
def even(name, node): put(name + ".w", of(node + "/LayerNormalization", 1), 2**16); bias(name, of(node + "/LayerNormalization", 2))
def memory(name, node):
    W, R, B = (of(node + "/LSTM", k) for k in (1, 2, 3))
    for d, s in enumerate("fg"): put(f"{name}.{s}.w", W[d]); put(f"{name}.{s}.r", R[d]); bias(f"{name}.{s}", B[d][:1024] + B[d][1024:])
E, D, G = "/encoder", "/decoder/decoder", "/decoder/decoder/generator"; A = E + "/bert/encoder/albert_layer_groups.0/albert_layers.0"
for a, b in (("word", "word"), ("kind", "token_type"), ("place", "position")): put("bert." + a, I[f"encoder.bert.embeddings.{b}_embeddings.weight"], 2**16)
even("bert.norm", E + "/bert/embeddings/LayerNorm"); dense("bert.in", E + "/bert/encoder/embedding_hidden_mapping_in")
for a, b in (("q", "attention/query"), ("k", "attention/key"), ("v", "attention/value"), ("o", "attention/dense"), ("f", "ffn"), ("h", "ffn_output")): dense("bert." + a, f"{A}/{b}")
even("bert.norm1", A + "/attention/LayerNorm"); even("bert.norm2", A + "/full_layer_layer_norm"); dense("bert.out", E + "/bert_encoder")
P = E + "/predictor"
for k in range(3): memory(f"d{k}", f"{P}/text_encoder/lstms.{2*k}"); style(f"d{k}.norm", f"{P}/text_encoder/lstms.{2*k+1}")
memory("dl", P + "/lstm"); dense("dp", P + "/duration_proj/linear_layer"); memory("shared", E + "/shared")
def block(name, node):
    for k in "12": style(f"{name}.norm{k}", f"{node}/norm{k}"); conv(f"{name}.conv{k}", f"{node}/conv{k}")
    if node + "/conv1x1/Conv" in N: conv(name + ".past", node + "/conv1x1")
    if node + "/pool/ConvTranspose" in N: pool(name + ".pool", node + "/pool")
for a, b in (("pitch", "F0"), ("loud", "N")):
    for k in range(3): block(f"{a}.{k}", f"{E}/{b}.{k}")
    conv(a + ".out", f"{E}/{b}_proj")
put("text.word", I["encoder.text_encoder.embedding.weight"], 2**16)
for k in range(3): conv(f"t{k}", f"{E}/text_encoder/cnn.{k}/cnn.{k}.0"); even(f"t{k}.norm", f"{E}/text_encoder/cnn.{k}/cnn.{k}.1")
memory("tl", E + "/text_encoder/lstm"); conv("past", D + "/asr_res/asr_res.0"); conv("p2", D + "/F0_conv"); conv("l2", D + "/N_conv")
block("m", D + "/encode")
for k in range(4): block(f"m{k}", f"{D}/decode.{k}")
put("throat.w", of(G + "/m_source/l_linear/MatMul", 1)); bias("throat", of(G + "/m_source/l_linear/Add", 0))
win = of(G + "/STFT", 2).astype(np.float64); t = 2 * np.pi * np.outer(np.arange(11), np.arange(20)) / 20; put("cos", np.cos(t) * win); put("sin", -np.sin(t) * win)
def ripple(name, node):
    for k in range(3):
        for i in "12":
            conv(f"{name}.{k}.conv{i}", f"{node}/convs{i}.{k}"); style(f"{name}.adain{i}.{k}", f"{node}/adain{i}.{k}")
            a = I[f"{node[1:].replace('/', '.')}.alpha{i}.{k}"].astype(np.float64); put(f"{name}.alpha{i}.{k}", a / math.pi); put(f"{name}.alpha{i}.{k}.over", 1 / a, 2**16)
for k in range(2): conv(f"h{k}", f"{G}/noise_convs.{k}"); ripple(f"hr{k}", f"{G}/noise_res.{k}"); up(f"u{k}", f"{G}/ups.{k}")
for k in range(6): ripple(f"r{k}", f"{G}/resblocks.{k}")
conv("o", G + "/conv_post"); put("back.w", I["decoder.decoder.generator.stft.istft.stft.inverse_basis"].transpose(1, 2, 0) * 256); bias("back", np.zeros(1)); put("seam", I["decoder.decoder.generator.stft.istft.stft.window_sum"])
V = np.load(sys.argv[2])
for v in sys.argv[4:] or ("af_heart", "am_michael"): put("voice." + v, V[v].reshape(-1, 256), 2**16)
at = 0
with open(sys.argv[3] + "/weights.bin", "wb") as f, open(sys.argv[3] + "/weights.txt", "w") as g:
    for n, a in out.items(): assert np.abs(a).max() < 2**31, n; f.write(a.astype("<i4").tobytes()); g.write(f"{n} {at} {len(a)}\n"); at += len(a)
used = sum(len(a) for n, a in out.items() if not n.startswith(("voice.", "cos", "sin", "seam", "back"))); print(at, "numbers,", used, "of the network")
