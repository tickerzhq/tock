"use client";

import { useRef, useState } from "react";
import { compiler } from "@/lib/compiler";
import type { Repair } from "@/lib/types";
import Inline from "./Inline";

type Hack = Repair & { id: string; name: string; amount: string; year: string; what: string };
type Said = { ok: boolean; text: string };
const refused = (h: Hack): Said => ({ ok: false, text: h.says });

/** A hack's program as it was, refused, and as it is repaired, built. Both are compiled in the browser when a reader asks. */
export default function Fix({ hacks }: { hacks: Hack[] }) {
  const [id, setId] = useState(hacks[0].id), [mended, setMended] = useState(false), [said, setSaid] = useState<Said | null>(refused(hacks[0]));
  const asked = useRef(0);
  const hack = hacks.find((h) => h.id === id)!, src = mended ? hack.fixed : hack.broken, turned = new Set(mended ? hack.good : hack.bad);

  const show = async (h: Hack, repaired: boolean) => {
    const my = ++asked.current;
    setId(h.id); setMended(repaired); setSaid(null);
    let next: Said;
    try {
      const r = await compiler().compile(repaired ? h.fixed : h.broken, false);
      const lines = r.ok ? r.rust.trimEnd().split("\n").length : 0;
      next = r.ok ? { ok: true, text: `Built in ${r.ms < 1 ? "under 1" : Math.round(r.ms)} ms. ${lines} lines of Rust.` }
        : { ok: false, text: r.diags.find((d) => d.severity === "error")?.rendered.trimEnd() ?? "The compiler refused it." };
    } catch {
      next = { ok: false, text: "The compiler could not start in this browser." };
    }
    if (my === asked.current) setSaid(next);
  };

  return (
    <div className="grid grid-cols-1 gap-6 border-t border-line-strong lg:grid-cols-12">
      <div className="min-w-0 lg:col-span-7">
        <div className="flex items-center justify-between gap-x-4 border-b border-line py-1">
          <label className="flex min-h-11 min-w-0 items-center gap-2 text-small text-ink-2">
            Hack
            <select value={id} onChange={(e) => void show(hacks.find((h) => h.id === e.target.value)!, false)}
              className="min-h-11 min-w-0 max-w-full cursor-pointer border-0 bg-page font-sans text-small font-medium text-ink pointer-coarse:text-(length:--step-input)">
              {hacks.map((h) => <option key={h.id} value={h.id}>{h.name}, {h.year}: {h.amount}</option>)}
            </select>
          </label>
          <button type="button" onClick={() => void show(hack, !mended)}
            className="min-h-11 shrink-0 cursor-pointer rounded-control border-0 bg-ink px-5 font-sans text-small font-medium text-page">
            {mended ? "Break it" : "Fix it"}
          </button>
        </div>
        {/* A program wider than the screen scrolls inside its own box, by touch or by keyboard. */}
        <pre data-program tabIndex={0} aria-label={`${hack.name} in tock, ${mended ? "repaired" : "as it was"}`} className="m-0 overflow-x-auto py-4 font-mono text-label leading-relaxed text-ink-2">
          <code className="grid w-max min-w-full">
            {src.split("\n").map((line, i) => (
              <span key={i} data-turned={turned.has(i) || undefined}
                className={`min-h-[1lh] border-l-2 pr-4 pl-3 ${!turned.has(i) ? "border-transparent" : mended ? "border-(--mark-piece) bg-raised text-ink" : "border-error bg-raised text-ink"}`}>
                {line}
              </span>
            ))}
          </code>
        </pre>
      </div>
      <div className="grid min-w-0 content-start gap-4 lg:col-span-5 lg:pt-4">
        <p className="m-0 text-lede text-ink"><Inline text={mended ? hack.change : hack.what} /></p>
        <div role="status">
          <p className={`m-0 mb-2 font-display text-section ${said && !said.ok ? "text-error" : "text-ink"}`}>{!said ? "Compiling" : said.ok ? "It builds." : "Refused."}</p>
          {said?.ok ? <p className="m-0 text-small text-ink-2">{said.text}</p> : null}
        </div>
        {said && !said.ok ? <pre tabIndex={0} aria-label="What the compiler says" className="m-0 overflow-x-auto border-t border-line pt-3 font-mono lg:whitespace-pre-wrap text-label text-ink-2">{said.text}</pre> : null}
      </div>
    </div>
  );
}
