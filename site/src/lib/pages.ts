import type { GlyphName } from "@/components/ui/Glyph";
import web from "@/generated/web.json";

// Shared by the desktop bar, phone menu, reading pages and footer. See web/navigation.tock.
const icons: Record<string, GlyphName> = {
  BookOpen: "tour", ChartColumn: "chart", Code: "code", FileCheck2: "proof", Route: "vision", SquareTerminal: "terminal",
};
export type Page = { href: string; label: string; line: string; icon: GlyphName };
export const PAGES: Page[] = web.nav.main.map(({ icon, ...page }) => ({ ...page, icon: icons[icon] }));
export const MORE: [string, string][] = web.nav.more.map(({ href, label }) => [href, label]);
/** The five parts of Tickerz: what each does, and its name. */
export const PARTS: { href: string; does: string; name: string }[] = web.nav.parts;
/** The footer's groups. The last one is Tickerz, each part with what it does beside its name. */
export const GROUPS: { label: string; links: [href: string, label: string, does?: string][] }[] = [
  ...web.nav.groups.map(({ label, links }) => ({ label, links: links.map(({ href, label }): [string, string] => [href, label]) })),
  { label: "Tickerz", links: PARTS.map(({ href, does, name }) => [href, name, does]) },
];
/** Labs is the Research section of this site (labs.tickerz.com forwards to it), so its pages carry its name. */
export const productAt = (path: string) =>
  path === "/research" || path.startsWith("/research/") ? { name: "Labs", label: "Labs", home: "/research" } : { name: "Tock", label: "tock", home: "/" };
