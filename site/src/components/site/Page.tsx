import Link from "next/link";
import type { ReactNode } from "react";
import CopyButton from "@/components/CopyButton";
import { Carving, type To } from "@/components/Plate";
import { thing } from "@/lib/objects";

export type Crumb = { href: string; label: string };

export function Crumbs({ path }: { path: Crumb[] }) {
  return (
    <nav aria-label="breadcrumb" className="crumb">
      {path.map((c, i) => <span key={c.href} className="inline-flex items-center gap-2">{i ? <span aria-hidden="true">/</span> : null}<Link href={c.href}>{c.label}</Link></span>)}
    </nav>
  );
}

/** The opening of a page that is read. With `object`, the page's carving stands beside the words. */
export function Head({ title, children, crumbs, object, facts }: { title: ReactNode; children?: ReactNode; crumbs?: Crumb[]; object?: string; facts?: ReactNode }) {
  return (
    <header className="head" data-plain={object ? undefined : ""}>
      {object ? <Carving of={thing(object)} first /> : null}
      <div className="frame">
        {crumbs ? <Crumbs path={crumbs} /> : null}
        <h1>{title}</h1>
        {children ? <p>{children}</p> : null}
        {facts ? <div className="facts">{facts}</div> : null}
      </div>
    </header>
  );
}

/** One numbered section of the ruled page: what it is, its claim, one sentence, then the thing itself. */
export function Section({ id, label, title, lead, more, children }: { id: string; label: string; title: ReactNode; lead?: ReactNode; more?: To[]; children?: ReactNode }) {
  return (
    <section id={id} aria-labelledby={`${id}-h`} className="sec">
      <div className="frame">
        <div className="sec-head">
          <p className="sec-label">{label}</p>
          <h2 id={`${id}-h`}>{title}</h2>
          {lead ? <p>{lead}</p> : null}
        </div>
        {children}
        {more ? <div className="sec-more">{more.map((m) => <Link key={m.href} href={m.href}>{m.label}</Link>)}</div> : null}
      </div>
    </section>
  );
}

export function Sheet({ children }: { children: ReactNode }) {
  return <div className="sheet">{children}</div>;
}

export function Command({ text }: { text: string }) {
  return <div className="command"><code>{text}</code><CopyButton text={text} label={text} /></div>;
}
