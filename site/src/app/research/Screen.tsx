import Link from "next/link";
import Footer from "@/components/Footer";
import Population from "@/components/lab/Population";
import { Carving } from "@/components/Plate";
import { Head, Section, Sheet } from "@/components/site/Page";
import { Studies } from "@/components/site/Studies";
import { inSection } from "@/lib/library";
import { thing } from "@/lib/objects";

export { Pilot, Repair, Signals } from "@/components/site/Runs";

type Words = { title: string; description: string };
const all = inSection("research"), labs = all.filter((e) => e.group === "Labs"), studies = all.filter((e) => e.group !== "Labs");
const WORLDS = ["/origin", "/genesis", "/world", "/live", "/lab"].map(thing);

export function Layout({ children }: { children: React.ReactNode }) {
  const done = all.filter((e) => !e.open);
  return (
    <>
      <Head title="Research" object="/research" facts={<><span>{done.length} answers</span><span>{all.length - done.length} still open</span><a href="/library.json">All of it as data</a></>}>Can one AI teach another a language nobody wrote? Every question here has an answer, a day and its data.</Head>
      <Sheet>{children}</Sheet>
      <Footer />
    </>
  );
}

export function Studies_({ title, description }: Words) {
  return <Section id="studies" label="Studies" title={title} lead={description}><Studies list={studies} /></Section>;
}
export { Studies_ as Studies };

export function Watch({ title, description }: Words) {
  return <Section id="watch" label="Watch" title={title} lead={description}><Population /></Section>;
}

export function Labs({ title, description }: Words) {
  return <Section id="labs" label="Tickerz Labs" title={title} lead={description}><Studies list={labs} /></Section>;
}

export function Worlds({ title, description }: Words) {
  return (
    <Section id="experiments" label="Try it" title={title} lead={description}>
      <nav aria-label="Experiments" className="wall">{WORLDS.map((t) => <Link key={t.href} href={t.href}><Carving of={t} small /><span>{t.name}</span></Link>)}</nav>
    </Section>
  );
}
