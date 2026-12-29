"use client";

import { useRef, useState } from "react";
import { answerAt, checker, type Proof } from "@/lib/proof";
import made from "@/generated/proof.json";
import { also, go } from "./Plate";

const REPO = "https://github.com/tickerzhq/tock";
type Said = { winner: string; pays: number };
type State = { at: "sealed" | "working" | "failed" } | { at: "holds"; said: Said; ms: number } | { at: "refused"; forged: Said; ms: number };

/** Sealed bids, the program that read them, and a proof of what it said. The check runs on the reader's own device. */
export default function Sealed() {
  const [state, setState] = useState<State>({ at: "sealed" });
  const kept = useRef<Promise<[Proof, ReturnType<typeof checker>]> | null>(null);
  const load = () => (kept.current ??= Promise.all([
    fetch(`/proof/auction.json?v=${made.proof}`).then((r) => r.json() as Promise<Proof>),
    WebAssembly.instantiateStreaming(fetch(`/proof/check.wasm?v=${made.check}`)).then((w) => checker(w.instance.exports)),
  ]));
  const run = async (forge: boolean) => {
    setState({ at: "working" });
    try {
      const [proof, check] = await load(), honest = JSON.parse(proof.answer) as Said, forged = { ...honest, pays: honest.pays - 1000 };
      const bend = (b: Uint8Array) => b.set(new TextEncoder().encode(JSON.stringify(forged)), answerAt(b, proof.answer));
      const t = performance.now(), said = check({ proof: proof.proof, id: made.id }, forge ? bend : undefined), ms = Math.max(1, Math.round(performance.now() - t));
      setState(said ? { at: "holds", said: JSON.parse(said.answer) as Said, ms } : forge ? { at: "refused", forged, ms } : { at: "failed" });
    } catch (e) {
      kept.current = null;
      console.error(`proof: ${e}`);
      setState({ at: "failed" });
    }
  };
  const busy = state.at === "working";
  return (
    <section id="sealed" aria-labelledby="sealed-h" className="frame scroll-mt-16 pt-14 md:pt-28">
      <h2 id="sealed-h" className="m-0 mb-6 max-w-[16ch] text-title md:mb-10">Sealed bids, one answer.</h2>
      <p className="-mt-3 mb-6 max-w-[56ch] text-lede text-ink-2 md:-mt-6 md:mb-10">A tock program read the bids and picked the winner. It came with a proof: a file showing that this program really gave this answer. Your device can check it without seeing the bids.</p>
      <div className="grid grid-cols-1 gap-8 border-t border-line-strong pt-8 md:pt-12 lg:grid-cols-2 lg:gap-6">
        <div aria-hidden="true" className="grid grid-cols-5 items-center gap-2 md:gap-4">
          {[0, 14, 28, 42, 56].map((i) => (
            // The home page's ball from five sides, under one light.
            // eslint-disable-next-line @next/next/no-img-element
            <img key={i} src={`/objects/turn/${i}.avif`} width={900} height={900} alt="" loading="lazy" decoding="async" className="h-auto w-full" />
          ))}
        </div>
        <div>
          <div role="status" data-sealed={state.at} className="min-h-28">
            {state.at === "holds" ? <><p className="m-0 font-display text-title leading-tight first-letter:uppercase">{state.said.winner} wins and pays {state.said.pays.toLocaleString("en-US")}.</p><p className="m-0 mt-3 text-body text-ink-2">It checks out. That took your device {state.ms} ms.</p></>
              : state.at === "refused" ? <><p className="m-0 font-display text-title leading-tight">Refused.</p><p className="m-0 mt-3 text-body text-ink-2">We changed the price inside the proof to {state.forged.pays.toLocaleString("en-US")}, so the check failed.</p></>
              : state.at === "failed" ? <p className="m-0 text-body text-ink-2">The check didn’t load. Try again.</p>
              : <p className="m-0 font-display text-title leading-tight text-ink-3">{busy ? "Checking" : "Who won?"}</p>}
          </div>
          <div className="mt-4 flex flex-wrap items-center gap-x-6 gap-y-2">
            <button type="button" className={`${go} cursor-pointer border-0 [font-family:inherit]`} disabled={busy} onClick={() => run(false)}>Check the proof</button>
            <button type="button" className={`${also} cursor-pointer border-0 bg-transparent p-0 [font-family:inherit]`} disabled={busy} onClick={() => run(true)}>Check a changed price</button>
          </div>
        </div>
      </div>
      <p className="m-0 mt-8 max-w-[68ch] text-small text-ink-2">The proof is {Math.round(made.bytes / 1000)} KB, made with RISC Zero. It shows what the program said, not that the bids were real, and whoever makes a proof sees the bids. The winner pays the next highest bid, so that one is no secret.</p>
      <a href={`${REPO}/tree/main/proof`} className="mt-1 inline-flex min-h-11 items-center text-small">Prove a program of your own</a>
    </section>
  );
}
