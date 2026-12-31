import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import outside from "../src/generated/outside.json" with { type: "json" };
import race from "../src/generated/race.json" with { type: "json" };

test("the benchmarks open on every language and every measure, the ones tock loses too", async ({ page }) => {
  await page.goto("/scoreboard"); // the page's old address
  await expect(page).toHaveURL(/\/benchmarks$/);
  const table = page.locator("[data-places]"), names = table.locator("tbody th"), mine = table.locator('[data-language="tock"] td');
  await expect(names).toHaveCount(Object.keys(race.languages).length);
  const place = (m: keyof typeof race.measures) => { const row: Record<string, number> = race.measures[m]; return String(1 + Object.values(row).filter((v) => v < row.tock).length); };
  await expect(mine).toHaveText((["time", "tokens", "start", "memory", "shipped", "build", "lines", "program"] as const).map(place));
  const time: Record<string, number> = race.measures.time, first = Math.min(...Object.values(time));
  await expect(table.locator("tbody tr").first()).toHaveAttribute("data-language", new RegExp(`^(${Object.keys(time).filter((l) => time[l] === first).join("|")})$`));
  await table.getByRole("button", { name: "Tokens" }).click();
  await expect(names.first()).toHaveText("Python");
  await expect(table.getByRole("columnheader", { name: "Tokens" })).toHaveAttribute("aria-sort", "ascending");
  // a language that is run from its source has no place in the build column
  await expect(table.locator('[data-language="python"] td').nth(5)).toHaveText("none");
  const { violations } = await new AxeBuilder({ page }).include("#places").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
});

test("the checks other people wrote are shown as they came out, the lost races too", async ({ page }) => {
  await page.goto("/benchmarks");
  const section = page.locator("#outside"), { proofs, signatures, plb2, lang } = outside, place = 1 + plb2.seconds.findIndex((l) => l.id === "tock");
  await expect(section.locator("dt")).toHaveText([String(proofs.theorems), `${signatures.cases} of ${signatures.cases}`, new RegExp(`^${place}\\D+ of ${plb2.seconds.length}$`), `Last on ${lang.last} of ${lang.cells}`]);
  await expect(section.locator("[data-plb2] li")).toHaveCount(plb2.seconds.length);
  await expect(section.locator("[data-plb2] li").nth(place - 1)).toContainText("tock");
  const { violations } = await new AxeBuilder({ page }).include("#outside").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
});
