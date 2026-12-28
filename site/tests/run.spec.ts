import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

// The home page's runner: programs of tock on the interpreter an AI wrote for it, in the reader's browser.
test("editing the logo's program redraws the logo, and a mistake keeps the last one", async ({ page }) => {
  await page.goto("/");
  const run = page.locator("#run");
  const code = run.getByRole("textbox", { name: "The logo, the program" });
  const piece = run.locator("svg path").first();
  const status = run.getByRole("status");
  const first = await piece.getAttribute("d");
  const source = await code.inputValue();
  await code.fill(source.replace("let PEG = 34", "let PEG = 21"));
  await expect(status).toHaveText(/^Ran in .* ms in your browser\.$/);
  const second = await piece.getAttribute("d");
  expect(second).not.toBe(first);
  await code.fill(source.replace("let PEG = 34", "let PEG ="));
  await expect(status).toHaveText("expected a name, not let");
  expect(await piece.getAttribute("d")).toBe(second);
  await run.getByRole("button", { name: "reset" }).click();
  await expect(piece).toHaveAttribute("d", first!);
});

test("a program that never ends is stopped, and the next one still runs", async ({ page }) => {
  await page.goto("/");
  const run = page.locator("#run");
  await run.getByRole("textbox").fill("fn main(input) { while true { } }");
  await expect(run.getByRole("status")).toHaveText(/too long|Stopped after/, { timeout: 10_000 });
  await run.getByRole("tab", { name: "Coins" }).click();
  await run.getByRole("button", { name: "Run" }).click();
  await expect(run.getByRole("status")).toHaveText(/^Ran in/);
  await expect(run.locator("pre")).toHaveText("[[25,2],[10,1],[1,3]]");
});

test("the runner has no accessibility violations", async ({ page }) => {
  await page.goto("/");
  await page.locator("#run").scrollIntoViewIfNeeded();
  await page.waitForTimeout(600);
  const { violations } = await new AxeBuilder({ page }).include("#run").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`)).toEqual([]);
});
