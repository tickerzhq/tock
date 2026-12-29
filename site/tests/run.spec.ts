import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import timed from "../src/generated/race.json" with { type: "json" };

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
  await expect(run.locator("[data-tablet] svg")).toHaveCount(10);
});

test("leaving a program that is still going stops it, so the next one runs at once", async ({ page }) => {
  await page.goto("/");
  const run = page.locator("#run");
  // Slow in one built-in, where the language's own limit of steps does not see it.
  const slow = "fn main(input) {\n  let t = \"a\"\n  for i in 24 { t = t + t }\n  let n = 0\n  for i in 400 { n += count(t, \"aaab\") }\n  return n\n}";
  await run.getByRole("textbox").fill(slow);
  await run.getByRole("button", { name: "Run" }).click();
  await run.getByRole("tab", { name: "Coins" }).click();
  await run.getByRole("button", { name: "Run" }).click();
  await expect(run.getByRole("status")).toHaveText(/^Ran in/, { timeout: 3000 });
});

test("an answer nested deep is drawn, and says how much of it", async ({ page }) => {
  await page.goto("/");
  const run = page.locator("#run");
  await run.getByRole("textbox").fill("fn main(input) {\n  let v = 0\n  for i in 500 { v = [v] }\n  return v\n}");
  await expect(run.getByRole("status")).toHaveText(/^Ran in/);
  await expect(run).toContainText("The first 60 of 501.");
});

test("the runner has no accessibility violations", async ({ page }) => {
  await page.goto("/");
  await page.locator("#run").scrollIntoViewIfNeeded();
  await page.waitForTimeout(600);
  const { violations } = await new AxeBuilder({ page }).include("#run").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`)).toEqual([]);
});

test("the race shows every language on every measure, and says so when tock loses", async ({ page }) => {
  await page.goto("/");
  const race = page.locator("#race"), rows = race.getByRole("listitem");
  await expect(rows).toHaveCount(6);
  const pick = race.getByRole("combobox", { name: "Compare" });
  await expect(pick.locator("option")).toHaveCount(22);
  // the page's order and its sentence, worked out here from the timings: a new timing must not need a new test
  const name = (id: string) => timed.languages[id as "tock"];
  for (const [id, row] of [...Object.entries(timed.measures), ...Object.entries(timed.tasks)]) {
    const of = row as Record<string, number>, order = Object.keys(of).sort((a, b) => of[a] - of[b]), place = order.indexOf("tock") + 1;
    await pick.selectOption(id);
    await expect(rows).toHaveCount(place > 6 ? 7 : 6);
    for (const [at, language] of order.slice(0, 6).entries()) await expect(rows.nth(at)).toContainText(name(language));
    if (place > 6) await expect(rows.nth(6)).toContainText("tock");
    await expect(race).toContainText(new RegExp(`tock is ${place}(st|nd|rd|th) of ${order.length}\\.`));
    const other = order[place === 1 ? 1 : 0], ratio = place === 1 ? of[other] / of.tock : of.tock / of[other];
    if (ratio < 1.05) {
      const level = order.filter((l) => l !== "tock" && Math.max(of[l], of.tock) / Math.min(of[l], of.tock) < 1.05).map(name);
      await expect(race).toContainText(`It is level with ${new Intl.ListFormat("en-US").format(level)}.`);
    }
    else if (place === 1) await expect(race).toContainText(`${name(other)} is next.`);
    else {
      await expect(race).toContainText(`${name(other)} is first, and tock `);
      const said = /and tock (?:takes|needs|is) (?:(twice)|([\d.]+) times) /.exec((await race.textContent())!)!;
      expect(Math.abs((said[1] ? 2 : Number(said[2])) - ratio), `${id}: ${said[0]}`).toBeLessThanOrEqual(ratio < 10 ? 0.051 : 0.51);
    }
  }
  await pick.selectOption("time");
  await race.getByRole("button", { name: "Show all 23" }).click();
  await expect(rows).toHaveCount(23);
  const { violations } = await new AxeBuilder({ page }).include("#race").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`)).toEqual([]);
});

test("the loop shows its best rewrite and one disk a round", async ({ page }) => {
  await page.goto("/");
  const loop = page.locator("#loop");
  const programs = loop.locator("pre");
  await expect(programs).toHaveCount(2);
  expect((await programs.nth(1).innerText()).length).toBeLessThan((await programs.nth(0).innerText()).length);
  const disks = loop.locator("[data-rounds] > *"), n = await disks.count();
  const found = await loop.locator("[data-rounds] svg").count();
  await expect(loop).toContainText(found ? `${found} of the last ${n} rounds` : `None of the last ${n} rounds`);
  await expect(loop.locator("time")).toHaveAttribute("datetime", /^\d{4}-\d\d-\d\dT/);
});
