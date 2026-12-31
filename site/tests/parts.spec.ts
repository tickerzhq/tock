import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import web from "../src/generated/web.json" with { type: "json" };

// tock and Labs say whose they are: Tickerz's mark, a slash, the product, and the five parts behind a caret.
const parts = web.nav.parts;
const SWITCH = { name: "Switch to another part of Tickerz" };
const PAGES = [["/", "tock", "Tock"], ["/docs", "tock", "Tock"], ["/research", "Labs", "Labs"], ["/research/labs-methods", "Labs", "Labs"]] as const;

for (const [path, label, current] of PAGES) {
  test(`${path} is Tickerz / ${label}, and the switcher and the footer reach the five parts`, async ({ page }) => {
    await page.goto(path);
    const bar = page.locator("header.bar"), list = page.locator("#parts");
    await expect(bar.getByRole("link", { name: "Tickerz", exact: true })).toHaveAttribute("href", "https://tickerz.com");
    await expect(bar.getByRole("link", { name: label, exact: true })).toHaveAttribute("href", label === "Labs" ? "/research" : "/");
    await expect(list).toBeHidden();
    await bar.getByRole("button", SWITCH).click();
    await expect(list).toBeVisible();
    expect(await list.getByRole("link").evaluateAll((all) => all.map((a) => a.getAttribute("href")))).toEqual(parts.map((p) => p.href));
    await expect(list.locator("[aria-current]")).toHaveCount(1);
    await expect(list.locator("[aria-current]")).toContainText(current);
    await page.keyboard.press("Escape");
    await expect(list).toBeHidden();
    const foot = page.getByRole("navigation", { name: "footer" });
    for (const p of parts) await expect(foot.getByRole("link", { name: `${p.does} ${p.name}`, exact: true })).toHaveAttribute("href", p.href);
  });
}

test("the switcher works by keyboard, gives focus back, and closes on a press outside", async ({ page }) => {
  await page.goto("/research");
  const caret = page.getByRole("button", SWITCH), list = page.locator("#parts");
  await caret.focus();
  await page.keyboard.press("Enter");
  await expect(list).toBeVisible();
  for (const p of parts) {
    await page.keyboard.press("Tab");
    await expect(list.getByRole("link", { name: `${p.does} ${p.name}` })).toBeFocused();
  }
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await expect(caret).toBeFocused();
  await caret.click();
  await expect(list).toBeVisible();
  await page.mouse.click(page.viewportSize()!.width - 4, page.viewportSize()!.height / 2);
  await expect(list).toBeHidden();
});

test("the switcher opens before any script has loaded", async ({ browser }) => {
  const ctx = await browser.newContext({ javaScriptEnabled: false });
  const page = await ctx.newPage();
  await page.goto("/");
  await page.getByRole("button", SWITCH).click();
  await expect(page.locator("#parts").getByRole("link", { name: "Predict Virgil" })).toBeVisible();
  await ctx.close();
});

for (const theme of ["dark", "light"]) {
  for (const path of ["/docs", "/research"]) {
    test(`the bar and the open switcher fit from 320 to 1920 on ${path}, ${theme}`, async ({ page }, info) => {
      test.skip(info.project.name !== "desktop", "sets its own viewport");
      if (theme === "light") await page.addInitScript(() => localStorage.setItem("tock:theme", "light"));
      await page.goto(path);
      await page.evaluate(() => document.fonts.ready);
      await page.getByRole("button", SWITCH).click();
      for (const width of [320, 360, 390, 430, 600, 768, 900, 1023, 1024, 1100, 1199, 1200, 1440, 1920]) {
        await page.setViewportSize({ width, height: 700 });
        const m = await page.evaluate(() => {
          const bar = document.querySelector("header.bar > .frame")!, list = document.querySelector("#parts")!.getBoundingClientRect();
          const boxes = [...bar.querySelectorAll("a, button")].filter((e) => !e.closest("#parts") && e.checkVisibility()).map((e) => e.getBoundingClientRect());
          return {
            height: bar.getBoundingClientRect().height, over: Math.max(...boxes.slice(1).map((b, i) => boxes[i].right - b.left)),
            right: Math.max(boxes.at(-1)!.right, list.right, document.documentElement.scrollWidth), left: list.left, top: list.top, bottom: list.bottom,
          };
        });
        expect(m.height, `bar at ${width}`).toBe(64);
        // The caret's target reaches 8px into the padding of the name beside it, never into its letters.
        expect(m.over, `controls overlap at ${width}`).toBeLessThanOrEqual(8.5);
        expect(m.right, `right edge at ${width}`).toBeLessThanOrEqual(width);
        expect(m.left, `left edge at ${width}`).toBeGreaterThanOrEqual(16);
        expect(m.top, `under the bar at ${width}`).toBeGreaterThanOrEqual(64);
        expect(m.bottom, `inside the window at ${width}`).toBeLessThanOrEqual(700);
      }
      const axe = await new AxeBuilder({ page }).include("header.bar").include("footer").analyze();
      expect(axe.violations).toEqual([]);
    });
  }
}
