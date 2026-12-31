import content from "@/generated/content.json" with { type: "json" };
import library from "@/generated/library.json" with { type: "json" };
import web from "@/generated/web.json" with { type: "json" };

// Lessons and write-ups each get their own address. Shared programs stay out of the index.
export const publicPages = web.pages
  .filter(({ priority }) => priority > 0)
  .flatMap(({ path, priority }): { path: string; priority: number; date?: string | null }[] => path === "/tour/[slug]"
    ? content.tour.map(({ slug }) => ({ path: path.replace("[slug]", slug), priority }))
    : path.endsWith("/[slug]") ? library.filter((e) => `/${e.section}/[slug]` === path).map((e) => ({ path: e.path, priority, date: e.date }))
    : [{ path, priority }]);
