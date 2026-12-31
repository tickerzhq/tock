import Link from "next/link";
import Footer from "@/components/Footer";
import ProgramViews from "@/components/ProgramViews";
import Reveal from "@/components/Reveal";
import { Command, Head, Section, Sheet } from "@/components/site/Page";
import { Studies } from "@/components/site/Studies";
import content from "@/generated/content.json";
import { groups } from "@/lib/library";

type Action = { href: string; label: string };
type Words = { title: string; description: string };
const guides = groups("docs").filter((g) => g.name !== "Checks");
const checks = groups("docs").find((g) => g.name === "Checks")!.list;

export function Layout({ children }: { children: React.ReactNode }) {
  return <><Reveal /><Head title="Docs" object="/docs">Install tock, write a first program, look something up.</Head><Sheet>{children}</Sheet><Footer /></>;
}

export function Start({ title, description, install, skill, links }: Words & { install: string; skill: string; links: Action[] }) {
  return (
    <Section id="start" label="Start" title={title} lead={description} more={links}>
      <div className="grid gap-6 lg:grid-cols-2">
        {[["For you", install], ["For your AI", skill]].map(([who, command]) => <div key={who} className="min-w-0"><h3 className="m-0 mb-2 font-sans text-small font-normal text-ink-2">{who}</h3><Command text={command} /></div>)}
      </div>
    </Section>
  );
}

export function Guides({ title, description }: Words) {
  return (
    <Section id="guides" label="Guides" title={title} lead={description}>
      <div className="grid gap-12">
        {guides.map((g) => <div key={g.name} id={g.name.toLowerCase()} className="scroll-mt-20"><h3 className="m-0 mb-3 text-subhead">{g.name}</h3><Studies list={g.list} /></div>)}
      </div>
    </Section>
  );
}

/** One program as English, code and JSON. */
export function Language({ title, description, trial }: Words & { trial: Action }) {
  return <Section id="language" label="Reading it" title={title} lead={description} more={[trial]}><div id="views" className="scroll-mt-20"><ProgramViews trials={content.syntaxTrials} /></div></Section>;
}

export function Codes({ title, description, links }: Words & { links: Action[] }) {
  return (
    <Section id="checks" label="Checks" title={title} lead={description} more={links}>
      <ul className="rows">
        {checks.map((e) => { const [code, name] = e.title.split(": "); return <li key={e.path}><Link href={e.path}><span className="code">{code}</span><strong className="first-letter:uppercase">{name}</strong><span>{e.summary}</span></Link></li>; })}
      </ul>
    </Section>
  );
}
