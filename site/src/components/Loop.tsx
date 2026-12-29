import Sign from "@/components/Sign";
import { loop } from "@/lib/loop";

const fmt = (n: number) => n.toLocaleString("en-US");
const when = (at: string) =>
  new Date(at).toLocaleString("en-US", { month: "short", day: "numeric", hour: "numeric", minute: "2-digit", timeZone: "UTC", timeZoneName: "short" });

function Program({ name, code }: { name: string; code: string }) {
  return (
    <div className="min-w-0 border-b border-line py-5 md:border-b-0 md:py-6">
      <p className="m-0 mb-3 flex flex-wrap items-baseline justify-between gap-x-4 text-small text-ink-3">{name}<span className="font-mono text-code tabular-nums text-ink">{code.length} characters</span></p>
      <pre className="m-0 overflow-auto whitespace-pre-wrap font-mono text-code text-ink [overflow-wrap:anywhere]">{code}</pre>
    </div>
  );
}

/** The loop at Labs, live: its biggest saving so far, then its newest rounds as disks, cut into the mark when one found a shorter program. */
export default async function Loop({ source }: { source: { href: string; label: string } }) {
  const { rounds, kept, at, recent, best } = await loop();
  const found = recent.filter(Boolean).length;
  return (
    <div className="border-t border-line-strong">
      <div className="grid border-line md:grid-cols-2 md:gap-12 md:border-b">
        <Program name="Before, biggest saving so far" code={best.before} />
        <Program name="After" code={best.after} />
      </div>
      <div data-rounds className="grid grid-cols-[repeat(8,minmax(0,1.75rem))] gap-1.5 pt-6 sm:grid-cols-[repeat(16,minmax(0,1.75rem))] xl:grid-cols-[repeat(32,minmax(0,1.75rem))]">
        {recent.map((hit, i) => (hit ? <Sign key={i} className="aspect-square w-full" /> : <span key={i} aria-hidden="true" className="aspect-square rounded-full border border-line-strong" />))}
      </div>
      <p className="m-0 pt-5 text-lede text-ink">{found === 0 ? `None of the last ${recent.length} rounds found a shorter program.` : `${found} of the last ${recent.length} rounds found a shorter program.`}</p>
      <p className="m-0 mt-2 max-w-[68ch] text-small text-ink-2">
        {fmt(rounds)} rounds and {fmt(kept)} shorter programs kept, as of <time dateTime={at}>{when(at)}</time>.
      </p>
      <a href={source.href} className="mt-1 inline-flex min-h-11 items-center text-small">{source.label}</a>
    </div>
  );
}
