"use client";

import { useState } from "react";
import record from "@/generated/evolution.json";
import { useTabs } from "./Tabs";

const IDS = record.versions.map((_, i) => String(i));

/** One program, a day's count of pothole reports, as a model wrote it in each version of the language. It opens on the newest, the shortest. */
export default function Versions() {
  const [at, setAt] = useState(IDS[IDS.length - 1]), tabs = useTabs(IDS, at, setAt), { lines, tokens } = record.versions[Number(at)];
  return (
    <div>
      <div {...tabs.list} aria-label="Versions of tock" className="grid grid-cols-[repeat(auto-fit,minmax(4.25rem,1fr))] border-b border-line">
        {record.versions.map((v, i) => (
          <button key={i} {...tabs.tab(String(i))} className="min-h-11 cursor-pointer border-0 border-b-2 border-transparent bg-transparent px-0 text-left font-sans text-small text-ink-2 hover:text-ink aria-selected:border-ink aria-selected:text-ink">
            {i ? `Rewrite ${i}` : "Before"}
          </button>
        ))}
      </div>
      <div {...tabs.panel(at)} className="pt-4">
        <p className="m-0 mb-4 text-small text-ink-2"><span className="font-display text-section tabular-nums text-ink">{tokens}</span> tokens a program, on average</p>
        <pre className="m-0 overflow-x-auto font-mono text-label text-ink-2">{lines.join("\n")}</pre>
      </div>
    </div>
  );
}
