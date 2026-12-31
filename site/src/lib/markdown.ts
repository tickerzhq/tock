import web from "@/generated/web.json" with { type: "json" };
import { body, library } from "./library";
import { SITE } from "./site";

// Every page's Markdown twin, as tickerz.com and labs.tickerz.com serve them: /md for the home,
// /md/<path> for a page, and the page's own address with Accept: text/markdown (next.config.ts).
// Titles and descriptions come from the .tock sources through web.json, so a twin can't drift from its page.

type Twin = { path: string; md: string; title: string; description: string };

const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

/** The page path ("/play/lean") and its twin ("/md/play/lean"). */
export const twinPath = (path: string) => (path === "/" ? "/md" : "/md" + path);

export const twins: Twin[] = web.pages.flatMap((p) => {
  if (!("title" in p) || !p.title || !p.description) return [];
  const title = p.path === "/" ? "tock" : cap(p.title);
  return [{ path: p.path, md: twinPath(p.path), title, description: p.description }];
});

// The same three sentences Labs ends its twins with (labs/app/content/home.ts), so the sites agree.
const system = [
  ["Tickerz", "https://tickerz.com", "verifiable reality for markets and AI. Everything gets a ticker."],
  ["tock", SITE, "a language any AI can learn, change and teach to another AI."],
  ["Tickerz Labs", "https://labs.tickerz.com", "where Tickerz tests how what one AI learns passes to the next."],
];

const home = twins.find((t) => t.path === "/")!;
const line = (t: Pick<Twin, "title" | "md" | "description">) => `- [${t.title}](${SITE}${t.md}): ${t.description}`;

// The home's list follows the footer's groups (site/web/navigation.tock), so the Solana pages stay under History.
const sections = (() => {
  const placed = new Set<string>(["/"]);
  const out = web.nav.groups.map(({ label, links }) => {
    const list = links.flatMap(({ href }) => {
      const t = twins.find((x) => x.path === href.split("#")[0]);
      if (!t || placed.has(t.path)) return [];
      placed.add(t.path);
      return [t];
    });
    return { label, list };
  });
  out.push({ label: "More", list: twins.filter((t) => !placed.has(t.path)) });
  return out.filter((g) => g.list.length);
})();

const written = library.map((e): Twin => ({ path: e.path, md: twinPath(e.path), title: e.title, description: e.summary }));
/** The write-ups on a section's page, in its order. */
const shelf = (path: string) => written.filter((t) => t.path.startsWith(path + "/"));
export const everyTwin = [...twins, ...written];

export function markdown(path: string): string | null {
  const entry = library.find((e) => e.path === path);
  if (entry) return body(entry).md;
  const twin = twins.find((t) => t.path === path);
  if (!twin) return null;
  const lead = twin === home ? web.home.title.replace(/^tock · /, "") : null;
  return [
    `# ${twin.title}`,
    "",
    ...(lead ? [lead, ""] : []),
    twin.description,
    "",
    `The page: ${SITE}${twin.path === "/" ? "" : twin.path}`,
    "",
    ...(twin === home
      ? sections.flatMap(({ label, list }) => [`## ${label}`, "", ...list.map(line), ""])
      : [...(shelf(path).length ? ["## Pages", "", ...shelf(path).map(line), ""] : []), "## Home", "", line(home), ""]),
    "## One system",
    "",
    system.map(([name, url, what]) => `[${name}](${url}) is ${what}`).join(" "),
    "",
  ].join("\n");
}
