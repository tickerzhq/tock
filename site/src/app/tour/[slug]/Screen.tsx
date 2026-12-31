import { createHash } from "node:crypto";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import TourLesson from "@/components/TourLesson";
import content from "@/generated/content.json";
import drawing from "@/generated/mark.json";
import { pageMeta } from "@/lib/meta";
import type { EditorWords } from "@/lib/types";
import type { Lesson as TourEntry } from "@/lib/types-tour";

const lessons = content.tour as TourEntry[];

export function generateStaticParams() {
  return lessons.map((l) => ({ slug: l.slug }));
}

export async function generateMetadata({ params }: { params: Promise<{ slug: string }> }): Promise<Metadata> {
  const { slug } = await params;
  const lesson = lessons.find((l) => l.slug === slug);
  if (!lesson) return {};
  const first = lesson.body.split("\n\n")[0].replace(/[`*]/g, "");
  const meta = pageMeta({ path: `/tour/${lesson.slug}`, title: `${lesson.title} · tour`, description: first });
  // The address changes when the card's words or the mark do, so a feed that kept the old picture asks again.
  const hash = createHash("sha256").update(lesson.title + JSON.stringify(drawing)).digest("hex").slice(0, 16);
  const image = { url: `/tour/${lesson.slug}/card?${hash}`, width: 1200, height: 630, type: "image/jpeg", alt: `${lesson.title}. A lesson of the tock tour, beside a carved tablet.` };
  return { ...meta, openGraph: { ...meta.openGraph, images: [image] }, twitter: { ...meta.twitter, images: [image] } };
}

export async function Lesson({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  const i = lessons.findIndex((l) => l.slug === slug);
  if (i < 0) notFound();
  const pick = (l?: TourEntry) => (l ? { slug: l.slug, title: l.title } : null);
  return (
    <TourLesson
      lesson={lessons[i]}
      prev={pick(lessons[i - 1])}
      next={pick(lessons[i + 1])}
      total={lessons.length}
      words={content.editor as EditorWords}
    />
  );
}
