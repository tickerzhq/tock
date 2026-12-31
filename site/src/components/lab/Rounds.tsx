import { rounds, STRATEGIES, type Strategy } from "@/lib/rounds";

const NAMES: Record<Strategy, string> = { original: "Old", fresh: "Fresh", direct: "None", model: "Llama" };
const pct = (v: number | null) => (v === null ? "none" : `${v.toFixed(1)}%`);

/** The same question asked again every few minutes: which dictionary to trust, by how many of three examples disagree with the old one. */
export default async function Rounds() {
  const r = await rounds();
  if (!r) return null;
  return (
    <figure data-rounds-live className="m-0 mb-12 grid grid-cols-[minmax(0,1fr)] gap-4 border-y border-line-strong py-6">
      <p className="m-0 text-lede text-ink">Still running: {r.count.toLocaleString("en-US")} rounds, the last on <time dateTime={r.at}>{new Date(r.at).toLocaleString("en-US", { month: "short", day: "numeric", hour: "numeric", minute: "2-digit", timeZone: "UTC", timeZoneName: "short" })}</time>.</p>
      <div className="prose"><div className="scroller" tabIndex={0} role="region" aria-label="Table"><table>
        <caption className="sr-only">Trips completed with each dictionary, by how many of the three examples disagree with the old one</caption>
        <thead><tr><th scope="col">Disagree</th><th scope="col">Rounds</th>{STRATEGIES.map((s) => <th key={s} scope="col">{NAMES[s]}</th>)}</tr></thead>
        <tbody>{r.table.map((t) => <tr key={t.disagree}><th scope="row">{t.disagree} of 3</th><td>{t.rounds.toLocaleString("en-US")}</td>{STRATEGIES.map((s) => <td key={s}>{pct(t.share[s])}</td>)}</tr>)}</tbody>
      </table></div></div>
      <figcaption className="text-body text-ink-2">A program picks one before it sees a score. In the last {r.last.rounds} rounds its picks completed {pct(r.last.picked)} of trips. The best pick after every score would have completed {pct(r.last.best)}, and it was the same pick in {r.last.same}.</figcaption>
    </figure>
  );
}
