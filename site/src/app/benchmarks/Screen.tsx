import Footer from "@/components/Footer";
import Moved from "@/components/Moved";
import { Head, Section, Sheet } from "@/components/site/Page";
import { Studies } from "@/components/site/Studies";
import race from "@/generated/race.json";
import { day, inSection } from "@/lib/library";

export { Models, Outside, Places, Speed, Targets, Tools, Views } from "@/components/site/Runs";

// What /scoreboard held before it became this page.
const MOVED = { evolution: "/research#evolution", signals: "/research#signals", "repair-h": "/research#repair-h", "exploits-h": "/proofs#exploits-h" };

export function Layout({ children }: { children: React.ReactNode }) {
  return (
    <>
      <Moved to={MOVED} />
      <Head title="Benchmarks" object="/benchmarks" facts={<><time dateTime={race.date}>Last full run {day(race.date)}</time><span>{race.machine}</span></>}>tock beside {Object.keys(race.languages).length} languages, and beside other people’s tests. What it loses is here too.</Head>
      <Sheet>{children}</Sheet>
      <Footer />
    </>
  );
}

export function Reports({ title, description }: { title: string; description: string }) {
  return <Section id="reports" label="Write-ups" title={title} lead={description}><Studies list={inSection("benchmarks")} /></Section>;
}
