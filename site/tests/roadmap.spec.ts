import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import content from "../src/generated/content.json" with { type: "json" };

test("the whole road is in view, and every stop says whether it is true, a target or a projection", async ({ page }) => {
  await page.goto("/roadmap");
  const stops = content.roadmap.sections.filter((s) => s.title !== "how it evolves"), rows = page.locator("[data-road] > li");
  await expect(rows).toHaveCount(stops.length);
  for (const [i, s] of stops.entries()) {
    await expect(rows.nth(i)).toContainText(new RegExp(s.label || "true now", "i"));
    const more = rows.nth(i).locator("summary");
    if (!s.paragraphs.length) await expect(rows.nth(i).locator("li").first()).toBeVisible();
    else { await expect(rows.nth(i).locator("li").first()).toBeHidden(); await more.click(); await expect(rows.nth(i).locator("li")).toHaveCount(s.items.length); await expect(rows.nth(i).locator("li").last()).toBeVisible(); }
  }
  const { violations } = await new AxeBuilder({ page }).include("#road").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
});
