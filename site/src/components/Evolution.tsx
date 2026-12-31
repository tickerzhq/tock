import type { ReactNode } from "react";
import record from "@/generated/evolution.json";
import Tablet from "./Tablet";
import Versions from "./Versions";

export type Step = { id: string; when: string; title: string; line: string };

const EIGHT = [7, 6, 5, 4, 3, 2, 1, 0];

/** The same eight lights as the listener had them, one row for each time the film's round was asked: red is wrong. */
function Practice() {
  const { thing, heard } = record.practice;
  return (
    <div className="grid max-w-xl gap-2 md:gap-2.5">
      {heard.map((h, i) => {
        const missed = EIGHT.filter((k) => ((h ^ thing) >> k) & 1).length;
        return (
          <div key={i} className="grid grid-cols-[minmax(0,1fr)_5rem] items-center gap-4">
            <div aria-hidden="true" className="grid grid-cols-8 gap-1.5 md:gap-2.5">
              {EIGHT.map((k) => <span key={k} className="light" data-on={(h >> k) & 1} data-wrong={((h ^ thing) >> k) & 1 || undefined} />)}
            </div>
            <span className="text-small tabular-nums text-ink-2">{missed ? `${missed} wrong` : "All right"}</span>
          </div>
        );
      })}
    </div>
  );
}

/** A program in marks, and what each mark does. */
function Program({ signs, says }: { signs: number[]; says: string[] }) {
  return (
    <ol className={`m-0 grid list-none gap-x-2 gap-y-5 p-0 ${signs.length > 3 ? "grid-cols-4 md:grid-cols-7" : "max-w-md grid-cols-3"}`}>
      {signs.map((bits, i) => (
        <li key={i} className="grid content-start gap-2 text-center text-small text-ink-2 [overflow-wrap:anywhere]">
          <Tablet bits={bits} kind={i % 2 ? "clay" : "bone"} className="w-full" />
          {says[i]}
        </li>
      ))}
    </ol>
  );
}

/** Two bars to scale. The compiled one is a hair, two pixels wide where its true width is less. */
function Speed() {
  const { compiled, interpreted } = record.speed;
  return (
    <div className="grid gap-6">
      {[["Read line by line", interpreted, "var(--border-strong)"], ["Compiled", compiled, "var(--mark-socket)"]].map(([name, us, look]) => (
        <div key={name}>
          <p className="m-0 mb-2 flex justify-between gap-4 text-small text-ink-2">{name}<span className="font-mono text-code tabular-nums text-ink">{us} µs</span></p>
          <div aria-hidden="true" className="h-3 min-w-0.5" style={{ background: look, width: `${(100 * Number(us)) / interpreted}%` }} />
        </div>
      ))}
    </div>
  );
}

const SHOWS: Record<string, ReactNode> = {
  practice: <Practice />, short: <Program {...record.short} />, versions: <Versions />, long: <Program {...record.long} />, speed: <Speed />,
};

/** How the language came to be. Each step shows the thing itself, read from the kept runs by scripts/run.mjs. */
export default function Evolution({ steps, source }: { steps: Step[]; source: { href: string; label: string } }) {
  return (
    <div>
      <ol className="m-0 list-none p-0">
        {steps.map((s) => (
          <li key={s.id} data-step={s.id} className="grid gap-6 border-t border-line py-8 md:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] md:gap-12 md:py-10 lg:gap-20">
            <div>
              <p className="m-0 text-small text-ink-3">{s.when}</p>
              <h3 className="m-0 mt-2 font-display text-section font-normal">{s.title}</h3>
              <p className="m-0 mt-3 max-w-[40ch] text-body text-ink-2">{s.line}</p>
            </div>
            <div className="min-w-0">{SHOWS[s.id]}</div>
          </li>
        ))}
      </ol>
      <a href={source.href} className="inline-flex min-h-11 items-center text-small">{source.label}</a>
    </div>
  );
}
