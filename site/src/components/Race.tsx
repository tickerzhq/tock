"use client";

import { useState } from "react";
import race from "@/generated/race.json";

type Id = keyof typeof race.languages;
type Row = Partial<Record<Id, number>>;
type Measure = keyof typeof race.measures;
const LANGUAGES: Record<Id, string> = race.languages;
const FEW = 6;
const EVEN = 1.05;
const day = new Date(`${race.date}T00:00:00Z`).toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" });
const micro = (v: number) => v.toFixed(v < 1 ? 3 : v < 10 ? 2 : 1);
const whole = (v: number) => Math.round(v).toLocaleString("en-US");
const bytes = (v: number) => (v < 1024 * 1024 ? `${whole(v / 1024)} KB` : `${v < 10 * 1024 * 1024 ? (v / 1024 / 1024).toFixed(1) : whole(v / 1024 / 1024)} MB`);
/** `than`: how tock compares with the first when it is not first. */
const MEASURES: Record<Measure, { name: string; unit: string; show: (v: number) => string; than: (times: string) => string }> = {
  time: { name: "Speed", unit: "microseconds per input", show: micro, than: (n) => `tock takes ${n} as long` },
  start: { name: "Start-up", unit: "milliseconds to start, answer once and end", show: (v) => v.toFixed(1), than: (n) => `tock takes ${n} as long` },
  memory: { name: "Memory", unit: "at its peak, for one answer", show: (v) => (v < 1024 ? `${whole(v)} KB` : v < 10240 ? `${(v / 1024).toFixed(1)} MB` : `${whole(v / 1024)} MB`), than: (n) => `tock needs ${n} as much` },
  build: { name: "Build time", unit: "milliseconds from clean. Languages that run their source are not here", show: whole, than: (n) => `tock takes ${n} as long` },
  program: { name: "Program size", unit: "without a runtime it needs", show: bytes, than: (n) => `tock is ${n} the size` },
  shipped: { name: "Size with its runtime", unit: "all it needs on a plain Linux", show: bytes, than: (n) => `tock is ${n} the size` },
  tokens: { name: "Tokens to write it", unit: "tokens, all 14 programs", show: whole, than: (n) => `tock needs ${n} as many` },
  lines: { name: "Lines to write it", unit: "lines, all 14 programs", show: whole, than: (n) => `tock needs ${n} as many` },
};
const isMeasure = (id: string): id is Measure => id in MEASURES;
const times = (r: number) => {
  const n = r < 10 ? r.toFixed(1).replace(/\.0$/, "") : String(Math.round(r));
  return n === "2" ? "twice" : `${n} times`;
};
const ordinal = (n: number) => `${n}${n % 100 > 10 && n % 100 < 14 ? "th" : (["th", "st", "nd", "rd"][n % 10] ?? "th")}`;

/** Where tock stands, win or lose, in one or two sentences. */
function standing(row: Row, order: Id[], than: (times: string) => string): string {
  const place = order.indexOf("tock") + 1, first = order[0], name = LANGUAGES[place === 1 ? order[1] : first];
  const r = place === 1 ? row[order[1]]! / row.tock! : row.tock! / row[first]!;
  const where = `tock is ${ordinal(place)} of ${order.length}.`;
  if (r < EVEN) {
    const level = order.filter((id) => id !== "tock" && Math.max(row[id]!, row.tock!) / Math.min(row[id]!, row.tock!) < EVEN).map((id) => LANGUAGES[id]);
    return `${where} It is level with ${new Intl.ListFormat("en-US").format(level)}.`;
  }
  return place === 1 ? `${where} ${name} is next.` : `${where} ${name} is first, and ${than(times(r))}.`;
}

/** Every language of the benchmark on every measure, the ones tock loses with the rest. */
export default function Race({ source }: { source: { href: string; label: string } }) {
  const [pick, setPick] = useState<string>("time");
  const [all, setAll] = useState(false);
  const measure = isMeasure(pick) ? pick : "time", { unit, show, than } = MEASURES[measure];
  const row: Row = isMeasure(pick) ? race.measures[pick] : race.tasks[pick as keyof typeof race.tasks];
  const order = (Object.keys(row) as Id[]).sort((a, b) => row[a]! - row[b]!);
  const shown = all ? order : order.filter((id, i) => i < FEW || id === "tock");
  const most = Math.max(...shown.map((id) => row[id]!));
  return (
    <div className="border-t border-line-strong">
      <div className="flex flex-wrap items-center justify-between gap-x-6 border-b border-line py-1">
        <label className="flex min-h-11 min-w-0 max-w-full items-center gap-2 text-small text-ink-2">
          Compare
          <select value={pick} onChange={(e) => setPick(e.target.value)}
            className="min-h-11 min-w-0 max-w-full cursor-pointer border-0 bg-page font-sans text-small font-medium text-ink pointer-coarse:text-(length:--step-input)">
            <optgroup label="All 14 programs">
              {Object.entries(MEASURES).map(([id, m]) => <option key={id} value={id}>{m.name}</option>)}
            </optgroup>
            <optgroup label="Speed on one program">
              {Object.keys(race.tasks).map((id) => <option key={id} value={id}>{id}</option>)}
            </optgroup>
          </select>
        </label>
        <span className="text-small text-ink-3">{unit}{pick === "time" ? ", geometric mean" : ""}</span>
      </div>
      <ol id="race-rows" className="m-0 grid list-none gap-0 p-0">
        {shown.map((id) => {
          const mine = id === "tock";
          return (
            <li key={id} className="grid min-h-11 grid-cols-[1.25rem_minmax(0,7.5rem)_minmax(0,1fr)_4.25rem] items-center gap-x-2 border-b border-line sm:grid-cols-[1.75rem_13rem_minmax(0,1fr)_5rem] sm:gap-x-4">
              <span className="font-mono text-label tabular-nums text-ink-3">{1 + order.filter((o) => row[o]! < row[id]!).length}</span>
              <span className={mine ? "font-medium text-ink" : "text-ink-2"}>{LANGUAGES[id]}</span>
              <span aria-hidden="true" className="h-3 rounded-r-[4px] sm:h-3.5 motion-safe:transition-[width] motion-safe:duration-300"
                style={{ width: `${Math.max(0.4, (100 * row[id]!) / most)}%`, background: mine ? "var(--mark-socket)" : "color-mix(in oklab, var(--text-tertiary) 70%, var(--surface-page))" }} />
              <span className={`text-right font-mono text-code tabular-nums ${mine ? "text-ink" : "text-ink-2"}`}>{show(row[id]!)}</span>
            </li>
          );
        })}
      </ol>
      <button type="button" aria-expanded={all} aria-controls="race-rows" onClick={() => setAll(!all)}
        className="min-h-11 cursor-pointer border-0 bg-transparent p-0 font-sans text-small font-medium text-ink underline decoration-line-strong underline-offset-4">
        {all ? `Show the first ${FEW}` : `Show all ${order.length}`}
      </button>
      <p aria-live="polite" className="m-0 pt-4 text-lede text-ink">{standing(row, order, than)}</p>
      <p className="m-0 mt-2 max-w-[68ch] text-small text-ink-2">
        Less is better in every list. tock’s compiler was worked on with these 14 programs in view. On {race.fresh.programs} others, C is {race.fresh.times} times as fast. {day}, {race.machine}.
      </p>
      <a href={source.href} className="mt-1 inline-flex min-h-11 items-center text-small">{source.label}</a>
    </div>
  );
}
