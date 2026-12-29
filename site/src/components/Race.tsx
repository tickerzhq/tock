"use client";

import { useState } from "react";
import race from "@/generated/race.json";

type Id = keyof typeof race.all;
const ALL = "all";
const EVEN = 1.05;
const NAMES = Object.fromEntries(race.languages.map((l) => [l.id, l.name])) as Record<Id, string>;
const day = new Date(`${race.date}T00:00:00Z`).toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" });
const times = (r: number) => {
  const n = r < 10 ? r.toFixed(1).replace(/\.0$/, "") : String(Math.round(r));
  return n === "2" ? "twice" : `${n} times`;
};

/** Where tock stands, win or lose, in one sentence. */
function standing(us: Record<Id, number>): string {
  const [first, second] = (Object.keys(us) as Id[]).sort((a, b) => us[a] - us[b]);
  if (first === "tock") return us[second] / us.tock < EVEN ? `tock and ${NAMES[second]} are level.` : `tock is the fastest. ${NAMES[second]} takes ${times(us[second] / us.tock)} as long.`;
  const r = us.tock / us[first];
  return r < EVEN ? `tock and ${NAMES[first]} are level.` : `${NAMES[first]} is the fastest. tock takes ${times(r)} as long.`;
}

/** Five languages on the same programs. Every task is here, and the ones tock loses are in the list with the rest. */
export default function Race({ source }: { source: { href: string; label: string } }) {
  const [task, setTask] = useState(ALL);
  const us: Record<Id, number> = race.tasks.find((t) => t.id === task)?.us ?? race.all;
  const slowest = Math.max(...Object.values(us));
  const rows = [...race.languages].sort((a, b) => us[a.id as Id] - us[b.id as Id]);
  return (
    <div className="border-t border-line-strong">
      <div className="flex flex-wrap items-center justify-between gap-x-6 border-b border-line py-1">
        <label className="flex min-h-11 min-w-0 max-w-full items-center gap-2 text-small text-ink-2">
          Program
          <select value={task} onChange={(e) => setTask(e.target.value)}
            className="min-h-11 min-w-0 max-w-full cursor-pointer border-0 bg-page font-sans text-small font-medium text-ink pointer-coarse:text-(length:--step-input)">
            <option value={ALL}>all 14</option>
            {race.tasks.map((t) => <option key={t.id} value={t.id}>{t.id}</option>)}
          </select>
        </label>
        <span className="text-small text-ink-3">microseconds per input{task === ALL ? ", geometric mean" : ""}</span>
      </div>
      <ol className="m-0 grid list-none gap-0 p-0">
        {rows.map(({ id, name, version }) => {
          const mine = id === "tock", v = us[id as Id];
          return (
            <li key={id} className="grid min-h-14 grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 border-b border-line py-2.5 sm:grid-cols-[11rem_minmax(0,1fr)_4rem] sm:gap-6 sm:py-0">
              <span className={mine ? "font-medium text-ink" : "text-ink-2"}>{name}{version ? <span className="ml-2 hidden text-label text-ink-3 sm:inline">{version}</span> : null}</span>
              <span aria-hidden="true" className="order-last col-span-2 h-3 rounded-r-[4px] sm:order-none sm:col-span-1 sm:h-4 motion-safe:transition-[width] motion-safe:duration-300"
                style={{ width: `${(100 * v) / slowest}%`, background: mine ? "var(--mark-socket)" : "color-mix(in oklab, var(--text-tertiary) 70%, var(--surface-page))" }} />
              <span className={`text-right font-mono text-code tabular-nums ${mine ? "text-ink" : "text-ink-2"}`}>{v.toFixed(v < 1 ? 3 : 2)}</span>
            </li>
          );
        })}
      </ol>
      <p aria-live="polite" className="m-0 pt-5 text-lede text-ink">{standing(us)}</p>
      <p className="m-0 mt-2 max-w-[68ch] text-small text-ink-2">
        One AI wrote every program. {day}, {race.machine}.
      </p>
      <a href={source.href} className="mt-1 inline-flex min-h-11 items-center text-small">{source.label}</a>
    </div>
  );
}
