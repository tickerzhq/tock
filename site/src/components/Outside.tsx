import outside from "@/generated/outside.json";

const { proofs, signatures, plb2, lang } = outside;
const REPO = "https://github.com/tickerzhq/tock";
const ordinal = (n: number) => `${n}${n % 100 > 10 && n % 100 < 14 ? "th" : (["th", "st", "nd", "rd"][n % 10] ?? "th")}`;
const place = 1 + plb2.seconds.findIndex((l) => l.id === "tock"), slowest = plb2.seconds.at(-1)!.seconds;
const first = plb2.seconds[0], mine = plb2.seconds[place - 1];

const CHECKS: { result: string; by: string; href: string; says: string }[] = [
  { result: proofs.theorems.toLocaleString("en-US"), by: `${proofs.kernels} Lean proof checkers`, href: `${REPO}/blob/main/replays/outside.json`,
    says: `theorems in ${proofs.files} files, and every checker accepts all of them. Each one also refused a false proof first.` },
  { result: `${signatures.cases} of ${signatures.cases}`, by: "Project Wycheproof", href: "https://github.com/C2SP/wycheproof",
    says: `signature cases answered right. ${signatures.refused} of them are bad signatures, and it refuses them all.` },
  { result: `${ordinal(place)} of ${plb2.seconds.length}`, by: "plb2", href: `${REPO}/tree/main/bench/outside/plb2`,
    says: `on speed, over ${plb2.tasks} programs. tock’s answers all match C’s, and it takes ${(mine.seconds / first.seconds).toFixed(1)} times as long as ${first.name.split(",")[0]}.` },
  { result: `Last on ${lang.last} of ${lang.cells}`, by: "lang-bench", href: `${REPO}/tree/main/bench/outside/lang-bench`,
    says: `timings, beside C++, Rust, Go and Blood. ${lang.tasks} programs, each at three sizes.` },
];

/** What people who did not write tock have to say about it, by way of their tools. The races it loses stand beside the checks it passes. */
export default function Outside({ source }: { source: { href: string; label: string } }) {
  return (
    <div>
      <dl data-outside className="m-0 border-t border-line-strong">
        {CHECKS.map(({ result, by, href, says }) => (
          <div key={by} className="grid gap-x-8 gap-y-1 border-b border-line py-5 md:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] md:items-baseline md:py-7">
            <dt className="font-display text-section leading-none tabular-nums md:text-title">{result}</dt>
            <dd className="m-0 max-w-[56ch] text-ink-2">{says}<a href={href} className="flex min-h-11 w-fit items-center text-small md:min-h-8">{by}</a></dd>
          </div>
        ))}
      </dl>
      <h3 className="m-0 mt-10 text-subhead md:mt-14">plb2, seconds for all {plb2.tasks} programs</h3>
      <ol data-plb2 className="m-0 mt-4 grid list-none border-t border-line-strong p-0">
        {plb2.seconds.map(({ id, name, seconds }) => (
          <li key={id} className="grid min-h-9 grid-cols-[minmax(0,8.5rem)_minmax(0,1fr)_3.25rem] items-center gap-x-3 border-b border-line text-small md:grid-cols-[13rem_minmax(0,1fr)_4rem] md:gap-x-4">
            <span className={`truncate ${id === "tock" ? "font-medium text-ink" : "text-ink-2"}`}>{name}</span>
            <span aria-hidden="true" className="h-3 rounded-r-[4px]"
              style={{ width: `${(100 * seconds) / slowest}%`, background: id === "tock" ? "var(--mark-socket)" : "color-mix(in oklab, var(--text-tertiary) 70%, var(--surface-page))" }} />
            <span className={`text-right font-mono text-code tabular-nums ${id === "tock" ? "text-ink" : "text-ink-2"}`}>{seconds.toFixed(1)}</span>
          </li>
        ))}
      </ol>
      <p className="m-0 mt-4 max-w-[68ch] text-small text-ink-2">The speed runs time the experimental tock. The signature check is the one in the tock you install. Languages that lack one of the {plb2.tasks} programs are left out.</p>
      <a href={source.href} className="mt-1 inline-flex min-h-11 items-center text-small">{source.label}</a>
    </div>
  );
}
