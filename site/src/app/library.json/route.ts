import { library, SOURCE } from "@/lib/library";
import { twinPath } from "@/lib/markdown";
import { siteUrl } from "@/lib/site";

export const dynamic = "force-static";

/** Every doc, benchmark and study, for a program: its question, its answer, its day, its text and its data. */
export function GET() {
  const base = siteUrl();
  return Response.json({
    about: "Every doc, benchmark and study of tock. Made from the write-ups in the repository at each build.",
    entries: library.map((e) => ({
      section: e.section, title: e.title, answer: e.summary, date: e.date, finished: !e.open, page: base + e.path, markdown: base + twinPath(e.path), source: SOURCE + e.file,
      data: e.data.map((d) => ({ url: `https://raw.githubusercontent.com/tickerzhq/tock/main/${d.file}`, bytes: d.bytes })),
    })),
  }, { headers: { "Access-Control-Allow-Origin": "*" } });
}
