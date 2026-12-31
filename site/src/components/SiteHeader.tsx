"use client";

import Link from "next/link";
import dynamic from "next/dynamic";
import { usePathname } from "next/navigation";
import { useEffect, useRef, useState } from "react";
import Glyph from "@/components/ui/Glyph";
import Sign from "@/components/Sign";
import { PAGES } from "@/lib/pages";

// The menu's and the search's code load the first time they open.
const PhoneMenu = dynamic(() => import("./PhoneMenu"), { ssr: false });
const Search = dynamic(() => import("./Search"), { ssr: false });

/** The mark (the favicon's), then the name. */
export function Mark() {
  return (
    <span className="flex min-w-0 items-center gap-2.5">
      <Sign className="hidden size-6 @min-[16rem]:block" />
      <span className="truncate font-display text-subhead leading-none">tock</span>
    </span>
  );
}

const ICON_BUTTON =
  "grid size-(--size-target) shrink-0 cursor-pointer place-items-center rounded-control border-0 bg-transparent p-0 text-ink no-underline transition-opacity hover:opacity-70";

/** The bar: the name, the five places, then search. Under 64rem the places move into the menu. Glass over an object (objects.css). */
export default function SiteHeader() {
  const path = usePathname() ?? "/";
  const [open, setOpen] = useState<"menu" | "search" | null>(null);
  const [loaded, setLoaded] = useState({ menu: false, search: false });
  const menu = useRef<HTMLButtonElement>(null), search = useRef<HTMLButtonElement>(null);
  const here = (href: string) => path === href || path.startsWith(href + "/");
  const show = (what: "menu" | "search") => { setLoaded((l) => ({ ...l, [what]: true })); setOpen(what); };
  useEffect(() => setOpen(null), [path]);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      const typing = (e.target as HTMLElement)?.closest?.("input, textarea, select, [contenteditable]");
      if ((e.key === "k" && (e.metaKey || e.ctrlKey)) || (e.key === "/" && !typing && !e.metaKey && !e.ctrlKey && !e.altKey)) { e.preventDefault(); show("search"); }
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  }, []);
  return (
    <header className="bar @container sticky top-0 z-40 border-b border-line text-ink">
      <div className="frame flex h-(--size-header) items-center justify-between gap-1 @min-[16rem]:gap-3">
        <Link href="/" className="-m-2 flex min-h-11 min-w-0 shrink items-center p-2 text-ink no-underline"><Mark /></Link>
        <nav aria-label="primary" className="hidden h-full items-center gap-7 @min-[64rem]:flex">
          {PAGES.map((p) => (
            <Link key={p.href} href={p.href} aria-current={here(p.href) ? "page" : undefined}
              className="flex min-h-11 items-center whitespace-nowrap text-body text-ink-2 no-underline transition-colors hover:text-ink aria-[current=page]:text-ink">{p.label}</Link>
          ))}
        </nav>
        <div className="-mr-3 flex shrink-0 items-center gap-1">
          <button ref={search} type="button" aria-haspopup="dialog" aria-expanded={open === "search"} aria-label="Search" aria-keyshortcuts="Meta+K Control+K /"
            onPointerDown={() => setLoaded((l) => ({ ...l, search: true }))} onClick={() => show("search")}
            className={`${ICON_BUTTON} @min-[64rem]:flex @min-[64rem]:h-(--size-control) @min-[64rem]:w-56 @min-[64rem]:items-center @min-[64rem]:gap-2 @min-[64rem]:border @min-[64rem]:border-line-strong @min-[64rem]:px-3 @min-[64rem]:text-small @min-[64rem]:text-ink-2`}>
            <Glyph name="search" size="sm" /><span aria-hidden="true" className="hidden @min-[64rem]:inline">Search</span><kbd aria-hidden="true" className="ml-auto hidden text-label @min-[64rem]:inline">/</kbd>
          </button>
          <a href="https://github.com/tickerzhq/tock" className={ICON_BUTTON} aria-label="tock on GitHub"><Glyph name="github" size="md" /></a>
          <button ref={menu} type="button" className={`${ICON_BUTTON} @min-[64rem]:hidden`} aria-label="Open the menu" aria-haspopup="dialog" aria-expanded={open === "menu"}
            onPointerDown={() => setLoaded((l) => ({ ...l, menu: true }))} onClick={() => show("menu")}>
            <Glyph name="menu" size="md" />
          </button>
        </div>
      </div>
      {loaded.menu ? <PhoneMenu open={open === "menu"} onOpenChange={(o) => setOpen(o ? "menu" : null)} here={here} button={menu} /> : null}
      {loaded.search ? <Search open={open === "search"} onOpenChange={(o) => setOpen(o ? "search" : null)} button={search} /> : null}
    </header>
  );
}
