"use client";

import { useRef, useState } from "react";
import { compiler } from "@/lib/compiler";
import Inline from "./Inline";

type Hack = { id: string; name: string; amount: string; year: string; what: string; hint: string; broken: string; bad: number };
type Turn = { misses: number[]; found: boolean; ms: number; took: number | null };
const TRIES = 3;
const seconds = (ms: number) => (ms < 60_000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.floor(ms / 60_000)} min ${Math.round((ms % 60_000) / 1000)} s`);
const quick = (ms: number) => (ms < 1 ? "under 1 ms" : `${Math.round(ms)} ms`);

/** Eleven programs, each with the line that lost the money in it. A reader taps a line, then the compiler reads the same program in their browser. */
export default function Spot({ hacks }: { hacks: Hack[] }) {
  const [at, setAt] = useState(-1), [turns, setTurns] = useState<Turn[]>([]), [misses, setMisses] = useState<number[]>([]), [copied, setCopied] = useState(false);
  const began = useRef(0), code = useRef<HTMLDivElement>(null);
  const hack = hacks[at], turn = turns[at], over = at >= hacks.length;
  const found = turns.filter((t) => t.found), first = found.filter((t) => t.misses.length === 0).length;

  const start = (i: number) => {
    setAt(i); setMisses([]); setCopied(false);
    if (i <= 0) setTurns([]);
    began.current = performance.now();
    if (i === 0) void compiler().compile(hacks[0].broken, false).catch(() => null); // so the first answer doesn't wait for it to load
  };
  const end = async (tried: number[], right: boolean) => {
    const place = at, ms = performance.now() - began.current;
    setTurns((all) => [...all.slice(0, place), { misses: tried, found: right, ms, took: null }]);
    try {
      const r = await compiler().compile(hack.broken, false);
      if (!r.ok) setTurns((all) => all.map((t, i) => (i === place ? { ...t, took: r.ms } : t)));
    } catch { /* the answer is on the page either way: only tock's own time is left out */ }
  };
  const pick = (line: number) => {
    if (turn || misses.includes(line)) return;
    if (line === hack.bad) return void end(misses, true);
    const tried = [...misses, line];
    setMisses(tried);
    if (tried.length === TRIES) void end(tried, false);
  };
  /** The arrow keys walk the lines, so Tab is one stop. */
  const walk = (e: React.KeyboardEvent) => {
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!by) return;
    e.preventDefault();
    const all = [...code.current!.querySelectorAll<HTMLButtonElement>("button")];
    all[Math.min(all.length - 1, Math.max(0, all.indexOf(document.activeElement as HTMLButtonElement) + by))]?.focus();
  };

  const button = "min-h-11 shrink-0 cursor-pointer rounded-control border-0 bg-ink px-5 font-sans text-small font-medium text-page";
  if (at < 0) return <button type="button" className={button} onClick={() => start(0)}>Start with {hacks[0].name}, {hacks[0].amount}</button>;

  if (over) {
    const mine = turns.reduce((n, t) => n + t.ms, 0), its = turns.every((t) => t.took !== null) ? turns.reduce((n, t) => n + t.took!, 0) : null;
    const said = `I found ${found.length} of the ${hacks.length} lines behind ${hacks.length} real crypto hacks in ${seconds(mine)}.${its === null ? "" : ` tock found all ${hacks.length} in ${quick(its)}.`} https://tock.tickerz.com/exploits#spot`;
    return (
      <div className="grid gap-6 border-t border-line-strong pt-6" role="status">
        <p className="m-0 font-display text-section text-ink">You found {found.length} of {hacks.length}{first ? `, ${first} on the first try` : ""}.</p>
        <p className="m-0 text-lede text-ink-2">You took {seconds(mine)}.{its === null ? "" : ` tock took ${quick(its)} for all ${hacks.length}, on this device.`}</p>
        <div className="flex flex-wrap gap-3">
          <a className={`${button} inline-flex items-center no-underline`} href={`https://x.com/intent/post?text=${encodeURIComponent(said)}`} rel="noopener">Post your score</a>
          <button type="button" className={button} onClick={() => navigator.clipboard.writeText(said).then(() => setCopied(true), () => setCopied(false))}>{copied ? "Copied" : "Copy it"}</button>
          <button type="button" className={button} onClick={() => start(0)}>Play again</button>
        </div>
      </div>
    );
  }

  const lines = hack.broken.split("\n"), left = TRIES - misses.length;
  const from = lines.findIndex((l) => l.trim() && !l.startsWith("declare_id!")); // the program's address says nothing about the hack
  return (
    <div className="grid grid-cols-1 gap-6 border-t border-line-strong lg:grid-cols-12">
      <div className="min-w-0 lg:col-span-7">
        <p className="m-0 flex min-h-13 items-center justify-between gap-4 border-b border-line text-small text-ink-2"><span>{hack.name}, {hack.year}</span><span>{at + 1} of {hacks.length}</span></p>
        <div ref={code} data-program role="group" aria-label={`${hack.name} in tock. Pick the line that lost the money.`} onKeyDown={walk} className="overflow-x-auto py-4 font-mono text-label text-ink-2">
          <div className="grid w-max min-w-full">
            {lines.map((line, i) => {
              if (i < from) return null;
              const bad = turn && i === hack.bad, missed = misses.includes(i);
              const look = `min-h-7 border-0 border-l-2 border-solid py-1 pr-4 pl-3 text-left font-mono text-label whitespace-pre ${bad ? "border-error bg-raised text-ink" : missed ? "border-line text-ink-3 line-through" : "border-transparent text-ink-2"}`;
              return !line.trim() || turn ? <span key={i} data-line={i} data-bad={bad || undefined} className={look}>{line || " "}</span>
                : <button key={i} data-line={i} type="button" tabIndex={i === from ? 0 : -1} aria-disabled={missed || undefined} onClick={() => pick(i)} className={`${look} cursor-pointer bg-transparent hover:bg-raised hover:text-ink focus-visible:bg-raised focus-visible:text-ink`}>{line}</button>;
            })}
          </div>
        </div>
      </div>
      {/* On a phone the answer stays at the bottom of the screen, under the line that was tapped. */}
      <div className="sticky bottom-0 grid min-w-0 content-start gap-3 border-t border-line-strong bg-page py-4 lg:top-20 lg:bottom-auto lg:col-span-5 lg:gap-4 lg:self-start lg:border-0">
        <p className="m-0 font-display text-section text-ink">{hack.amount}</p>
        <div role="status" className="grid gap-3">
          {!turn ? <>
            <p className="m-0 text-lede text-ink">{!misses.length ? "One line lost it. Pick the line." : `Not that one. ${left} ${left === 1 ? "try" : "tries"} left.`}</p>
            {misses.length ? <p className="m-0 text-small text-ink-2">Look for this: {hack.hint}.</p> : null}
          </> : <>
            <p className={`m-0 text-lede ${turn.found ? "text-ink" : "text-error"}`}>{turn.found ? `Found, in ${seconds(turn.ms)}.` : "It was the marked line."}{turn.took === null ? "" : ` tock took ${quick(turn.took)}.`}</p>
            <p className="m-0 text-small text-ink-2"><Inline text={hack.what} /></p>
          </>}
        </div>
        {turn ? <button type="button" className={`${button} justify-self-start`} onClick={() => start(at + 1)}>{at + 1 < hacks.length ? `Next: ${hacks[at + 1].name}, ${hacks[at + 1].amount}` : "Your score"}</button> : null}
      </div>
    </div>
  );
}
