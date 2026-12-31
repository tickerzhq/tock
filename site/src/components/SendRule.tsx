"use client";

import { useState } from "react";
import { ORDER, RULE } from "@/lib/use-example";

/** The request on the left of the page, really sent: the server answers, not this browser. */
export default function SendRule() {
  const [order, setOrder] = useState(JSON.stringify(ORDER));
  const [answer, setAnswer] = useState<{ text: string; bad?: boolean }>({ text: '{"ok":true,"answer":9}' });
  const [busy, setBusy] = useState(false);

  const send = async () => {
    let input: unknown;
    try { input = JSON.parse(order); } catch { return setAnswer({ text: "The order is not JSON.", bad: true }); }
    setBusy(true);
    try {
      const r = await fetch("/api/run", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ program: RULE, input }), signal: AbortSignal.timeout(15_000) });
      const body = await r.json() as { ok: boolean };
      setAnswer({ text: JSON.stringify(body), bad: !body.ok });
    } catch { setAnswer({ text: "The server did not answer. Try again.", bad: true }); }
    setBusy(false);
  };

  return (
    <form onSubmit={(e) => { e.preventDefault(); if (!busy) void send(); }} className="stage grid content-start">
      <label htmlFor="order" className="px-4 pt-4 text-label text-ink-3 sm:px-5">The order</label>
      <input id="order" value={order} onChange={(e) => setOrder(e.target.value)} spellCheck={false} autoCapitalize="off" autoCorrect="off" autoComplete="off"
        className="min-h-12 w-full border-0 bg-transparent px-4 font-mono text-code text-ink outline-offset-[-2px] pointer-coarse:text-(length:--step-input) sm:px-5" />
      <div className="border-y border-line p-2 sm:px-3">
        <button type="submit" aria-busy={busy} className="min-h-11 cursor-pointer rounded-control border-0 bg-brand px-4 text-small font-medium text-on-brand hover:bg-brand-hover">Send it</button>
      </div>
      <output htmlFor="order" className={`block min-h-20 px-4 py-4 font-mono text-code [overflow-wrap:anywhere] sm:px-5 ${answer.bad ? "text-error" : "text-ink"}`}>{answer.text}</output>
    </form>
  );
}
