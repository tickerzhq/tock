import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

// The home page's first scene: a signal with no words in it, and a stranger who learns it from four examples.
test("a stranger hears nonsense, and understands everything after four examples", async ({ page }) => {
  await page.goto("/");
  const teach = page.locator("#teach"), status = teach.getByRole("status"), heard = teach.locator("[data-listener]");
  await expect(status).toHaveText("The stranger understands 0 of 64.");
  await expect(heard.nth(0)).toHaveAttribute("data-listener", "0");
  await expect(heard.nth(1)).not.toHaveAttribute("data-listener", "0");
  const signal = teach.getByRole("img", { name: "The signal made for these lights" }), first = await signal.getAttribute("data-signal");
  await teach.getByRole("button", { name: "Light 1" }).click();
  await expect(teach.getByRole("button", { name: "Light 1" })).toHaveAttribute("aria-pressed", "true");
  await expect(signal).not.toHaveAttribute("data-signal", first!);
  await expect(heard.nth(0)).toHaveAttribute("data-listener", "0");
  const show = teach.getByRole("button", { name: "Show it an example" });
  for (let i = 0; i < 4; i++) await show.click();
  await expect(status).toHaveText("After 4 examples the stranger understands 64 of 64.");
  await expect(heard.nth(1)).toHaveAttribute("data-listener", "0");
  await expect(show).toBeDisabled();
  await teach.getByRole("button", { name: "Two new minds" }).click();
  await expect(status).toHaveText(/^The stranger understands \d of 64\.$/);
  await expect(show).toBeEnabled();
});

test("the first scene has no accessibility faults", async ({ page }) => {
  await page.goto("/");
  await page.locator("#teach").scrollIntoViewIfNeeded();
  const { violations } = await new AxeBuilder({ page }).include("#teach").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
});
