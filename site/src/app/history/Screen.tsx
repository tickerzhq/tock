import Link from "next/link";
import Playground from "@/components/Playground";
import { Drawer, PageEnd, Plate, Scene } from "@/components/Plate";
import Reveal from "@/components/Reveal";
import Glyph from "@/components/ui/Glyph";
import content from "@/generated/content.json";
import type { EditorWords, Example, Exploit } from "@/lib/types";

// tock's first life: the Solana language, its exploits, checks and tour.
const examples = content.examples as Example[];
const exploits = content.exploits as Exploit[];
const checks = Object.entries(content.checkTitles as Record<string, string>);
const cap = (t: string) => t[0].toUpperCase() + t.slice(1);
const chapters = [...new Set(content.tour.map((l) => l.chapter))].map((name) => {
  const lessons = content.tour.filter((l) => l.chapter === name);
  return { name: cap(name), first: lessons[0], n: lessons.length };
});

const ROW = "grid min-h-11 grid-cols-[minmax(0,1fr)_28px] items-center gap-4 py-5 text-ink no-underline transition-colors hover:bg-hover";
const GO = "grid size-7 place-items-center text-ink-2 transition-colors group-hover:text-ink";
const smallLink = "inline-flex min-h-11 items-center gap-1 text-small text-ink-2 no-underline hover:text-ink hover:underline";

type Action = { href: string; label: string };
type SectionProps = { title: string; href: string };
type MoreProps = SectionProps & { description: string; more: Action };

export function Layout({ children }: { children: React.ReactNode }) {
  return <><Reveal />{children}<PageEnd from="/history" /></>;
}

export function Intro({ title, description }: { title: string; description: string }) {
  return <Plate page="/history" id="history-h" title={title} action={{ href: "#play", label: "Run it" }}>{description}</Plate>;
}

function Guide({ id, title, href, children }: SectionProps & { id:string; children:React.ReactNode }) {
  return <div className="frame scroll-mt-16"><Drawer id={id} title={title} wide>{children}<Link href={href} className={smallLink}>Open {title.toLowerCase()}</Link></Drawer></div>;
}

export function Compiler({ title, href, description, more }: MoreProps) {
  return (
    <Scene id="play" title={<Link href={href} className="text-inherit no-underline hover:underline">{title}</Link>}>
      <div className="relative isolate"><Playground examples={examples} words={content.editor as EditorWords} /></div>
      <p className="mt-4 mb-14 text-body text-ink-2 md:mb-28">{description} <Link href={more.href}>{more.label}</Link></p>
    </Scene>
  );
}

export function Cases({ title, href, description, more }: MoreProps) {
  return (
    <Guide id="exploits" title={title} href={href}>
      <div>
        <p className="mt-0">{description} <Link href={more.href}>{more.label}</Link></p>
        <ul className="m-0 grid list-none grid-cols-[repeat(auto-fill,minmax(min(10rem,100%),1fr))] gap-3 p-0 md:gap-4 lg:grid-cols-3">
          {exploits.map((e) => (
            <li key={e.id} className="flex min-w-0">
              <Link
                href={`/exploits#${e.id}`}
                className="flex min-w-0 flex-1 flex-col rounded-card border border-line-strong bg-raised p-4 text-ink no-underline transition-colors hover:border-ink-3 lg:min-h-50"
              >
                <span className="flex flex-wrap justify-between gap-x-3 font-mono text-label tracking-wide text-ink-3">
                  <span className="text-error">{e.check}</span>
                  <span>{e.date.slice(0, 4)}</span>
                </span>
                <span className="mt-2 text-body font-medium leading-snug sm:text-lede">{e.name}</span>
                <span className="mt-auto pt-6 text-subhead font-normal leading-none tracking-[-0.02em] tabular-nums lg:pt-8 lg:text-section">
                  {e.amount}
                </span>
              </Link>
            </li>
          ))}
        </ul>
      </div>
    </Guide>
  );
}

export function Checks({ title, href }: SectionProps) {
  return (
    <Guide id="checks" title={title} href={href}>
      <div>
        <ul className="m-0 list-none border-t border-line p-0">
          {checks.map(([code, title]) => (
            <li key={code} className="border-b border-line">
              <Link href={`/docs/${code.toLowerCase()}`} className={`group ${ROW}`}>
                <span className="grid min-w-0 gap-1 sm:grid-cols-[8ch_minmax(0,1fr)] sm:items-baseline sm:gap-4">
                  <code className="font-mono text-small text-error">{code}</code>
                  <span className="text-lede leading-[1.3]">{cap(title)}</span>
                </span>
                <span className={GO}>
                  <Glyph name="out" />
                </span>
              </Link>
            </li>
          ))}
        </ul>
      </div>
    </Guide>
  );
}

export function Tour({ title, href }: SectionProps) {
  return (
    <Guide id="tour" title={title} href={href}>
      <div>
        <ul className="m-0 list-none border-t border-line p-0">
          {chapters.map((c) => (
            <li key={c.name} className="border-b border-line last:border-0">
              <Link href={`/tour/${c.first.slug}`} className={`group ${ROW}`}>
                <span className="grid min-w-0 gap-1 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-baseline sm:gap-4">
                  <span className="text-lede leading-[1.3]">{c.name}</span>
                  <span className="text-small text-ink-2">
                    {c.n} {c.n === 1 ? "lesson" : "lessons"}
                  </span>
                </span>
                <span className={GO}>
                  <Glyph name="out" />
                </span>
              </Link>
            </li>
          ))}
        </ul>
      </div>
    </Guide>
  );
}
