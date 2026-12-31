"use client";

import { useState } from "react";
import type { Rates } from "@/lib/switch-rates";

const LABELS = ["No dictionary", "Original dictionary", "Updated dictionary"];

function Range({ label, says, max, value, set }: { label: string; says: string; max: number; value: number; set: (n: number) => void }) {
  return (
    <label className="grid gap-1 text-small text-ink-2">
      <span className="flex justify-between gap-4">{label}<b className="font-medium text-ink">{says}</b></span>
      <input type="range" min={0} max={max} value={value} aria-valuetext={says} onChange={(e) => set(Number(e.target.value))} className="h-11 w-full" />
    </label>
  );
}

/** How far a dictionary carries two groups after some of their members switch sides, on every setting that was run. */
export default function Switch({ generations, percentages, rates }: Rates) {
  const [mix, setMix] = useState(percentages.indexOf(50)), [step, setStep] = useState(generations.length - 1);
  const [none, original, updated] = rates[mix][step];
  return (
    <figure data-switch className="m-0 mb-12 grid gap-6 border-y border-line-strong py-6 md:grid-cols-2 md:gap-12">
      <div className="grid content-start gap-4">
        <Range label="Members who switch" says={`${percentages[mix]}%`} max={percentages.length - 1} value={mix} set={setMix} />
        <Range label="Generations later" says={generations[step].toLocaleString("en-US")} max={generations.length - 1} value={step} set={setStep} />
      </div>
      <div className="grid content-start gap-4">
        <p className="m-0 text-small text-ink-2">Trips completed out of 100</p>
        <div className="grid gap-3" aria-live="polite" aria-atomic="true">
          {[none, original, updated].map((v, i) => (
            <div key={LABELS[i]} className="grid gap-1">
              <span className="flex justify-between text-body text-ink">{LABELS[i]}<b className="font-medium tabular-nums">{Math.round(v)}</b></span>
              <span aria-hidden="true" className="block h-2 bg-[var(--overlay-hover)]"><span className="block h-full origin-left bg-[var(--text-primary)] transition-transform" style={{ transform: `scaleX(${v / 100})` }} /></span>
            </div>
          ))}
        </div>
        <figcaption className="text-body text-ink-2">{step === 0 ? "Nobody has switched yet." : original < none ? "They do better without the original dictionary." : "The original dictionary still helps."}</figcaption>
      </div>
    </figure>
  );
}
