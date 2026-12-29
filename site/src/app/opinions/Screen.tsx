import { Drawer, PageEnd, Plate } from "@/components/Plate";
import Reveal from "@/components/Reveal";
import Inline from "@/components/Inline";
import content from "@/generated/content.json";
import { refusal, sentence } from "@/lib/refusal";
import type { Example } from "@/lib/types";
import s from "./opinions.module.css";

const examples = content.examples as Example[];
const showcase = ["open_vault", "edit_a_print", "moves_money"].map((id) => examples.find((e) => e.id === id)!);

export function Layout({ children }: { children: React.ReactNode }) {
  return (
    <>
      <Reveal />
      <Plate page="/opinions" title="It says no." action={{ href: "#checks-h", label: "What it won’t compile" }}>
        {content.checks.length} checks. Each refuses a program and says how to fix it.
      </Plate>
      {children}
      <PageEnd from="/opinions" />
    </>
  );
}

const CHECKS = "https://github.com/tickerzhq/tock/blob/main/docs/checks";

export function Refused() {
  return (
    <section id="checks-h" aria-label="The checks" className="frame scroll-mt-16 pt-14 md:pt-28">
      <ol className="m-0 list-none border-t border-line-strong p-0">
        {content.checks.map(({ code, title, says, tryCode }) => {
          const no = refusal(says);
          return (
            <li key={code} id={code} className="grid scroll-mt-16 grid-cols-1 gap-x-6 gap-y-4 border-b border-line py-8 lg:grid-cols-12">
              <h2 className="m-0 min-w-0 font-display text-subhead font-normal text-ink lg:col-span-4"><Inline text={sentence(title).slice(0, -1)} /></h2>
              <div className="min-w-0 lg:col-span-8">
                <p className="m-0 font-mono text-lede wrap-anywhere text-ink-2">
                  {no.before}<strong className="font-normal text-error underline decoration-wavy decoration-1 underline-offset-4">{no.wrong}</strong>{no.after}
                </p>
                <p className="m-0 mt-3 text-body text-ink"><Inline text={sentence(no.why)} /></p>
                <p className="m-0 mt-1 text-small text-ink-2"><Inline text={sentence(no.fix)} /></p>
                <p className="m-0 mt-2 flex flex-wrap items-center gap-x-6 text-small">
                  {tryCode ? <a className="inline-flex min-h-11 items-center" href={`/play#code=${tryCode}`}>Try it<span className="visually-hidden">: {code}</span></a> : null}
                  <a className="inline-flex min-h-11 items-center" href={`${CHECKS}/${code}.md`}>{code}<span className="visually-hidden">, the check in full</span></a>
                </p>
              </div>
            </li>
          );
        })}
      </ol>
    </section>
  );
}

function Fold({ id, title, children }: { id: string; title: string; children: React.ReactNode }) {
  return <div className="frame"><Drawer id={id} title={title}>{children}</Drawer></div>;
}

export function Says() {
  return (
    <Fold id="says-h" title="What it prints">
      <p className={s.sub}>Three programs from the repo, and what the compiler prints for each.</p>
      <div className={`stack ${s.terms}`}>
        {showcase.map((ex) => (
          <figure key={ex.id} className={s.term}>
            <figcaption>
              <span>{ex.title}</span>
              <span className={s.muted}>{ex.path}</span>
            </figcaption>
            <pre>
              {ex.diags.map((d, i) => (
                <span key={i} className={d.severity === "error" ? s.err : s.warn}>
                  {d.rendered}
                </span>
              ))}
              <span className={ex.ok ? s.good : s.bad}>{ex.ok ? "ok" : "failed"}</span>
            </pre>
          </figure>
        ))}
      </div>
    </Fold>
  );
}

export function Codes() {
  return (
    <Fold id="codes-h" title="Six errors, forever">
      <p className={s.sub}>
        Every program gets <code>enum ErrorCode</code>, and these six are the same in all of them.
      </p>
      <table className={s.codes}>
        <caption className="visually-hidden">the six fixed error codes in every tock program</caption>
        <tbody>
          {content.fixedErrors.map(([name, msg], i) => (
            <tr key={name}>
              <th scope="row" className="num">
                0x{i + 1}
              </th>
              <td>
                <code>{name}</code>
              </td>
              <td>{msg}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </Fold>
  );
}
