import Link from "next/link";
import Economy from "@/components/Economy";
import HeroProof, { RuleDemo } from "@/components/HeroProof";
import TickerzRecount from "@/components/TickerzRecount";
import Glyph from "@/components/ui/Glyph";
import content from "@/generated/content.json";
import { permitReplay } from "@/lib/lean-example";
import permits from "../../../public/recount/perm.json";
import rentals from "../../../public/recount/strpa.json";
import { Section } from "./Page";

const { rule, allowance, layoffsReport } = content;
const records = { PERM: permits, STRPA: rentals };
type Action = { href: string; label: string };

function Examples() {
  const { ticker, readings } = permitReplay();
  return (
    <HeroProof examples={[
      { tab: "Tickerz", body: <TickerzRecount /> },
      {
        tab: "Rules",
        body: <RuleDemo rule={rule} report={layoffsReport} />,
      },
      {
        tab: "Proofs",
        body: (
          <>
            <div className="flex flex-wrap items-baseline gap-x-3 text-lede">
              <code className="font-mono text-lede text-brand-text">${ticker}</code>
              New Orleans permit filings
            </div>
            <p className="m-0 mt-1 text-small text-ink-2">An archived two-day CSV sample. City records can change after filing.</p>
            <table className="mt-4 w-full border-collapse text-left text-small">
              <thead>
                <tr className="text-ink-3">
                  <th className="pb-2 font-normal" scope="col">Filing date</th>
                  <th className="pb-2 text-right font-normal" scope="col">Rows</th>
                </tr>
              </thead>
              <tbody>
                {readings.map(({ period, value }) => (
                  <tr key={period} className="border-y border-line font-mono">
                    <td className="py-2">{period}</td>
                    <td className="py-2 text-right text-brand-text">{value}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            <p className="mt-4 mb-0 text-small text-ink-2">
              Lean checks the totals against the dates in this sample. <Link href="/play/lean" className="text-ink">Generate a proof and receipt</Link>
            </p>
          </>
        ),
      },
      {
        tab: "Solana",
        body: (
          <>
            <p className="m-0 text-lede">From <code className="text-brand-text">lib.tock</code> to Anchor Rust</p>
            <div className="mt-4 grid gap-2 font-mono text-code [overflow-wrap:anywhere]">
              {content.phrasebook.map(([tock, rs]) => (
                <div key={tock}>
                  <div className="text-syntax-word">{tock}</div>
                  <div>→ {rs}</div>
                </div>
              ))}
            </div>
            <p className="mb-0 mt-4 text-small"><a href="/play">Edit the program</a></p>
          </>
        ),
      },
      {
        tab: "Agents",
        body: (
          <>
            <p className="m-0 text-lede">Set an agent’s transfer limit</p>
            <p className="m-0 mt-1 text-small text-ink-2">The CLI generates <Link href="/docs/shi008">wallet policies</Link> for Coinbase CDP, Turnkey and Privy.</p>
            <pre className="my-4 whitespace-pre-wrap font-mono text-code leading-relaxed [overflow-wrap:anywhere]">
              {allowance.src.split("\n").map((line) => (
                <span key={line} className={`block ${line.trim() === allowance.cap ? "text-brand-text" : "text-ink-2"}`}>{line}</span>
              ))}
            </pre>
            <p className="mb-1 text-small">Removing the cap triggers a compile error.</p>
            <code className="text-code text-error">{allowance.error}</code>
          </>
        ),
      },
    ]} />
  );
}

/** Numbers Tickerz publishes, counted again here by the counters tock made for them. */
export function Recount({ title, description, period, indexes, series, csv, sources }: {
  title: string; description: string; period: string;
  indexes: { ticker: keyof typeof records; label: string }[]; series: { ticker: string; label: string }[]; csv: Action; sources: Action;
}) {
  return (
    <Section id="recount" label="In Tickerz" title={title} lead={description}>
      <div className="grid-page items-start gap-y-8">
        <div className="home-copy">
          <Economy series={series} />
          <p className="mt-6 mb-2 font-mono text-code text-ink-3">{period}</p>
          <ul className="@container m-0 list-none border-t border-line p-0">
            {indexes.map(({ ticker, label }) => {
              const index = records[ticker];
              return (
                <li key={index.ticker} className="border-b border-line">
                  <a href={`https://tickerz.com/x/${index.ticker.toLowerCase()}`}
                    className="group grid min-h-14 grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-2 gap-y-1 py-3 text-small no-underline @[21em]:grid-cols-[6ch_minmax(0,1fr)_auto_auto] @[21em]:gap-x-3 sm:text-body">
                    <code className="min-w-[6ch] shrink-0 text-brand-text">${index.ticker}</code>
                    <span className="col-span-full row-start-2 text-ink-2 [overflow-wrap:anywhere] group-hover:text-ink @[21em]:col-span-1 @[21em]:row-start-auto">{label}</span>
                    <span className="ml-auto font-mono tabular-nums">{index.reported.reduce((n, r) => n + r.value, 0).toLocaleString("en-US")}</span>
                    <Glyph name="out" className="text-ink-3 group-hover:text-ink" />
                  </a>
                </li>
              );
            })}
          </ul>
          <div className="mt-4 flex flex-wrap items-center gap-x-5">
            <Link href={csv.href} className="inline-flex min-h-11 items-center gap-2 text-small font-medium text-brand-text no-underline hover:underline">
              {csv.label} <Glyph name="next" />
            </Link>
            <a href={sources.href} className="inline-flex min-h-11 items-center text-small text-ink-2">{sources.label}</a>
          </div>
        </div>
        <div className="home-half"><Examples /></div>
      </div>
    </Section>
  );
}

