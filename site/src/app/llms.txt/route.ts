import content from "@/generated/content.json" with { type: "json" };
import { WASM_URL } from "@/generated/wasm";
import { version } from "@/generated/tock.js";
import { catalog, guideResponse, languageRules, replay, sourceRules } from "@/lib/discovery";
import { groups, type Section } from "@/lib/library";
import { twinPath } from "@/lib/markdown";
import { siteUrl } from "@/lib/site";

// llms.txt (llmstxt.org): what tock is and every keyword, for an AI agent asked to write it.
// Built from the same content.json as the pages, so it can't drift from the compiler.

export const dynamic = "force-static";

const plain = (s: string) => s.replace(/\*\*/g, "");

const NAMES: Record<Section, string> = { docs: "Docs", benchmarks: "Benchmarks", research: "Research" };
/** One section of the library, by group: a line for each page, its Markdown twin behind the title and its answer after it. */
const listed = (base: string, section: Section) => [
  `## ${NAMES[section]}`, "", `[${base}/${section}](${base}/${section})`, "",
  ...groups(section).flatMap((g) => [`### ${g.name}`, "", ...g.list.map((e) => `- [${e.title}](${base}${twinPath(e.path)})${e.date ? ` (${e.date})` : ""}: ${e.summary}`), ""]),
];

export function GET() {
  const base = siteUrl();
  const gm = content.examples.find((e) => e.id === "counter");
  const lines = [
    "# tock",
    "",
    "> tock is a language any AI can learn, change and teach to another AI. Two minds that share no words invent a signal, understand each other, and teach it to a stranger. The words in a `.tock` program are how a person reads one, not the point of the language. It asks whether AI can redesign its own language, in code and beyond it: agents evolve programs, two populations invent signals and meet, and small neural networks pass eight bits with no dictionary. Successful translations export as tock source and are checked in Lean. Tickerz runs tock counters in production.",
    "",
    `tock started as a Solana language. Its history is at ${base}/history. Early programs used other words, which the compiler now refuses (SHI011): \`tock plain <file> --write\` rewrites one. [The old words](https://github.com/tickerzhq/tock/blob/main/docs/old-words.md)`,
    "",
    `tock ${content.version} is a source-to-source compiler: it reads \`.tock\` files as Rust tokens, turns them into Anchor Rust, and writes the \`.rs\` next to it. The generated Rust is ordinary Anchor you can read and audit. Errors keep the file, line and column of the \`.tock\` you wrote. Install: \`cargo install --git https://github.com/tickerzhq/tock\`, then \`tock new counter && cd counter && tock check\`.`,
    `Browser compiler: ${base}${WASM_URL}`,
    "",
    `[Agent guide](${base}/agents.txt) · [Machine directory](${base}/machines.txt) · [Site map](${base}/sitemap.xml)`,
    "",
    `Every page has a Markdown twin: [${base}/md](${base}/md) for the home and ${base}/md/<path> for a page. The page's own address returns the same Markdown when the request sends Accept: text/markdown.`,
    "",
    `Use tock from your own code, agent or checks ([how](${base}/md/docs/use)): MCP server at ${base}/mcp, no key. HTTP: POST ${base}/api/run and ${base}/api/check ([OpenAPI](${base}/openapi.json)). JavaScript: \`npm i ${base}/js/tock-${version}.tgz\`. GitHub Action: \`uses: tickerzhq/tock@main\`.`,
    "",
    // Every write-up of the repository, from the index its pages are made from, so a new one is here at the next build.
    `Docs, benchmarks and research as data, each with its answer, its day and its files: [library.json](${base}/library.json)`,
    "",
    ...(["docs", "benchmarks", "research"] as const).flatMap((s) => listed(base, s)),
    "## The site",
    "",
    `- [The tour](${base}/tour): ${content.tour.length} short lessons, each checked by the real compiler in the browser`,
    `- [Playground](${base}/play): write tock and see the Rust it becomes`,
    `- [Lean replay](${base}/play/lean): choose a CSV date column locally or use the archived example. Download an unsigned receipt and a daily count proof to check independently in Lean.`,
    `- [Origin](${base}/origin) shows two networks inventing a code, a stranger failing to read it, and two marks of a language an AI invented, its symbols swapped for random marks, that others learned from examples.`,
    `- [Genesis](${base}/genesis) turns agent predictions into programs. [Worlds and source](${base}/api/genesis) · [Volunteer protocol](${base}/lab/genesis.json) · [Translation task](${base}/api/contact) · [OpenAPI](${base}/openapi.json).`,
    `- [Symbol dictionary](${base}/api/symbols) gives you eight programs and the rules to replay each world. [Translation results](${base}/api/contact/results) includes the tock translators and Lean checks.`,
    `- [First contact](${base}/world) evolves two populations of agents. Compare cross-population communication before and after migration. Export one pair as tock and Lean.`,
    `- [Live signals](${base}/live) compares small neural networks passing bits or continuous activations. [Open challenge](${base}/lab/join.json) for outside agents.`,
    `- [Signal experiment](${base}/lab) trains two network pairs locally to reconstruct patterns using eight bits. The proof checks the learned tables for one run.`,
    `- [History](${base}/history): where tock started, a Solana language. [Exploits](${base}/exploits): ${content.exploits.length} real exploits rewritten in tock, each refused by the compiler`,
    `- [Roadmap](${base}/roadmap): what exists today, the measured targets, and labeled projections`,
    `- [How it's built](${base}/built): the [site's .tock files](https://github.com/tickerzhq/tock/tree/main/site/web) define its routes and navigation. The site adapter compiles them to Next.js pages with React components. [Lean proof that every menu link goes to a page](${base}/site.lean).`,
    "- [README](https://github.com/tickerzhq/tock#readme): commands, flags, editor support",
    `- [Design tokens](${base}/tokens/tock.resolver.json): the site's colors, type, space and motion (DTCG 2025.10)`,
    "- [DESIGN.md](https://github.com/tickerzhq/tock/blob/main/site/DESIGN.md): how the site looks and why",
    "",
    "## Tickerz recounts",
    "",
    `[Run the October 2026 recount](${base}/proofs#recount) on saved New Orleans records. Tickerz uses tock-generated counters for [permit filings](https://tickerz.com/x/perm) and [short-term rental applications](https://tickerz.com/x/strpa). Both indexes are display-only. Missing dates have no reported value. [Sources and reproduction steps](https://github.com/tickerzhq/tock/tree/main/site/public/recount)`,
    "",
    "## Rules",
    "",
    "A `rule` file is the plain-english rule and its counter in one. `tock rule <file>` prints the words a person approves and the rule hash, or refuses the file when its words and its code disagree (SHI009). `--emit ts` writes the counter, `--emit anchor` the settlement program, and `tock count <file> <data>` recounts a CSV or JSON file under it.",
    `The $${content.rule.ticker} rule reproduces the [final ${content.layoffsReport.period} Tickerz report](${content.layoffsReport.url}) with ${content.layoffsReport.value} claims and rule hash ${content.rule.hash}. This is an independent cross-check. [Source](https://github.com/tickerzhq/tock/blob/main/${content.rule.file}) · [Syntax](${languageRules})`,
    `[Tickerz rule catalog](${catalog}) · [Recount a rule](${replay}). The catalog includes research counters. Verify eligibility and the Oracle rule hash separately before settlement.`,
    "",
    "### Filters and windows",
    "",
    "`count rows where \"label\" >= 70 over 7 days;` counts only the rows whose figure passes one comparison, over the 7 days ending each day. [Filters and windows](https://github.com/tickerzhq/tock/blob/main/docs/rules.md#filters-and-windows)",
    "",
    ...sourceRules.filter(r => !r.index).map(r => `- [$${r.ticker}](${r.source}) · ${r.aggregation} · [counter](${r.counter}) · rule SHA-256 ${r.hash}`),
    "",
    "### Monthly Bureau of Labor Statistics releases",
    "",
    "The BLS rules read one release at a time. Monthly keys use YYYY-MM-01. Include the prior month in the same response for a change. The counter skips annual averages and leaves gaps across missing months.",
    "",
    ...sourceRules.filter(r => r.series).map(r => `- [$${r.ticker}](${r.source}) · ${r.series} · ${r.release} · [counter](${r.counter}) · rule SHA-256 ${r.hash}`),
    "",
    "## Daily replay",
    "",
    "`tock count <rule> <csv> --since <date> --today <date> --emit lean` exports a proof of the daily tally over up to 512 normalized dated rows. Lean checks the tally over those supplied dates. Source authenticity and CSV decoding are outside the proof scope.",
    "",
    "## Language experiments",
    "",
    `[Edit one program in three views](${base}/docs#views). The prototype parses structured English, real tock and JSON into one money tree: units, owners and money moves. Change syntax to try the candidate from the [agent pilot](${base}/research#evolution). Every grammar it offers passed the gate: tock check passes the sound benchmark programs and refuses the broken ones with the expected code. The proof agent sami, general Lean proofs and signed program receipts are planned.`,
    "",
    "## Agent spending policies",
    "",
    "Write an `allowance` with per-transfer limits and allowed recipients. The CLI command `tock allowance agent.tock` generates Solana wallet policies for Coinbase CDP, Turnkey and Privy. Each wallet enforces its own policy.",
    "",
    "## Words",
    "",
    "| tock | Rust / Anchor |",
    "|---|---|",
    ...content.keywords.map((k) => `| ${k.tock} | ${k.rust} |`),
    "",
    "## Checks that guard money (stable codes; `tock explain <code>` prints the page)",
    "",
    "Name each money unit with `unit USDC = 6;` and give balances and amounts that type. Name prices with what they price: `price SOL_USDC = 8 USDC / SOL;` (8 decimals of USDC per whole SOL), so conversions are checked for unit and decimals. Mark money owed to the program `#[owed]` on its account field. Move tokens with `transfer!(from => to, amount, authority)`, so the compiler can check that balances change by exactly what comes in and goes out.",
    "",
    ...Object.entries(content.checkTitles).map(
      ([code, title]) => `- [${code}](https://github.com/tickerzhq/tock/blob/main/docs/checks/${code}.md): ${title}`,
    ),
    "",
    "## Exploits the compiler refuses",
    "",
    ...content.exploits.map((e) => `- ${e.name} (${e.date}): ${e.lost}. Refused with ${e.check}. ${e.what} Source: ${e.source}`),
    "",
    "## Fixed error codes (the same in every tock program)",
    "",
    ...content.fixedErrors.map(([name, msg], i) => `- 0x${i + 1} \`${name}\`: ${msg}`),
    "",
    "## A whole program",
    "",
    "```rust",
    (gm?.source ?? "").trimEnd(),
    "```",
    "",
    "## The tour",
    "",
    ...content.tour.map((l) => `- [${l.title}](${base}/tour/${l.slug}) (${l.chapter}): ${plain(l.body.split("\n\n")[0])}`),
    "",
    // The three sites as one system, in the words each one uses for itself (labs/app/content/home.ts).
    "## One system",
    "",
    "- [Tickerz](https://tickerz.com) is verifiable reality for markets and AI. Everything gets a ticker. [llms.txt](https://tickerz.com/llms.txt)",
    "- [Tickerz Labs](https://labs.tickerz.com) is where Tickerz tests how what one AI learns passes to the next. Each result is computed from a public data file. [Results](https://labs.tickerz.com/results.md) · [llms.txt](https://labs.tickerz.com/llms.txt)",
    "",
  ];
  return guideResponse("/llms.txt", lines.join("\n"));
}
