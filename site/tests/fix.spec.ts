import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import content from "../src/generated/content.json" with { type: "json" };

test("every hack is refused and every repair builds, in the reader's browser", async ({ page }) => {
  await page.goto("/exploits");
  const box = page.locator("#fix"), said = box.getByRole("status"), program = box.locator("[data-program]");
  await expect(said).toContainText("Refused.");
  for (const hack of content.exploits) {
    await box.getByRole("combobox").selectOption(hack.id);
    await expect(said).toContainText("Refused.", { timeout: 15_000 });
    await expect(box.getByLabel("What the compiler says")).toContainText(`error[${hack.check}]`);
    await expect(program.locator("[data-turned]")).toHaveCount(1);
    await box.getByRole("button", { name: "Fix it" }).click();
    await expect(said).toContainText(/It builds\.\s*Built in (under )?\d+ ms\. [1-9]\d* lines of Rust\./);
    await expect(program.locator("[data-turned]")).toHaveCount(hack.repair.good.length);
    await box.getByRole("button", { name: "Break it" }).click();
    await expect(said).toContainText("Refused.");
  }
  const { violations } = await new AxeBuilder({ page }).include("#fix").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
});
