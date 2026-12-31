import Footer from "@/components/Footer";
import { Head, Section, Sheet } from "@/components/site/Page";
import outside from "@/generated/outside.json";

export { default as Sealed } from "@/components/Sealed";
export { Recount } from "@/components/site/Recount";
export { Refusals } from "@/components/site/Runs";

type Words = { title: string; description: string; source: { href: string; label: string } };

export function Layout({ children }: { children: React.ReactNode }) {
  return <><Head title="Proofs" object="/proofs">Check tock without trusting the people who made it.</Head><Sheet>{children}</Sheet><Footer /></>;
}

export function Kernels({ title, description, source }: Words) {
  const { proofs, signatures } = outside;
  const cells: [string, string, string][] = [
    [proofs.theorems.toLocaleString("en-US"), "Theorems", `in ${proofs.files} files, accepted by every checker.`],
    [String(proofs.kernels), "Lean checkers", "written by other people. Each refused a false proof first."],
    [`${signatures.cases} of ${signatures.cases}`, "Signature cases", `from Project Wycheproof answered right. ${signatures.refused} are bad signatures, and it refuses them all.`],
  ];
  return (
    <Section id="kernels" label="Outside checkers" title={title} lead={description} more={[source, { href: "https://github.com/tickerzhq/tock/blob/main/replays/outside.json", label: "The record" }]}>
      <div className="cells">
        {cells.map(([n, name, line]) => <div key={name}><b>{n}</b><strong>{name}</strong><span>{line}</span></div>)}
      </div>
    </Section>
  );
}

export function Replay({ title, description, source }: Words) {
  return <Section id="replay" label="Your own file" title={title} lead={description} more={[source, { href: "/docs/proven", label: "How a count carries its proof" }]} />;
}
