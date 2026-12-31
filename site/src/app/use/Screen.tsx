import Footer from "@/components/Footer";
import SendRule from "@/components/SendRule";
import { Listing } from "@/components/site/Listing";
import { Command, Head, Section, Sheet } from "@/components/site/Page";
import { version } from "@/generated/tock.js";
import { SITE } from "@/lib/site";
import { RULE } from "@/lib/use-example";

type Words = { title: string; description: string };
const repo = "https://github.com/tickerzhq/tock/blob/main/";
const two = "grid gap-6 lg:grid-cols-2";

export function Layout({ children }: { children: React.ReactNode }) {
  return <><Head title="Use tock" object="/use">In your code, your agent, or anything that can send a request.</Head><Sheet>{children}</Sheet><Footer /></>;
}

export function Code({ title, description }: Words) {
  return (
    <Section id="code" label="JavaScript" title={title} lead={description} more={[{ href: "/docs/use", label: "Every function and limit" }, { href: `${repo}js/tock.d.ts`, label: "Types" }]}>
      <div className="grid gap-6">
        <Command text={`npm i ${SITE}/js/tock-${version}.tgz`} />
        <div className={two}>
          <Listing name="shipping.tock" code={RULE} />
          <Listing name="app.js" code={`import { readFileSync } from "node:fs";
import { run, test, primer } from "@tickerz/tock";

// what your model reads to write one
const prompt = primer + "\\nWrite the shipping rule.";

const rule = readFileSync("shipping.tock", "utf8");
if (!(await test(rule)).ok) throw new Error("wrong rule");

// its own thread, stopped after a second
await run(rule, { total: 20, items: 3 }); // 9`} />
        </div>
      </div>
    </Section>
  );
}

export function Agent({ title, description }: Words) {
  return (
    <Section id="agent" label="MCP" title={title} lead={description} more={[{ href: "/docs/use#in-your-agent", label: "Other clients" }]}>
      <div className={two}>
        {[["The address", `${SITE}/mcp`], ["Claude Code", `claude mcp add --transport http tock ${SITE}/mcp`]].map(([name, text]) => (
          <div key={name} className="min-w-0"><h3 className="m-0 mb-2 font-sans text-small font-normal text-ink-2">{name}</h3><Command text={text} /></div>
        ))}
      </div>
    </Section>
  );
}

export function Anywhere({ title, description }: Words) {
  return (
    <Section id="http" label="HTTP" title={title} lead={description} more={[{ href: "/openapi.json", label: "OpenAPI" }]}>
      <div className={two}>
        <Listing name="rule.py" code={`import requests

rule = open("shipping.tock").read()
order = {"total": 20, "items": 3}

r = requests.post("${SITE}/api/run",
    json={"program": rule, "input": order})
print(r.json())`} />
        <SendRule />
      </div>
    </Section>
  );
}

export function Checks({ title, description }: Words) {
  return (
    <Section id="ci" label="GitHub" title={title} lead={description} more={[{ href: `${repo}action/index.mjs`, label: "What it runs" }]}>
      <Listing name=".github/workflows/tock.yml" code={`on: [push, pull_request]
permissions:
  contents: read
jobs:
  tock:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: tickerzhq/tock@main`} />
    </Section>
  );
}
