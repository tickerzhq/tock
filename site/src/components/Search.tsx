"use client";

import { Autocomplete } from "@base-ui/react/autocomplete";
import { Dialog } from "@base-ui/react/dialog";
import { useRouter } from "next/navigation";
import { useEffect, useMemo, useState, type RefObject } from "react";
import Glyph from "@/components/ui/Glyph";
import type { Found } from "@/app/search.json/route";

let kept: Promise<Found[]> | null = null;
const load = () => (kept ??= fetch("/search.json").then((r) => { if (!r.ok) throw new Error(String(r.status)); return r.json() as Promise<Found[]>; }).catch((e) => { kept = null; throw e; }));

/** How well a page answers the words typed: every word has to be somewhere, and the title counts most. */
export function rank(query: string, f: Found): number {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const title = f.title.toLowerCase(), all = `${title} ${f.kind} ${f.line} ${f.href}`.toLowerCase();
  let score = 0;
  for (const w of words) {
    if (!all.includes(w)) return 0;
    score += title.startsWith(w) ? 6 : new RegExp(`\\b${w.replace(/[^\w]/g, "\\$&")}`).test(title) ? 4 : title.includes(w) ? 2 : 1;
  }
  return score - f.depth;
}

/** Everything on the site from one box: pages, docs, checks, lessons, studies and their headings. The index is made with the build. */
export default function Search({ open, onOpenChange, button }: { open: boolean; onOpenChange: (open: boolean) => void; button: RefObject<HTMLElement | null> }) {
  const router = useRouter();
  const [all, setAll] = useState<Found[] | null>(null), [query, setQuery] = useState(""), [failed, setFailed] = useState(false);
  useEffect(() => { if (open && !all) load().then(setAll, () => setFailed(true)); if (!open) { setQuery(""); setFailed(false); } }, [open, all]);
  const found = useMemo(() => {
    if (!all) return [];
    if (!query.trim()) return all.filter((f) => f.kind === "Page").slice(0, 8);
    return all.map((f) => [rank(query, f), f] as const).filter(([n]) => n > 0).sort((a, b) => b[0] - a[0]).slice(0, 24).map(([, f]) => f);
  }, [all, query]);
  const go = (f: Found) => { onOpenChange(false); if (f.file) location.assign(f.href); else router.push(f.href); };
  return (
    <Dialog.Root open={open} onOpenChange={(o) => onOpenChange(o)}>
      <Dialog.Portal>
        <Dialog.Backdrop className="fixed inset-0 z-50 bg-page/80 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0 motion-reduce:transition-none" />
        <Dialog.Viewport className="fixed inset-0 z-50 flex justify-center md:items-start md:pt-[12dvh]">
          <Dialog.Popup finalFocus={button} className="flex h-dvh w-full flex-col bg-raised text-ink outline-none transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0 motion-reduce:transition-none md:h-auto md:max-h-[70dvh] md:w-[40rem] md:rounded-card md:border md:border-line-strong">
            <Dialog.Title className="visually-hidden">Search tock</Dialog.Title>
            <Autocomplete.Root inline open items={found} value={query} onValueChange={setQuery} filter={null} autoHighlight="always" itemToStringValue={(f: Found) => f.title}>
              <div className="flex shrink-0 items-center gap-3 border-b border-line pr-2 pl-4">
                <Glyph name="search" size="md" className="text-ink-2" />
                <Autocomplete.Input aria-label="Search docs, benchmarks and research" placeholder="Search docs, benchmarks and research" className="h-14 min-w-0 flex-1 border-0 bg-transparent font-sans text-[length:var(--step-input)] text-ink outline-none placeholder:text-ink-2" />
                <Dialog.Close aria-label="Close search" className="grid size-(--size-target) shrink-0 cursor-pointer place-items-center rounded-control border-0 bg-transparent text-ink"><Glyph name="close" size="md" /></Dialog.Close>
              </div>
              <Autocomplete.Status className="visually-hidden">{all ? `${found.length} found` : "Loading"}</Autocomplete.Status>
              <Autocomplete.Empty className="px-4 empty:hidden"><p className="m-0 py-6 text-ink-2">{failed ? "Search didn’t load. Close it and try again." : all ? "Nothing by that name." : null}</p></Autocomplete.Empty>
              <Autocomplete.List className="min-h-0 flex-1 overflow-y-auto overscroll-contain p-2">
                {(f: Found) => (
                  <Autocomplete.Item key={f.href} value={f} onClick={() => go(f)} className="find-row">
                    <span className="min-w-0">{f.title}</span><small>{f.kind}</small><small>{f.line}</small>
                  </Autocomplete.Item>
                )}
              </Autocomplete.List>
            </Autocomplete.Root>
          </Dialog.Popup>
        </Dialog.Viewport>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
