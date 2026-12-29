import content from "@/generated/content.json";
import { card } from "@/lib/card";
import type { Lesson } from "@/lib/types-tour";

// A lesson's share card. It is a route and not an opengraph-image file because each lesson's card needs its own words
// for a reader who can't see it, and Next gives a file under [slug] one alt for all of them. Screen.tsx links it.
const lessons = content.tour as Lesson[];

// Made at build, one per lesson, like the lesson pages themselves.
export const dynamic = "force-static";
export const dynamicParams = false;
export const generateStaticParams = () => lessons.map((l) => ({ slug: l.slug }));

export async function GET(_: Request, { params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  const l = lessons.find((x) => x.slug === slug)!;
  return card({ page: "/tour", line: l.title, tile: (l.n - 1) % 21 });
}
