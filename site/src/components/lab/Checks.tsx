"use client";

import { useState } from "react";
import type { Decision, Decisions } from "@/lib/switch-rates";

const total = (rows: Decision[], how: keyof Decision["asked"]) => rows.reduce((n, r) => n + r.asked[how].length, 0);

function Asked({ name, trace, answer }: { name: string; trace: number[]; answer: number }) {
  return (
    <div>
      <p className="m-0 mb-2 flex justify-between text-body text-ink">{name}<b className="font-medium tabular-nums">{trace.length} questions</b></p>
      <ol className="m-0 flex list-none flex-wrap gap-1.5 p-0">{trace.map((x, i) => <li key={i} className={`rounded-tag border px-2 py-1 font-mono text-code tabular-nums ${x <= answer ? "border-line-strong text-ink" : "border-line text-ink-3"}`}>{x} {x <= answer ? "yes" : "no"}</li>)}</ol>
    </div>
  );
}

/** One recorded decision at a time: the questions it took from the last answer, beside the questions it took from nothing. */
export default function Checks({ groups }: { groups: Decisions[] }) {
  const [group, setGroup] = useState(0), [index, setIndex] = useState(0);
  const { task, rows } = groups[group], row = rows[index];
  return (
    <figure data-checks className="m-0 mb-12 grid gap-6 border-y border-line-strong py-6">
      <div className="grid gap-4 md:grid-cols-2 md:gap-12">
        <label className="grid gap-1 text-small text-ink-2">What changes
          <select value={group} onChange={(e) => { setGroup(Number(e.target.value)); setIndex(0); }} className="min-h-11 min-w-0 border-0 border-b border-line-strong bg-page font-sans text-body text-ink pointer-coarse:text-(length:--step-input)">
            {groups.map((g, i) => <option key={g.label} value={i}>{g.label}, {g.rows.length} decisions</option>)}
          </select>
        </label>
        <label className="grid gap-1 text-small text-ink-2">Decision
          <select value={index} onChange={(e) => setIndex(Number(e.target.value))} className="min-h-11 min-w-0 border-0 border-b border-line-strong bg-page font-sans text-body text-ink pointer-coarse:text-(length:--step-input)">
            {rows.map((r, i) => <option key={i} value={i}>{r.date}, {r.name}: {r.previous} to {r.answer}</option>)}
          </select>
        </label>
      </div>
      <p className="m-0 text-body text-ink-2">{task}</p>
      <div className="grid gap-6 md:grid-cols-2 md:gap-12" aria-live="polite">
        <Asked name="From the last answer" trace={row.asked.last} answer={row.answer} />
        <Asked name="From nothing" trace={row.asked.fresh} answer={row.answer} />
      </div>
      <figcaption className="text-body text-ink">Over all {rows.length} decisions: {total(rows, "last").toLocaleString("en-US")} questions from the last answer, {total(rows, "fresh").toLocaleString("en-US")} from nothing.</figcaption>
    </figure>
  );
}
