import { Drawer, PageEnd, Plate } from "@/components/Plate";
import Reveal from "@/components/Reveal";
import Inline from "@/components/Inline";
import content from "@/generated/content.json";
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
      <div className="border-t border-line-strong">
        {content.checks.map(({ code, title, says, tryCode }) => (
          <Drawer key={code} title={<><span className="text-error">{code}</span> <Inline text={title} /></>}>
            <pre className={s.says}>{says}</pre>
            <p className="m-0 mt-3 flex flex-wrap gap-6">
              {tryCode ? <a className="inline-flex min-h-11 items-center" href={`/play#code=${tryCode}`}>Try it<span className="visually-hidden">: {code}</span></a> : null}
              <a className="inline-flex min-h-11 items-center" href={`${CHECKS}/${code}.md`}>Read the check<span className="visually-hidden">: {code}</span></a>
            </p>
          </Drawer>
        ))}
      </div>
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
