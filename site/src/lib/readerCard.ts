import { card } from "./card";
import { entry, inSection, type Section } from "./library";

/** The share card of every write-up in one section. A route and not an opengraph-image file, because each card says its own title in its alt text. */
export function readerCard(section: Section) {
  return {
    generateStaticParams: () => inSection(section).map(({ slug }) => ({ slug })),
    async GET(_: Request, { params }: { params: Promise<{ slug: string }> }) {
      return card({ page: `/${section}`, line: entry(section, (await params).slug)!.title, long: true });
    },
  };
}
