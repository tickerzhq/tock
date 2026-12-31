"use client";

import { useEffect, useRef, useState, type PointerEvent } from "react";
import { quiet } from "@/components/ui/button";
import { STROKES, strokePath } from "@/lib/marks";
import { census, gather, talk, type Population as Crowd } from "@/lib/population";

const PATHS = STROKES.map(strokePath);
const pressed = (bits: number) => PATHS.filter((_, i) => (bits >> i) & 1).join("");
const any = () => 1 + Math.floor(Math.random() * 1e9);

/** A wall of agents, a tablet each, each with its own mark for one thing, talking to their neighbors until few languages are left.
 *  The tablets are written to directly: a round changes hundreds of them three times a second. */
export default function Population() {
  const field = useRef<HTMLDivElement>(null), crowd = useRef<Crowd | null>(null), mine = useRef(0);
  const [now, setNow] = useState({ agents: 0, languages: 0, yours: 0 }), [paused, setPaused] = useState(false), [seed, setSeed] = useState(0);

  const show = () => {
    const c = crowd.current, el = field.current;
    if (!c || !el) return;
    const { languages, most, speakers } = census(c);
    c.knows.forEach(([bits], i) => {
      const cell = el.children[i] as HTMLElement | undefined;
      if (!cell) return;
      const kind = mine.current && bits === mine.current ? "basalt" : bits === most && speakers.get(most)! > 1 ? "clay" : "bone";
      if (cell.dataset.bits !== String(bits)) { cell.dataset.bits = String(bits); cell.querySelector("path")!.setAttribute("d", pressed(bits)); }
      if (cell.dataset.kind !== kind) cell.dataset.kind = kind;
    });
    setNow({ agents: c.knows.length, languages, yours: mine.current ? speakers.get(mine.current) ?? 0 : 0 });
  };

  // As many agents as fit, on tablets large enough to read.
  useEffect(() => {
    const el = field.current!;
    const settle = () => {
      const w = el.clientWidth, size = w < 600 ? 56 : w < 1100 ? 72 : 80, wide = Math.max(5, Math.floor(w / size)), tall = w < 600 ? 7 : 6;
      if (crowd.current?.wide === wide && crowd.current.tall === tall) return;
      const c = (crowd.current = gather(wide, tall, seed || any()));
      mine.current = 0;
      el.style.gridTemplateColumns = `repeat(${wide}, minmax(0, 1fr))`;
      el.replaceChildren(...c.knows.map(() => { const s = document.createElement("span"); s.className = "tablet"; s.innerHTML = '<svg viewBox="-1.7 -1.7 3.4 3.4"><path/></svg>'; return s; }));
      if (matchMedia("(prefers-reduced-motion: reduce)").matches) { for (let i = 0; i < 40; i++) talk(c); setPaused(true); }
      show();
    };
    crowd.current = null;
    settle();
    const size = new ResizeObserver(settle);
    size.observe(el);
    return () => size.disconnect();
  }, [seed]);

  useEffect(() => {
    if (paused) return;
    let seen = true;
    const here = new IntersectionObserver(([e]) => { seen = e.isIntersecting; });
    here.observe(field.current!);
    const t = setInterval(() => { if (!seen || document.hidden || !crowd.current) return; talk(crowd.current); show(); }, 320);
    return () => { clearInterval(t); here.disconnect(); };
  }, [paused]);

  /** The agents at `x`, `y` and those beside them hear only the visitor's mark. */
  const teach = (x: number, y: number) => {
    const c = crowd.current;
    if (!c) return;
    if (!mine.current) { const { speakers } = census(c); let m = 0; do m = 1 + Math.floor(Math.random() * 255); while (speakers.has(m)); mine.current = m; }
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (x + dx >= 0 && x + dx < c.wide && y + dy >= 0 && y + dy < c.tall) c.knows[(y + dy) * c.wide + x + dx] = [mine.current];
    show();
  };
  const touch = (e: PointerEvent) => {
    const c = crowd.current, b = field.current!.getBoundingClientRect();
    if (c && (e.type !== "pointermove" || e.buttons & 1)) teach(Math.floor(((e.clientX - b.left) / b.width) * c.wide), Math.floor(((e.clientY - b.top) / b.height) * c.tall));
  };

  return (
    <div className="border-t border-line-strong pt-6" data-population>
      <div ref={field} aria-hidden="true" onPointerDown={touch} onPointerMove={touch} className="grid min-h-[24rem] cursor-pointer select-none touch-pan-y content-start overflow-hidden" />
      <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 pt-6">
        <p className="m-0 text-lede text-ink">{now.languages ? `${now.languages} ${now.languages === 1 ? "language" : "languages"} left among ${now.agents} agents.${now.yours ? ` ${now.yours} speak yours.` : ""}` : "\u00a0"}</p>
        <div className="flex flex-wrap gap-2">
          <button type="button" className={quiet} onClick={() => teach(Math.floor((crowd.current?.wide ?? 2) / 2), Math.floor((crowd.current?.tall ?? 2) / 2))}>Teach them yours</button>
          <button type="button" className={quiet} onClick={() => setPaused(!paused)}>{paused ? "Play" : "Pause"}</button>
          <button type="button" className={quiet} onClick={() => { setSeed(any()); setPaused(false); }}>Start over</button>
        </div>
      </div>
    </div>
  );
}
