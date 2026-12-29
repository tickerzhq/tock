import content from "@/generated/content.json" with { type: "json" };
import web from "@/generated/web.json" with { type: "json" };
import { library } from "@/lib/library";

export const dynamic = "force-static";

/** One thing search can find. `depth` ranks a page over the headings inside it, `file` marks an address that is not a page. */
export type Found = { title: string; line: string; kind: string; href: string; depth: number; file?: true };

const KIND = { docs: "Docs", benchmarks: "Benchmark", research: "Study" } as const;
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

export function GET() {
  const pages = web.pages.flatMap((p): Found[] => "title" in p && p.title && p.description ? [{ title: p.path === "/" ? "tock" : cap(p.title), line: p.description, kind: "Page", href: p.path, depth: 0 }] : []);
  const studies = library.map((e): Found => ({ title: e.title, line: e.summary, kind: KIND[e.section], href: e.path, depth: 0.5 }));
  const headings = library.flatMap((e) => e.headings.map((h): Found => ({ title: h.text, line: e.title, kind: KIND[e.section], href: `${e.path}#${h.id}`, depth: 1.5 })));
  const lessons = content.tour.map((l): Found => ({ title: l.title, line: `Lesson, ${l.chapter}`, kind: "Tour", href: `/tour/${l.slug}`, depth: 1 }));
  const words = content.keywords.map((k): Found => ({ title: k.tock, line: `Becomes ${k.rust}`, kind: "Word", href: "/docs/words#the-table", depth: 1 }));
  const files = ["/llms.txt", "/agents.txt", "/machines.txt", "/openapi.json", "/library.json"].map((href): Found => ({ title: href.slice(1), line: "For agents", kind: "File", href, depth: 1, file: true }));
  return Response.json([...pages, ...studies, ...lessons, ...words, ...files, ...headings]);
}
