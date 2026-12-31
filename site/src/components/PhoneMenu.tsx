"use client";

import Link from "next/link";
import type { RefObject } from "react";
import Glyph from "@/components/ui/Glyph";
import Sheet, { SheetClose } from "@/components/ui/Sheet";
import { GROUPS, PAGES } from "@/lib/pages";
import { Brand } from "./SiteHeader";

/** The menu where the bar has no room: the five places large, then the footer's map. The X sits where the button was. */
export default function PhoneMenu({ open, onOpenChange, here, button }: {
  open: boolean; onOpenChange: (open: boolean) => void; here: (href: string) => boolean; button: RefObject<HTMLElement | null>;
}) {
  const close = () => onOpenChange(false);
  return (
    <Sheet open={open} onOpenChange={onOpenChange} title="Menu" finalFocus={button}>
      <div className="@container shrink-0">
        <div className="frame flex h-(--size-header) items-center justify-between">
          <div className="flex min-w-0 items-center"><Brand id="tickerz-menu" onClick={close} /></div>
          <SheetClose className="-mr-3 grid size-(--size-target) shrink-0 cursor-pointer place-items-center rounded-control border-0 bg-transparent text-ink" aria-label="Close the menu">
            <Glyph name="close" size="md" />
          </SheetClose>
        </div>
      </div>
      <nav aria-label="pages" className="min-h-0 flex-1 overflow-y-auto overscroll-contain">
        <ul className="frame m-0 list-none">
          {PAGES.map((p) => (
            <li key={p.href} className="border-b border-line">
              <Link href={p.href} onClick={close} aria-current={here(p.href) ? "page" : undefined} className="block py-4 text-ink no-underline">
                <span className="block font-display text-section leading-tight">{p.label}</span>
                <span className="mt-1 block text-small text-ink-2">{p.line}</span>
              </Link>
            </li>
          ))}
        </ul>
        <div className="frame foot-groups">
          {GROUPS.map((g) => (
            <div key={g.label}>
              <p>{g.label}</p>
              <ul>{g.links.map(([href, label, does]) => <li key={href}><a href={href} onClick={close}>{does ? <><small>{does}</small>{" "}</> : null}{label}</a></li>)}</ul>
            </div>
          ))}
        </div>
      </nav>
    </Sheet>
  );
}
