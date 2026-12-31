import Link from "next/link";
import Evolution, { type Step } from "@/components/Evolution";
import Footer from "@/components/Footer";
import Rounds from "@/components/Loop";
import Moved from "@/components/Moved";
import { Plate } from "@/components/Plate";
import RaceChart from "@/components/Race";
import Runner from "@/components/Runner";
import { Command, Section, Sheet } from "@/components/site/Page";
import { Studies } from "@/components/site/Studies";
import Teaching from "@/components/Teach";
import Turn from "@/components/Turn";
import content from "@/generated/content.json";
import outside from "@/generated/outside.json";
import proof from "@/generated/proof.json";
import { inSection } from "@/lib/library";
import { thing } from "@/lib/objects";

const { exploits, exploitTotal } = content;
type Action = { href: string; label: string };
type Words = { title: string; description: string };

// Where the home's old sections live now. An address with one of these still arrives.
const MOVED = { recount: "/proofs#recount", symbols: "/genesis#symbols", language: "/docs#language", views: "/docs#views", program: "/docs#program", findings: "/world#findings", contact: "/world#findings", vision: "/roadmap", history: "/history" };

export function Layout({ children }: { children: React.ReactNode }) {
  const [hero, ...sections] = Array.isArray(children) ? children : [children];
  return <><Moved to={MOVED} />{hero}<Sheet>{sections}</Sheet><Footer /></>;
}

export function Hero({ title, accent, description, primary, secondary }: Words & { accent: string; primary: Action; secondary: Action }) {
  return <Plate page="/" id="hero-h" title={<>{title} {accent}</>} action={primary} second={secondary} art={<Turn of={thing("/")} />}>{description}</Plate>;
}

/** The language itself: a signal with no words in it, and a stranger who learns it from four examples. */
export function Teach({ title, description }: Words) {
  return <Section id="teach" label="No words" title={title} lead={description}><Teaching /></Section>;
}

export function Run({ title, description }: Words) {
  return <Section id="run" label="Run it" title={title} lead={description}><Runner /></Section>;
}

export function Race({ title, description, source }: Words & { source: Action }) {
  return <Section id="race" label="Benchmarks" title={title} lead={description}><RaceChart source={source} /></Section>;
}

/** How the language came to be, from two networks with no words to the compiler. */
export function Evolve({ title, description, steps, source }: Words & { steps: Step[]; source: Action }) {
  return <Section id="evolve" label="How it began" title={title} lead={description}><Evolution steps={steps} source={source} /></Section>;
}

export function Loop({ title, description, source }: Words & { source: Action }) {
  return <Section id="loop" label="Still going" title={title} lead={description}><Rounds source={source} /></Section>;
}

/** Three things other people's tools say, each counted from its own record. */
export function Proofs({ title, description, all }: Words & { all: Action }) {
  const cells: [string, string, string, string][] = [
    ["/proofs#kernels", outside.proofs.theorems.toLocaleString("en-US"), "Theorems", `accepted by ${outside.proofs.kernels} Lean checkers other people wrote.`],
    ["/proofs#sealed", `${Math.round(proof.bytes / 1000)} KB`, "One proof", "that a program really gave its answer. Your device checks it without seeing the input."],
    ["/proofs#exploits-h", `${exploits.length} of ${exploits.length}`, "Real hacks refused", `${exploitTotal.usd} of losses, rewritten in tock. None compile.`],
  ];
  return (
    <Section id="proofs" label="Proofs" title={title} lead={description} more={[all]}>
      <div className="cells">
        {cells.map(([href, n, name, line]) => <Link key={href} href={href}><b>{n}</b><strong>{name}</strong><span>{line}</span></Link>)}
      </div>
    </Section>
  );
}

/** The newest studies. A new write-up in the repository is on this list at the next build. */
export function Research({ title, description, all }: Words & { all: Action }) {
  // Two on a phone: a study publishes itself, and three long ones make the home too tall there.
  return <Section id="research" label="Research" title={title} lead={description} more={[all]}><div className="max-sm:[&_li:nth-child(n+3)]:hidden"><Studies list={inSection("research").filter((e) => !e.open).slice(0, 3)} /></div></Section>;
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
