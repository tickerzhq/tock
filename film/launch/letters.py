#!/usr/bin/env python3
"""The letters of the launch film: the outlines of the site's own three fonts as straight lines, and how pairs of letters sit together.
   python3 film/launch/letters.py   writes letters.json again. Needs fontTools."""
import json, math, pathlib
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.basePen import decomposeQuadraticSegment
from fontTools.ttLib import TTFont

HERE = pathlib.Path(__file__).parent
FONTS = ["Marcellus-400", "Geist-400", "GeistMono-400"]
CHARS = [chr(c) for c in range(33, 126)] + ["×"]  # the cross stands where "~" would
EM, FINE = 2048, 0.35  # units an em, and how far a line may stand from its curve


def lines(glyphs, name, k):
    pen, out, at, first = DecomposingRecordingPen(glyphs), [], None, None
    glyphs[name].draw(pen)
    def to(p):
        nonlocal at
        a, b = [round(v * k) for v in at], [round(v * k) for v in p]
        if a[1] != b[1]: out.extend([a[0], -a[1], b[0], -b[1]])
        at = p
    for op, args in pen.value:
        if op == "moveTo": at = first = args[0]
        elif op == "lineTo": to(args[0])
        elif op == "closePath": to(first)
        elif op == "qCurveTo":
            for c, p in decomposeQuadraticSegment(args):
                a = at
                bend = math.hypot(a[0] - 2 * c[0] + p[0], a[1] - 2 * c[1] + p[1]) * k
                n = max(1, math.ceil(math.sqrt(bend / (4 * FINE))))
                for i in range(1, n + 1):
                    u = i / n
                    to(tuple((1 - u) ** 2 * a[j] + 2 * u * (1 - u) * c[j] + u * u * p[j] for j in (0, 1)))
        else: raise SystemExit(f"{op} is not a line this film knows")
    return out


def pairs(font, names, k):
    """Kerning, from the font's own table. The first lookup that knows a pair decides it."""
    out = {}
    if "GPOS" not in font: return out
    table = font["GPOS"].table
    for i in sorted({i for f in table.FeatureList.FeatureRecord if f.FeatureTag == "kern" for i in f.Feature.LookupListIndex}):
        done = set()
        for sub in table.LookupList.Lookup[i].SubTable:
            if sub.LookupType == 9: sub = sub.ExtSubTable
            if sub.LookupType != 2: continue
            for a, left in enumerate(names):
                if left not in sub.Coverage.glyphs: continue
                for b, right in enumerate(names):
                    if (a, b) in done: continue
                    if sub.Format == 1:
                        hit = [r for r in sub.PairSet[sub.Coverage.glyphs.index(left)].PairValueRecord if r.SecondGlyph == right]
                        if not hit: continue
                        value = hit[0].Value1
                    else: value = sub.Class1Record[sub.ClassDef1.classDefs.get(left, 0)].Class2Record[sub.ClassDef2.classDefs.get(right, 0)].Value1
                    done.add((a, b))
                    if value and getattr(value, "XAdvance", 0): out[(a, b)] = out.get((a, b), 0) + round(value.XAdvance * k)
    return out


made = []
for f in FONTS:
    font = TTFont(HERE / f"../../site/src/fonts/static/{f}.woff")
    k, cmap, glyphs = EM / font["head"].unitsPerEm, font.getBestCmap(), font.getGlyphSet()
    names = [cmap[ord(c)] for c in CHARS]
    kern = [0] * len(names) ** 2
    for (a, b), v in pairs(font, names, k).items(): kern[a * len(names) + b] = v
    made.append({"font": f, "lines": [lines(glyphs, n, k) for n in names], "wide": [round(font["hmtx"][n][0] * k) for n in names], "space": round(font["hmtx"][cmap[32]][0] * k), "kern": kern if any(kern) else []})
    print(f, sum(len(l) // 4 for l in made[-1]["lines"]), "lines,", sum(v != 0 for v in kern), "pairs")
(HERE / "letters.json").write_text(json.dumps(made, separators=(",", ":")) + "\n")
