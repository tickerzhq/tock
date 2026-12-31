import type { MetadataRoute } from "next";
import { publicPages } from "@/lib/publicPages";
import { siteUrl } from "@/lib/site";

export default function sitemap(): MetadataRoute.Sitemap {
  const base = siteUrl();
  return publicPages.map(({ path, priority, date }) => ({ url: base + path, ...(date ? { lastModified: date } : {}), changeFrequency: "weekly", priority }));
}
