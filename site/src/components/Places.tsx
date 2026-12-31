"use client";

import { useState } from "react";
import race from "@/generated/race.json";

type Id = keyof typeof race.languages;
type Measure = keyof typeof race.measures;
const LANGUAGES: Record<Id, string> = race.languages;
/** What each column measures, and a short name for a phone. A screen reader hears the short name and then the full one. */
const COLUMNS: [Measure, string, string][] = [
  ["time", "Speed", ""], ["tokens", "Tokens", "Tok"], ["start", "Start-up", "Start"], ["memory", "Memory", "Mem"],
  ["shipped", "Shipped", "Ship"], ["build", "Build", ""], ["lines", "Lines", ""], ["program", "Program", "Prog"],
];
/** Every language's place on every measure. Two that measure the same share a place. A language with no build step has none there. */
const PLACE = Object.fromEntries(COLUMNS.map(([m]) => {
  const row: Partial<Record<Id, number>> = race.measures[m];
  return [m, Object.fromEntries((Object.keys(row) as Id[]).map((id) => [id, 1 + Object.values(row).filter((v) => v < row[id]!).length]))];
})) as Record<Measure, Partial<Record<Id, number>>>;
const LAST = Object.keys(LANGUAGES).length;

export default function Places({ source }: { source: { href: string; label: string } }) {
  const [by, setBy] = useState<Measure>("time");
  const order = (Object.keys(LANGUAGES) as Id[]).sort((a, b) => (PLACE[by][a] ?? LAST + 1) - (PLACE[by][b] ?? LAST + 1) || LANGUAGES[a].localeCompare(LANGUAGES[b]));
  return (
    <div>
      <table data-places className="w-full table-fixed border-separate border-spacing-x-0.5 border-spacing-y-0.5 text-small md:border-spacing-x-1">
        <caption className="sr-only">The place of each language on eight measures. Pick a measure to sort by it.</caption>
        <thead>
          <tr>
            <th scope="col" className="w-[23%] p-0 text-left font-normal text-ink-3 md:w-[22%]">Language</th>
            {COLUMNS.map(([m, name, short]) => (
              <th key={m} scope="col" aria-sort={m === by ? "ascending" : undefined} className="p-0 font-normal">
                <button type="button" onClick={() => setBy(m)}
                  className={`min-h-11 w-full cursor-pointer whitespace-nowrap border-0 border-b-2 bg-transparent p-0 font-sans text-label max-md:tracking-tight md:text-small ${m === by ? "border-ink text-ink" : "border-transparent text-ink-2 hover:text-ink"}`}>
                  {short ? <><span className="md:hidden">{short}<span className="sr-only">, {name}</span></span><span className="max-md:hidden">{name}</span></> : name}
                </button>
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {order.map((id) => {
            // A phone has room for the language, not for what it runs on.
            const mine = id === "tock", [name, on] = LANGUAGES[id].split(" on ");
            return (
              <tr key={id} data-language={id}>
                <th scope="row" className={`truncate p-0 pr-2 text-left ${mine ? "font-medium text-ink" : "font-normal text-ink-2"}`}>{name}{on ? <span className="max-md:sr-only"> on {on}</span> : null}</th>
                {COLUMNS.map(([m]) => {
                  const place = PLACE[m][id];
                  // The top three are solid. The rest fade with the place, and never so light that the number is hard to read.
                  const top = place !== undefined && place <= 3, solid = !place ? 0 : top ? 92 : Math.round(4 + (30 * (LAST - place)) / (LAST - 4));
                  return (
                    <td key={m} className="h-8 p-0 text-center font-mono text-code tabular-nums md:h-9"
                      style={{ background: place ? `color-mix(in oklab, var(${mine ? "--mark-socket" : "--mark-piece"}) ${solid}%, var(--surface-page))` : undefined, color: top ? "var(--surface-page)" : "var(--text-primary)" }}>
                      {place ?? <span className="sr-only">none</span>}
                    </td>
                  );
                })}
              </tr>
            );
          })}
        </tbody>
      </table>
      <p className="m-0 mt-4 max-w-[68ch] text-small text-ink-2">Solid is a place in the top three. A gap under Build is a language that runs its source, with nothing to build. tock’s compiler was worked on with these programs in view.</p>
      <a href={source.href} className="mt-1 inline-flex min-h-11 items-center text-small">{source.label}</a>
    </div>
  );
}
