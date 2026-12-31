import { readFileSync } from "node:fs";
import { join } from "node:path";
import index from "@/generated/library.json" with { type: "json" };

// Every write-up in the repo as a page. scripts/library.mjs finds them and writes the index; nobody keeps a list.
export type Section = "docs" | "benchmarks" | "research";
export type Entry = {
  section: Section; group: string; order: number; slug: string; path: string; title: string; summary: string; date: string | null;
  open: boolean; minutes: number; file: string; data: { file: string; bytes: number }[]; headings: { id: string; text: string }[];
};
export const library = index as Entry[];
export const inSection = (section: Section) => library.filter((e) => e.section === section);
export const entry = (section: Section, slug: string) => library.find((e) => e.section === section && e.slug === slug);

/** The rendered body and its Markdown. Read while the page is being built; a page that is not in the index does not exist. */
export function body(e: Entry): { html: string; md: string } {
  return JSON.parse(readFileSync(join(process.cwd(), "src/generated/library", e.section, `${e.slug}.json`), "utf8"));
}

export const SOURCE = "https://github.com/tickerzhq/tock/blob/main/";

/** Groups in the order their first page stands in. */
export function groups(section: Section): { name: string; list: Entry[] }[] {
  const out = new Map<string, Entry[]>();
  for (const e of inSection(section)) out.set(e.group, [...(out.get(e.group) ?? []), e]);
  return [...out].map(([name, list]) => ({ name, list }));
}

export const day = (iso: string) => new Date(iso + "T00:00:00Z").toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" });
