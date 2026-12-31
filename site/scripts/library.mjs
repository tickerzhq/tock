// Every write-up in the repo becomes a page by being there: docs/*.md and docs/checks/*.md under /docs, a study's
// README under /research, a race or an outside suite under /benchmarks. Nothing lists them. This file reads them, takes
// the title, the answer and the date out of the text, and writes
//   src/generated/library.json       what exists: the index the pages, search, llms.txt, sitemap and Markdown twins read
//   src/generated/library/<section>/<slug>.json   the rendered body, made at every build and not kept in git
// A study says its answer in bold in its opening and the day it ran, or this stops the build (library.test.mjs too).
// Tickerz Labs keeps its results as data (labs/app/results.ts), so each one is written up here from that: the question,
// the answer, what it was compared with and what it means, then the longer page if it has one.
// To place a file somewhere else, end it with:  <!-- site: section=benchmarks group=Speed slug=languages order=1 -->
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, posix, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { results } from "../../labs/app/results.ts";
import { pages } from "../../labs/app/content/pages.ts";
import { markdown } from "../../labs/app/content/blocks.ts";

const script = fileURLToPath(import.meta.url);
const site = dirname(dirname(script));
const repo = dirname(site);
const GITHUB = "https://github.com/tickerzhq/tock";
const SITE = "https://tock.tickerz.com";
export const SECTIONS = ["docs", "benchmarks", "research"];

const read = (path) => readFileSync(join(repo, path), "utf8");
const SKIP = new Set(["node_modules", "build", "target", "out", "runs", "runs-1", "runs-2", "log", "exploits", "checks"]);

/** Every README under a folder, however deep, past the folders that hold builds and raw answers. */
function readmes(folder) {
  return readdirSync(join(repo, folder), { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? (SKIP.has(e.name) ? [] : readmes(`${folder}/${e.name}`)) : e.name === "README.md" ? [`${folder}/README.md`] : []);
}
const flat = (folder) => readdirSync(join(repo, folder)).filter((f) => f.endsWith(".md")).map((f) => `${folder}/${f}`);

const MONTHS = "jan feb mar apr may jun jul aug sep oct nov dec".split(" ");
/** The day a text gives: "Run on 2026-12-24" first, else the first day it names. */
export function dayOf(text) {
  const iso = "(20\\d\\d-\\d\\d-\\d\\d)", spoken = "((?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*\\.? \\d{1,2},? 20\\d\\d)";
  const hit = new RegExp(`\\b[Rr]un on (?:${iso}|${spoken})`).exec(text) ?? new RegExp(`${iso}|${spoken}`).exec(text);
  if (!hit) return null;
  if (hit[1]) return hit[1];
  const [, month, day, year] = /^([A-Za-z]+)\.? (\d{1,2}),? (\d{4})$/.exec(hit[2]);
  return `${year}-${String(MONTHS.indexOf(month.slice(0, 3).toLowerCase()) + 1).padStart(2, "0")}-${day.padStart(2, "0")}`;
}

/** Whether an address is on a site, not only starts with its name. */
const on = (href, site) => URL.canParse(href) && new URL(href).origin === site;

/** Without its comments, also when taking one out leaves another. */
const uncommented = (md) => {
  let was;
  do { was = md; md = md.replace(/<!--[\s\S]*?-->/g, ""); } while (md !== was);
  return md;
};

/** Markdown to the words alone. */
export const plain = (md) => uncommented(md).replace(/\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/[*`]|(?<![\w])_|_(?![\w])/g, "").replace(/\s+/g, " ").trim();

/** Whole sentences, as many as fit in 200 characters and always one. One that ends in a colon leads into a list that isn't here. */
export function short(text) {
  const all = text.split(/(?<=[.?!]["”)]?) (?=[A-Z0-9"“])/).filter((s, i) => i === 0 || !s.endsWith(":"));
  let out = all[0];
  for (const s of all.slice(1)) { if (out.length + 1 + s.length > 200) break; out += ` ${s}`; }
  return out.length > 280 ? out.slice(0, 277).replace(/\s+\S*$/, "") + "…" : out.replace(/:$/, ".");
}

const LABS = "https://labs.tickerz.com";
/** The section of a Labs page a result is written up in, by the id of its heading. */
const part = (blocks, id) => { const at = blocks.findIndex((b) => b.id === id); if (at < 0) return []; const end = blocks.findIndex((b, i) => i > at && b.h2); return blocks.slice(at, end < 0 ? undefined : end); };
/** What the methods page says of a result that has a page of its own here. */
const own = new Set(results.flatMap((r) => part(pages.find((p) => p.path === "methods").blocks, r.id)));
/** A Labs result as Markdown, by its id. The page `methods` says how all of them were run. */
const labs = new Map([
  ...results.map((r) => {
    const [path, id] = r.page.split("#");
    const long = pages.find((p) => "/" + p.path === r.page && p.path);
    const more = long ? markdown(long.blocks.slice(long.blocks.findIndex((b) => "table" in b), long.blocks.findIndex((b) => b.h2 === "One system"))) : id ? markdown(part(pages.find((p) => "/" + p.path === path)?.blocks ?? [], id).slice(1)) : "";
    return [`labs/app/results.ts#${r.id}`, { date: r.date, slug: r.id, data: `labs/public${r.data}`, text: `# ${r.question}\n\n**${r.value} ${r.unit}.** ${r.compare}\n\n${r.means}\n\n## How it was run\n\n${r.method} [How the Labs experiments work](/methods)\n\n${more}\n` }];
  }),
  ["labs/app/content/methods.ts", { date: "2026-12-14", slug: "labs-methods", data: null, text: (() => { const p = pages.find((x) => x.path === "methods"); return `# ${p.title}\n\n**${p.blocks[0].p}**\n\n${markdown(p.blocks.slice(1, p.blocks.findIndex((b) => b.h2 === "One system")).filter((b) => !own.has(b)))}\n`; })() }],
]);
const HERE = new Map([["", "/research"], ["/", "/research"], ["/methods", "/research/labs-methods"], ...results.map((r) => ["/" + r.id, `/research/${r.id}`]), ...results.map((r) => ["/#" + r.id, `/research/${r.id}`]), ...results.map((r) => ["/methods#" + r.id, `/research/${r.id}`])]);
/** A write-up's text: a file, or a Labs result made from its data. */
const source = (file) => labs.get(file)?.text ?? read(file).replace(/^---\n[\s\S]*?\n---\n/, "");

const slugOf = (text) => plain(text).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

function place(file) {
  if (labs.has(file)) return { section: "research", group: "Labs", slug: labs.get(file).slug, order: 50 };
  const note = /<!-- site: (.+?) -->/.exec(read(file))?.[1] ?? "";
  if (note === "off") return null;
  const said = Object.fromEntries([...note.matchAll(/(\w+)=(?:"([^"]*)"|(\S+))/g)].map(([, k, quoted, bare]) => [k, quoted ?? bare]));
  const bad = Object.keys(said).find((k) => !["section", "group", "slug", "order", "title"].includes(k));
  if (bad) throw new Error(`library: ${file} says ${bad}=, which means nothing`);
  const check = /^docs\/checks\/(\w+)\.md$/.exec(file);
  const usual = check ? { section: "docs", group: "Checks", slug: check[1].toLowerCase(), order: 20 }
    : file.startsWith("docs/") ? { section: "docs", group: "Reference", slug: file.slice(5, -3).toLowerCase() }
    : /^bench\/(compiler|outside)\//.test(file) ? { section: "benchmarks", group: file.startsWith("bench/outside/") ? "Other people's suites" : "Our own races", slug: posix.basename(posix.dirname(file)) }
    : file.startsWith("bench/") ? { section: "research", group: "Studies", slug: posix.basename(posix.dirname(file)) }
    : { section: "docs", group: "Reference", slug: posix.basename(posix.dirname(file)).toLowerCase() };
  const at = { ...usual, ...said, order: Number(said.order ?? usual.order ?? 50) };
  if (!SECTIONS.includes(at.section)) throw new Error(`library: ${file} asks for a section called ${at.section}`);
  if (!/^[a-z0-9-]+$/.test(at.slug)) throw new Error(`library: ${file} has the address ${at.slug}`);
  return at;
}

/** The files a study was counted from, beside its README. */
function dataOf(file) {
  if (labs.has(file)) { const d = labs.get(file).data; return d ? [{ file: d, bytes: statSync(join(repo, d)).size }] : []; }
  if (!file.startsWith("bench/") && !file.startsWith("proof/")) return [];
  const folder = posix.dirname(file);
  return readdirSync(join(repo, folder)).filter((f) => f.endsWith(".json") && f !== "package.json" && f !== "package-lock.json").sort()
    .map((f) => ({ file: `${folder}/${f}`, bytes: statSync(join(repo, folder, f)).size }));
}

export function collect() {
  const files = [...flat("docs"), ...flat("docs/checks"), ...readmes("bench").filter((f) => f !== "bench/README.md"), "proof/README.md", "skills/tock/SKILL.md", "CHANGELOG.md", ...labs.keys()];
  const entries = files.flatMap((file) => {
    const at = place(file);
    if (!at) return [];
    const text = source(file);
    const heading = /^# (.+)$/m.exec(text)?.[1];
    if (!heading) throw new Error(`library: ${file} has no title`);
    const body = text.slice(text.indexOf(heading) + heading.length);
    const opening = body.split(/\n## /)[0];
    const paragraphs = opening.split(/\n\s*\n/).map((p) => p.trim()).filter((p) => p && !/^(```|\||<|#|- |\d+\. |!\[)/.test(p));
    const answer = paragraphs.map((p) => /^\*\*([\s\S]+?)\*\*/.exec(p)?.[1]).find(Boolean);
    const date = labs.get(file)?.date ?? dayOf(text);
    if (at.section !== "docs") {
      if (!answer && !process.env.DRAFT) throw new Error(`library: ${file} never says its answer in bold before the first "## "`);
      if (!date) throw new Error(`library: ${file} never says the day it ran`);
    }
    const lead = plain(paragraphs[0] ?? body.split(/\n\s*\n/).map((p) => p.trim()).find((p) => p && !/^[#|`<-]/.test(p)) ?? "");
    // A short answer ("Yes, by the bar set before the run.") carries the sentence after it, so a list of answers still says something.
    const opener = answer && paragraphs.find((p) => p.startsWith(`**${answer}**`)), after = opener ? plain(opener.slice(answer.length + 4)).split(/(?<=[.?!]) (?=[A-Z])/)[0] : "";
    const said = plain(answer ?? "").replace(/^(In short|The answer): (.)/, (_, _w, c) => c.toUpperCase());
    const summary = short(said.length && said.length < 48 && after ? `${said} ${after}` : said || lead);
    return [{
      section: at.section, group: at.group, order: at.order, slug: at.slug, path: `/${at.section}/${at.slug}`,
      title: plain(at.title ?? heading), summary,
      date: at.section === "docs" ? null : date, open: /^(?:No result yet|No GPU run has been made)/.test(summary),
      minutes: Math.max(1, Math.round(text.split(/\s+/).length / 230)), file: file.split("#")[0], data: dataOf(file),
      headings: [...body.replace(/```[\s\S]*?```/g, "").matchAll(/^## (.+)$/gm)].map(([, h]) => ({ id: slugOf(h), text: plain(h) })),
    }];
  });
  const seen = new Map();
  for (const e of entries) {
    if (seen.has(e.path)) throw new Error(`library: ${e.file} and ${seen.get(e.path)} both want ${e.path}`);
    seen.set(e.path, e.file);
  }
  return entries.sort((a, b) => SECTIONS.indexOf(a.section) - SECTIONS.indexOf(b.section)
    || (a.section === "docs" ? a.order - b.order || a.title.localeCompare(b.title, "en", { numeric: true }) : (b.date).localeCompare(a.date) || a.order - b.order || a.title.localeCompare(b.title)));
}

export const asIndex = (entries) => JSON.stringify(entries, null, 1) + "\n";

/** Where a link in a write-up goes: its page here if the file has one, else the file on GitHub. */
export function linker(entries) {
  const routes = new Map(entries.flatMap((e) => [[e.file, e.path], ...(e.file.endsWith("/README.md") ? [[posix.dirname(e.file), e.path]] : [])]));
  const inRepo = (path, hash) => {
    const clean = path.replace(/\/$/, "");
    if (routes.has(clean)) return routes.get(clean) + hash;
    const there = join(repo, clean);
    if (!existsSync(there)) return null;
    return `${GITHUB}/${statSync(there).isDirectory() ? "tree" : "blob"}/main/${clean}${hash}`;
  };
  return (href, file) => {
    if (href.startsWith("#")) return href;
    const lab = file.startsWith("labs/app/") && (href.startsWith("/") ? href : on(href, LABS) ? href.slice(LABS.length) : null);
    if (typeof lab === "string") return HERE.get(lab) ?? LABS + lab;
    if (on(href, SITE)) return href.slice(SITE.length) || "/";
    const ours = new RegExp(`^${GITHUB}/(?:blob|tree)/main/([^#]+)(#.*)?$`).exec(href);
    if (ours) return inRepo(ours[1], ours[2] ?? "") ?? href;
    if (/^[a-z]+:/i.test(href)) return href;
    const [path, hash] = href.split("#");
    const target = inRepo(posix.normalize(posix.join(posix.dirname(file), path)), hash ? "#" + hash : "");
    if (!target) throw new Error(`library: ${file} links to ${href}, which isn't there`);
    return target;
  };
}

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const LANGS = { js: "javascript", mjs: "javascript", ts: "typescript", rs: "rust", sh: "shellscript", bash: "shellscript", tock: "tock", shi: "tock", text: "text", "": "text" };

/** Reads one entry as a page: its HTML and its Markdown twin. */
export async function renderer(entries) {
  // only the site has these, and the Labs tests read the list of pages too
  const [{ Marked }, { createHighlighter, createCssVariablesTheme }, { createJavaScriptRegexEngine }] = await Promise.all([import("marked"), import("shiki"), import("shiki/engine/javascript")]);
  const grammar = JSON.parse(read("editors/vscode/syntaxes/tock.tmLanguage.json"));
  const highlighter = await createHighlighter({
    themes: [createCssVariablesTheme({ name: "tock", variablePrefix: "--code-", fontStyle: false })],
    langs: [{ ...grammar, name: "tock" }, "rust", "javascript", "typescript", "json", "shellscript", "c", "python", "lean", "toml", "diff"],
    engine: createJavaScriptRegexEngine({ forgiving: true }),
  });
  const known = new Set([...highlighter.getLoadedLanguages(), "text"]);
  const to = linker(entries);
  return (entry) => {
    const key = labs.has(entry.file) || entry.group !== "Labs" ? entry.file : `${entry.file}#${entry.slug}`;
    const text = uncommented(source(key));
    const used = new Map();
    let tables = 0;
    const md = new Marked({ gfm: true });
    md.use({ renderer: {
      heading({ tokens, depth, text: words }) {
        if (depth === 1) return "";
        const base = slugOf(words), n = used.get(base) ?? 0;
        used.set(base, n + 1);
        const id = n ? `${base}-${n}` : base;
        return `<h${depth} id="${id}"><a href="#${id}">${this.parser.parseInline(tokens)}</a></h${depth}>\n`;
      },
      link({ href, title, tokens }) {
        const url = to(href, entry.file), out = /^https?:/.test(url);
        return `<a href="${esc(url)}"${title ? ` title="${esc(title)}"` : ""}${out ? ' rel="noopener"' : ""}>${this.parser.parseInline(tokens)}</a>`;
      },
      image({ href, text: alt }) { return `<img src="${esc(href)}" alt="${esc(alt)}" loading="lazy">`; },
      html({ text: raw }) { return esc(raw); },
      code({ text: source, lang }) {
        const first = (lang ?? "").split(/[\s,]/)[0], want = LANGS[first] ?? first;
        return highlighter.codeToHtml(source, { lang: known.has(want) ? want : "text", theme: "tock" });
      },
      table(token) {
        const cell = (c, tag, label) => `<${tag}${c.align ? ` data-align="${c.align}"` : ""}${tag === "th" ? ' scope="col"' : ` data-label="${esc(plain(label))}"`}>${this.parser.parseInline(c.tokens)}</${tag}>`;
        return `<div class="scroller" tabindex="0" role="region" aria-label="Table ${++tables}"><table><thead><tr>${token.header.map((c) => cell(c, "th")).join("")}</tr></thead><tbody>${token.rows.map((r) => `<tr>${r.map((c, i) => cell(c, "td", token.header[i].text)).join("")}</tr>`).join("")}</tbody></table></div>\n`;
      },
    } });
    // The Markdown twin: the same text, with every link made whole so it works away from the repo.
    const twin = text.replace(/(?<=\]\()([^)\s]+)(?=\))/g, (href) => { const url = to(href, entry.file); return url.startsWith("/") ? SITE + url : url; });
    return { html: md.parse(text), md: twin.trim() + "\n" };
  };
}

if (process.argv[1] && resolve(process.argv[1]) === script) {
  const entries = collect();
  const render = await renderer(entries);
  const out = join(site, "src/generated/library");
  rmSync(out, { recursive: true, force: true });
  for (const section of SECTIONS) mkdirSync(join(out, section), { recursive: true });
  for (const e of entries) writeFileSync(join(out, e.section, e.slug + ".json"), JSON.stringify(render(e)));
  writeFileSync(join(site, "src/generated/library.json"), asIndex(entries));
  console.log(`library: ${SECTIONS.map((s) => `${entries.filter((e) => e.section === s).length} ${s}`).join(", ")}, from ${relative(process.cwd(), repo) || "."}`);
}
