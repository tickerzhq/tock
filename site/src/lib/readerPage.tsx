import { createHash } from "node:crypto";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import Footer from "@/components/Footer";
import { play } from "@/components/lab";
import Reader from "@/components/site/Reader";
import drawing from "@/generated/mark.json";
import { about } from "./card";
import { entry, inSection, type Section } from "./library";
import { pageMeta } from "./meta";

type Props = { params: Promise<{ slug: string }> };

/** The page, its metadata and its addresses for one section of the library. */
export function readerPage(section: Section) {
  return {
    generateStaticParams: () => inSection(section).map(({ slug }) => ({ slug })),
    async generateMetadata({ params }: Props): Promise<Metadata> {
      const e = entry(section, (await params).slug);
      if (!e) return {};
      const meta = pageMeta({ path: e.path, title: e.title, description: e.summary });
      // The address changes with the card's words or the mark, so a feed that kept the old picture asks again.
      const hash = createHash("sha256").update(e.title + JSON.stringify(drawing)).digest("hex").slice(0, 16);
      const image = { url: `${e.path}/card?${hash}`, width: 1200, height: 630, type: "image/jpeg", alt: about(`/${section}`, e.title) };
      return { ...meta, openGraph: { ...meta.openGraph, images: [image] }, twitter: { ...meta.twitter, images: [image] } };
    },
    async Page({ params }: Props) {
      const e = entry(section, (await params).slug);
      if (!e) notFound();
      const type = section === "docs" ? "TechArticle" : "ScholarlyArticle";
      const graph = { "@context": "https://schema.org", "@type": type, headline: e.title, abstract: e.summary, url: `https://tock.tickerz.com${e.path}`, ...(e.date ? { datePublished: e.date } : {}), publisher: { "@type": "Organization", name: "Tickerz", url: "https://tickerz.com" } };
      return <><script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(graph).replace(/</g, "\\u003c") }} /><Reader entry={e} extra={play(e.path)} /><Footer /></>;
    },
  };
}
