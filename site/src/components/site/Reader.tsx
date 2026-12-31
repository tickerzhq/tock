import Link from "next/link";
import type { ReactNode } from "react";
import Glyph from "@/components/ui/Glyph";
import { body, day, groups, inSection, SOURCE, type Entry } from "@/lib/library";
import { twinPath } from "@/lib/markdown";
import { Crumbs, type Crumb } from "./Page";

const names = { docs: "Docs", benchmarks: "Benchmarks", research: "Research" } as const;

function Map({ at }: { at: Entry }) {
  return groups("docs").map((g) => (
    <div key={g.name}>
      <p>{g.name}</p>
      <ul>{g.list.map((e) => <li key={e.path}><Link href={e.path} aria-current={e.path === at.path ? "page" : undefined}>{e.title}</Link></li>)}</ul>
    </div>
  ));
}

/** A write-up as a page. Docs keep their map beside them; a study stands alone with its date and its data. */
export default function Reader({ entry: e, extra }: { entry: Entry; extra?: ReactNode }) {
  const docs = e.section === "docs", all = inSection(e.section), i = all.indexOf(e), next = all[i + 1], prev = all[i - 1];
  const crumbs: Crumb[] = [{ href: `/${e.section}`, label: names[e.section] }];
  return (
    <div className="frame reader" data-side={docs ? undefined : "none"}>
      {docs ? (
        <div className="side">
          <nav aria-label="docs" className="max-md:hidden"><Map at={e} /></nav>
          <details className="md:hidden"><summary>All docs<Glyph name="expand" /></summary><nav aria-label="docs"><Map at={e} /></nav></details>
        </div>
      ) : null}
      <article>
        <Crumbs path={docs ? [...crumbs, { href: `/docs#${e.group.toLowerCase()}`, label: e.group }] : crumbs} />
        <h1 className="m-0 mb-4 max-w-[24ch] text-title">{e.title}</h1>
        <div className="facts mb-8 mt-0">
          {e.date ? <time dateTime={e.date}>{day(e.date)}</time> : null}
          <span>{e.minutes} min read</span>
          <a href={SOURCE + e.file}>Source</a>
          <a href={twinPath(e.path)}>Markdown</a>
          {e.data.length ? <a href="#data">Data</a> : null}
        </div>
        {extra}
        <div className="prose" dangerouslySetInnerHTML={{ __html: body(e).html }} />
        {e.data.length ? (
          <section id="data" aria-labelledby="data-h" className="mt-12">
            <h2 id="data-h" className="m-0 mb-4 text-section">Data</h2>
            <ul className="rows">
              {e.data.map((d) => (
                <li key={d.file}><a href={SOURCE + d.file} className="!flex justify-between gap-4 !min-h-11 !items-center !py-2"><span className="min-w-0 [overflow-wrap:anywhere] !text-ink">{d.file.split("/").at(-1)}</span><span className="code shrink-0">{Math.max(1, Math.round(d.bytes / 1000)).toLocaleString("en-US")} KB</span></a></li>
              ))}
            </ul>
          </section>
        ) : null}
        <nav aria-label="more" className="mt-12 grid gap-4 border-t border-line pt-6 sm:grid-cols-2">
          {[[prev, docs ? "Before" : "Newer"], [next, docs ? "Next" : "Older"]].map(([to, word], n) => to && typeof to === "object"
            ? <Link key={to.path} href={to.path} className={`flex min-h-11 flex-col no-underline hover:underline ${n ? "sm:text-right" : ""}`}><span className="text-small text-ink-2">{word as string}</span><span className="text-lede text-ink">{to.title}</span></Link>
            : <span key={n} />)}
        </nav>
      </article>
      <div className="toc">
        {e.headings.length > 1 ? <nav aria-label="on this page"><p>On this page</p><ul>{e.headings.map((h) => <li key={h.id}><a href={`#${h.id}`}>{h.text}</a></li>)}</ul></nav> : null}
      </div>
    </div>
  );
}
