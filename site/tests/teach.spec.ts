import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import grown from "../src/generated/evolution.json" with { type: "json" };

// The home page's first scene: a signal with no words in it, and a stranger who learns it from four examples.
test("a stranger hears nonsense, and understands everything after four examples", async ({ page }) => {
  await page.goto("/");
  const teach = page.locator("#teach"), status = teach.getByRole("status"), heard = teach.locator("[data-listener]");
  await expect(status).toHaveText("The stranger understands 0 of 64.");
  await expect(heard.nth(0)).toHaveAttribute("data-listener", "0");
  await expect(heard.nth(1)).not.toHaveAttribute("data-listener", "0");
  const signal = teach.getByRole("img", { name: "The signal" }), first = await signal.getAttribute("data-signal");
  await teach.getByRole("button", { name: "Light 1" }).click();
  await expect(teach.getByRole("button", { name: "Light 1" })).toHaveAttribute("aria-pressed", "true");
  await expect(signal).not.toHaveAttribute("data-signal", first!);
  await expect(heard.nth(0)).toHaveAttribute("data-listener", "0");
  const show = teach.getByRole("button", { name: "Show it an example" });
  for (let i = 0; i < 4; i++) await show.click();
  await expect(status).toHaveText("After 4 examples the stranger understands 64 of 64.");
  await expect(heard.nth(1)).toHaveAttribute("data-listener", "0");
  await expect(show).toBeDisabled();
  await teach.getByRole("button", { name: "New minds" }).click();
  await expect(status).toHaveText(/^The stranger understands \d of 64\.$/);
  await expect(show).toBeEnabled();
});

test("the mark says the signal, one knock a sign, and a stranger that learned it says it back", async ({ page }) => {
  const failed: string[] = [];
  page.on("console", (m) => { if (m.type() === "error") failed.push(m.text()); });
  await page.goto("/");
  const teach = page.locator("#teach"), hear = teach.getByRole("button", { name: "Hear it" }), faces = teach.locator("figure");
  await teach.scrollIntoViewIfNeeded();
  await expect(hear).toBeEnabled({ timeout: 20_000 });
  // the pictures the program drew here took the place of the stills
  await expect(faces.nth(0).locator("img")).toHaveClass(/invisible/);
  await hear.click();
  await expect(faces.nth(0)).toHaveAttribute("data-talks", "true");
  await expect(teach.locator("[data-spoken]")).toHaveCount(1);
  await expect(teach.locator("[data-spoken]")).toHaveCount(0, { timeout: 5000 });
  for (let i = 0; i < 4; i++) await teach.getByRole("button", { name: "Show it an example" }).click();
  await hear.click();
  await expect(faces.nth(1)).toHaveAttribute("data-talks", "true", { timeout: 5000 });
  expect(failed).toEqual([]);
});

test("the language's history shows the kept runs, and one program getting shorter", async ({ page }) => {
  await page.goto("/");
  const evolve = page.locator("#evolve"), program = evolve.getByRole("tabpanel");
  await expect(evolve.locator("[data-step]")).toHaveCount(5);
  await expect(program).toContainText(`${grown.versions[3].tokens} tokens a program`);
  await evolve.getByRole("tab", { name: "Before" }).click();
  await expect(program).toContainText(`${grown.versions[0].tokens} tokens a program`);
  await evolve.getByRole("tab", { name: "Before" }).press("End");
  await expect(program.locator("pre")).toHaveText(grown.versions[3].lines.join("\n"));
  await evolve.scrollIntoViewIfNeeded();
  const { violations } = await new AxeBuilder({ page }).include("#evolve").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
});

test("the first scene has no accessibility faults", async ({ page }) => {
  await page.goto("/");
  await page.locator("#teach").scrollIntoViewIfNeeded();
  const { violations } = await new AxeBuilder({ page }).include("#teach").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
});
