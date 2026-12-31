"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import programs from "@/generated/run.json";
import { kinds } from "@/lib/tablet";
import CopyButton from "./CopyButton";
import Sign from "./Sign";
import { useTabs } from "./Tabs";

const IDS = programs.map((p) => p.id);
const TOOL = "min-h-11 cursor-pointer border-0 bg-transparent px-2 text-small sm:px-3 text-ink-2 hover:text-ink disabled:cursor-default disabled:text-ink-3";
/** A program that runs longer than this is stopped. */
const LIMIT = 4000;

type Result = { answer?: unknown; ms?: number; error?: string };
type Drawing = { side: number; cuts: Record<string, { piece: string; socket: string }> };

const isDrawing = (a: unknown): a is Drawing => {
  const d = a as Drawing | null;
  return typeof d?.side === "number" && !!d.cuts && typeof d.cuts === "object" && Object.values(d.cuts).every((c) => typeof c?.piece === "string" && typeof c?.socket === "string");
};

function Cut({ of, side, className }: { of: Drawing["cuts"][string]; side: number; className: string }) {
  return (
    <svg aria-hidden="true" viewBox={`0 0 ${side} ${side}`} className={`${className} overflow-visible`}>
      <path d={of.piece} fill="var(--mark-piece)" />
      <path d={of.socket} fill="var(--mark-socket)" />
    </svg>
  );
}

/** JSON with one item to a line, so a list of short lists stays short. */
const lay = (v: unknown) => {
  const line = JSON.stringify(v);
  if (line.length < 60 || typeof v !== "object" || !v) return line;
  const [open, close] = [line[0], line.at(-1)];
  const items = Array.isArray(v) ? v.map((x) => JSON.stringify(x)) : Object.entries(v).map(([k, x]) => `${JSON.stringify(k)}: ${JSON.stringify(x)}`);
  return `${open}\n  ${items.join(",\n  ")}\n${close}`;
};

/** The most disks drawn for one answer. */
const DISKS = 60;

/** What the program answered: the logo when it answers with a drawing, otherwise JSON and the same values in tock's cuts. */
function Answer({ answer }: { answer: unknown }) {
  if (!isDrawing(answer)) {
    const { first, count } = kinds(answer, DISKS);
    return (
      <div className="grid gap-6">
        <pre className="m-0 overflow-auto whitespace-pre-wrap font-mono text-code text-ink [overflow-wrap:anywhere]">{lay(answer)}</pre>
        <div>
          <h3 className="m-0 mb-3 text-label font-normal text-ink-3">The same answer, one disk a value</h3>
          <div data-tablet className="flex flex-wrap gap-1.5">
            {first.map((kind, i) => <Sign key={i} cut={kind} className="size-9" />)}
          </div>
          {count > DISKS ? <p className="m-0 mt-2 text-label text-ink-3">The first {DISKS} of {count.toLocaleString("en-US")}.</p> : null}
        </div>
      </div>
    );
  }
  const { mark, ...others } = answer.cuts;
  return (
    <div className="grid h-full content-center justify-items-center gap-8">
      {mark ? <Cut of={mark} side={answer.side} className="w-40 @[52rem]:w-56" /> : null}
      <ul className="m-0 flex list-none flex-wrap justify-center gap-4 p-0">
        {Object.entries(others).map(([name, cut]) => (
          <li key={name} className="grid justify-items-center gap-1 text-label text-ink-3">
            <Cut of={cut} side={answer.side} className="size-9" />
            {name}
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Programs of tock, run in the reader's browser on the interpreter an AI wrote for its own language. */
export default function Runner() {
  const [id, setId] = useState(IDS[0]);
  const program = programs.find((p) => p.id === id)!;
  const [source, setSource] = useState(program.source);
  const [result, setResult] = useState<Result>({ answer: program.answer });
  const [busy, setBusy] = useState(false);
  const worker = useRef<Worker | null>(null);
  const stop = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const wait = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const turn = useRef(0);
  const running = useRef(false);

  const end = useCallback(() => {
    clearTimeout(stop.current);
    worker.current?.terminate();
    worker.current = null;
    running.current = false;
  }, []);
  useEffect(() => () => { clearTimeout(wait.current); end(); }, [end]);

  const run = useCallback((text: string, input: unknown) => {
    clearTimeout(wait.current);
    // A program still going would hold up this one, so it is stopped.
    if (running.current) end();
    const mine = ++turn.current;
    running.current = true;
    setBusy(true);
    const done = (r: Result) => {
      if (mine !== turn.current) return;
      clearTimeout(stop.current);
      running.current = false;
      setBusy(false);
      // A wrong line keeps the last drawing on screen, under what went wrong.
      setResult((old) => (r.error ? { ...r, answer: old.answer } : r));
    };
    try {
      worker.current ??= new Worker(new URL("./run.worker.ts", import.meta.url), { type: "module" });
      worker.current.onmessage = ({ data }: MessageEvent<Result & { id: number }>) => { if (data.id === mine) done(data); };
      worker.current.onerror = () => { end(); done({ error: "This browser would not start the program." }); };
      worker.current.postMessage({ id: mine, source: text, input });
      stop.current = setTimeout(() => { end(); done({ error: "Stopped after 4 seconds." }); }, LIMIT);
    } catch {
      done({ error: "This browser would not start the program." });
    }
  }, [end]);

  const open = (next: string) => {
    const p = programs.find((x) => x.id === next)!;
    turn.current++;
    clearTimeout(wait.current);
    if (running.current) end();
    setBusy(false);
    setId(next);
    setSource(p.source);
    setResult({ answer: p.answer });
  };
  const tabs = useTabs(IDS, id, open);
  const { answer, error, ms } = result;

  return (
    <section aria-label="Run a program" className="stage @container">
      <div className="flex flex-wrap items-center justify-between border-b border-line bg-raised px-1 sm:px-3">
        <div {...tabs.list} aria-label="Program" className="flex min-w-0 flex-wrap">
          {programs.map((p) => (
            <button key={p.id} {...tabs.tab(p.id)}
              className="min-h-12 cursor-pointer border-0 border-b-2 border-transparent bg-transparent px-2.5 text-small font-medium text-ink-2 hover:text-ink aria-selected:border-brand aria-selected:text-brand-text sm:px-4">
              {p.title}
            </button>
          ))}
        </div>
        <div className="flex items-center py-1 pr-1 sm:gap-1 sm:pr-0">
          <button type="button" className={TOOL} disabled={source === program.source} onClick={() => open(id)}>reset</button>
          <CopyButton className={TOOL} text={source} label="program" />
          <button type="button" aria-busy={busy} onClick={() => run(source, program.input)}
            className="min-h-11 cursor-pointer rounded-control border-0 bg-brand px-4 text-small font-medium text-on-brand hover:bg-brand-hover">Run</button>
        </div>
      </div>
      <div {...tabs.panel(id)} className="grid @[52rem]:grid-cols-2">
        <div className="min-w-0 border-line outline-offset-[-2px] outline-brand-text has-[textarea:focus-visible]:outline-2 @[52rem]:border-r">
          <textarea aria-label={`${program.title}, the program`} value={source} spellCheck={false} autoCapitalize="off" autoCorrect="off" autoComplete="off" wrap="soft"
            onChange={(e) => {
              const text = e.target.value;
              setSource(text);
              clearTimeout(wait.current);
              wait.current = setTimeout(() => run(text, program.input), 250);
            }}
            onKeyDown={(e) => { if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) { e.preventDefault(); run(source, program.input); } }}
            className="block h-[9lh] w-full resize-none overflow-auto border-0 bg-transparent px-4 py-4 font-mono text-code leading-relaxed text-ink pointer-coarse:text-(length:--step-input) focus-visible:outline-none sm:px-5 @[52rem]:h-[18lh]" />
        </div>
        <div className="flex min-w-0 flex-col border-line @max-[52rem]:order-first @max-[52rem]:border-b ">
          {id === "logo" ? null : (
            <div className="border-b border-line px-4 py-3 sm:px-5">
              <h3 className="m-0 mb-1 text-label font-normal text-ink-3">Given</h3>
              <code className="font-mono text-code text-ink-2 [overflow-wrap:anywhere]">{JSON.stringify(program.input)}</code>
            </div>
          )}
          <div className="min-h-0 flex-1 overflow-auto px-4 py-6 sm:px-5"><Answer answer={answer} /></div>
          <p role="status" className={`m-0 min-h-11 border-t border-line px-4 py-3 font-mono text-code [overflow-wrap:anywhere] sm:px-5 ${error ? "text-error" : "text-ink-2"}`}>
            {error ?? (ms === undefined ? "Edit it, or press Run." : `Ran in ${ms < 0.95 ? "under 1" : Math.round(ms)} ms in your browser.`)}
          </p>
        </div>
      </div>
    </section>
  );
}
