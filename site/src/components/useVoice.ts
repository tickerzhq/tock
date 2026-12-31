"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { RATE, WIDE, type Who } from "@/lib/voice";
import type { Asked } from "./voice.worker";

/** Thousandths of a second from one knock to the next, and how long a knock rings. */
const BEAT = 170, RING = 0.5;
/** The mouths drawn, the shut one and the widest first, so there is something to move between soon. */
const MOUTHS = [0, WIDE, WIDE / 2, WIDE / 4, (WIDE * 3) / 4];
const SIZE = 384;

type Said = { who: Who; open: number; size: number; pixels: Uint8ClampedArray<ArrayBuffer> } | { turned: boolean; sound: Float32Array<ArrayBuffer> } | { error: string };
export type Line = { who: Who; signs: boolean[] };

/**
 * Two marks that can talk. Their pictures and their knocks are made here, by the tock program in run/voice.tock, once they are
 * near the window. Until then the page shows a still of each. `say` moves the mouths and, when asked, makes the sound.
 */
export function useVoice() {
  const box = useRef<HTMLDivElement>(null), faces = useRef<(HTMLCanvasElement | null)[]>([null, null]);
  const drawn = useRef(new Map<string, ImageData>()), knocks = useRef<(Float32Array<ArrayBuffer> | undefined)[]>([]);
  const audio = useRef<AudioContext | null>(null), frame = useRef(0), worker = useRef<Worker | null>(null);
  const [ready, setReady] = useState(false), [spoken, setSpoken] = useState<{ who: Who; sign: number } | null>(null);

  const draw = useCallback((who: Who, open: number) => {
    const face = faces.current[who]?.getContext("2d");
    const near = MOUTHS.filter((m) => drawn.current.has(`${who} ${m}`)).sort((a, b) => Math.abs(a - open) - Math.abs(b - open))[0];
    if (face && near !== undefined) face.putImageData(drawn.current.get(`${who} ${near}`)!, 0, 0);
  }, []);

  useEffect(() => {
    const seen = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      seen.disconnect();
      const works = new Worker(new URL("./voice.worker.ts", import.meta.url), { type: "module" }), ask = (a: Asked) => works.postMessage(a);
      worker.current = works;
      works.onmessage = ({ data }: MessageEvent<Said>) => {
        // the stills stay, and the lights still work without a voice
        if ("error" in data) return console.error(`voice: ${data.error}`);
        if ("sound" in data) knocks.current[data.turned ? 1 : 0] = data.sound;
        else drawn.current.set(`${data.who} ${data.open}`, new ImageData(data.pixels, data.size, data.size));
        if (knocks.current[0] && knocks.current[1] && [0, 1].every((who) => drawn.current.has(`${who} 0`) && drawn.current.has(`${who} ${WIDE}`))) {
          setReady((was) => { if (!was) { draw(0, 0); draw(1, 0); } return true; });
        }
      };
      for (const turned of [false, true]) ask({ knock: { turned, n: RATE * RING } });
      for (const open of MOUTHS) for (const who of [0, 1] as const) ask({ picture: { who, open, size: SIZE } });
    }, { threshold: 0.1 });
    if (box.current) seen.observe(box.current);
    return () => { seen.disconnect(); worker.current?.terminate(); cancelAnimationFrame(frame.current); void audio.current?.close(); };
  }, [draw]);

  const say = useCallback((lines: Line[], aloud: boolean) => {
    if (!ready) return;
    cancelAnimationFrame(frame.current);
    void audio.current?.close();
    audio.current = null;
    // a breath between one speaker and the next
    const signs = lines.flatMap(({ who, signs }, l) => signs.map((turned, sign) => ({ who, sign, turned, at: (l * (signs.length + 3) + sign) * BEAT })));
    if (aloud) {
      const out = new AudioContext({ sampleRate: RATE });
      audio.current = out;
      const [high, low] = knocks.current.map((k) => { const b = out.createBuffer(1, k!.length, RATE); b.copyToChannel(k!, 0); return b; });
      for (const s of signs) {
        const hit = out.createBufferSource();
        hit.buffer = s.turned ? low : high;
        hit.playbackRate.value = s.who ? 0.76 : 1;
        hit.connect(out.destination);
        hit.start(out.currentTime + 0.05 + s.at / 1000);
      }
    }
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches, began = performance.now() + (aloud ? 50 : 0);
    const move = (now: number) => {
      const t = now - began, on = signs.find((s) => t >= s.at && t < s.at + BEAT);
      setSpoken((was) => (was?.who === on?.who && was?.sign === on?.sign ? was : on ? { who: on.who, sign: on.sign } : null));
      const u = on ? (t - on.at) / BEAT : 1, open = still ? 0 : WIDE * (u < 0.3 ? u / 0.3 : (1 - u) / 0.7);
      for (const who of [0, 1] as const) draw(who, on?.who === who ? open : 0);
      if (t < signs[signs.length - 1].at + BEAT) frame.current = requestAnimationFrame(move);
      else { draw(0, 0); draw(1, 0); setSpoken(null); }
    };
    frame.current = requestAnimationFrame(move);
  }, [draw, ready]);

  return { box, faces, ready, spoken, say, size: SIZE };
}
