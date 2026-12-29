"use client";

import Image from "next/image";
import { useMemo, useState } from "react";
import { EXAMPLES, meet, ROUND, THING, wrong } from "@/lib/teach";
import Sign from "./Sign";
import { useVoice } from "./useVoice";

const EIGHT = [7, 6, 5, 4, 3, 2, 1, 0];
const on = (thing: number, k: number) => (thing >> k) & 1;
const ROW = "m-0 grid grid-cols-8 gap-1 p-0 @[34rem]:gap-3";
const BUTTON = "min-h-12 cursor-pointer rounded-control px-4 font-sans sm:px-6 text-body font-medium";

/** Eight lights as a listener understood them. The ones it got wrong are red. */
function Heard({ who, thing, heard }: { who: string; thing: number; heard: number }) {
  const n = wrong(thing, heard);
  return (
    <div data-listener={n}>
      <p className="m-0 mb-2 flex flex-wrap justify-between gap-x-4 text-small"><span className="text-ink-2">{who}</span><span className={n ? "text-error" : "text-ink"}>{n ? `${n} of 8 wrong` : "Understood"}</span></p>
      <div aria-hidden="true" className={ROW}>{EIGHT.map((k) => <span key={k} className="light" data-on={on(heard, k)} data-wrong={on(heard, k) !== on(thing, k) || undefined} />)}</div>
    </div>
  );
}

/** Set eight lights. One small network turns them into a signal, its partner reads it, and a stranger does not, until it has seen four examples. */
export default function Teach() {
  const [seed, setSeed] = useState(ROUND), [thing, setThing] = useState(THING), [seen, setSeen] = useState(0);
  const round = useMemo(() => meet(seed), [seed]);
  const voice = useVoice();
  const signal = round.say(thing), known = round.understood[seen], count = known.filter(Boolean).length;
  // The first AI says the signal. A stranger that understood it can say it back.
  const speak = (of: number, aloud: boolean) => {
    const said = round.say(of), signs = EIGHT.map((k) => !!on(said, k));
    voice.say(wrong(of, round.stranger[seen](said)) ? [{ who: 0, signs }] : [{ who: 0, signs }, { who: 1, signs }], aloud);
  };
  return (
    <div className="@container grid items-start gap-8 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)] lg:gap-20">
      <div ref={voice.box} className="grid grid-cols-2 gap-4 lg:col-start-2 lg:gap-6">
        {(["first", "stranger"] as const).map((name, who) => (
          <figure key={name} className="m-0" data-talks={voice.spoken?.who === who || undefined}>
            <span className="face">
              <Image src={`/voice/${name}.webp`} alt="" width={512} height={512} sizes="(min-width: 64rem) 18vw, 45vw" className={voice.ready ? "invisible" : undefined} />
              <canvas aria-hidden="true" ref={(c) => { voice.faces.current[who] = c; }} width={voice.size} height={voice.size} />
            </span>
            <figcaption className="text-center text-small text-ink-2">{who ? "A stranger" : "The first AI"}</figcaption>
          </figure>
        ))}
      </div>
      <div className="@container grid gap-6 md:gap-8 lg:col-start-1 lg:row-span-2 lg:row-start-1">
        <div role="group" aria-label="Eight lights" className={ROW}>
          {EIGHT.map((k, i) => <button key={k} type="button" aria-label={`Light ${i + 1}`} aria-pressed={!!on(thing, k)} onClick={() => { setThing(thing ^ (1 << k)); speak(thing ^ (1 << k), false); }} className="light cursor-pointer border-0 p-0" data-on={on(thing, k)} />)}
        </div>
        <div role="img" aria-label="The signal" data-signal={signal} className={ROW}>
          {EIGHT.map((k) => <span key={k} className="said" data-turned={on(signal, k)} data-spoken={voice.spoken?.sign === 7 - k || undefined}><Sign className="size-full" /></span>)}
        </div>
        <Heard who="Its partner hears" thing={thing} heard={round.partner(signal)} />
        <Heard who="A stranger hears" thing={thing} heard={round.stranger[seen](signal)} />
        <div>
          <p role="status" className="m-0 mb-5 text-lede">{seen === 0 ? "The stranger" : `After ${seen} ${seen === 1 ? "example" : "examples"} the stranger`} understands {count} of {known.length}.</p>
          <div className="flex flex-wrap gap-3">
            <button type="button" disabled={!voice.ready} onClick={() => speak(thing, true)} className={`${BUTTON} border border-line-strong bg-transparent text-ink hover:bg-hover disabled:cursor-default disabled:text-ink-3`}>Hear it</button>
            <button type="button" disabled={seen === EXAMPLES} onClick={() => setSeen(seen + 1)} className={`${BUTTON} border-0 bg-ink text-page hover:opacity-85 disabled:cursor-default disabled:bg-sunk disabled:text-ink-3 disabled:opacity-100`}>Show it an example</button>
            <button type="button" onClick={() => { setSeed(seed + 1); setSeen(0); }} className={`${BUTTON} border border-line-strong bg-transparent text-ink hover:bg-hover`}>New minds</button>
          </div>
        </div>
      </div>
      <div aria-hidden="true" className="grid grid-cols-16 gap-1 lg:col-start-2">{known.map((yes, i) => <span key={i} className="known" data-yes={yes || undefined}><Sign className="size-full" /></span>)}</div>
    </div>
  );
}
