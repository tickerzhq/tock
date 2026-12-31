import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import library from "../src/generated/library.json" with { type: "json" };

const studies = library.filter((e) => e.section === "research");

test("every write-up is a page with its question, its day and its data, and its links lead somewhere", async ({ request }, info) => {
  test.skip(info.project.name !== "desktop", "the same HTML on every screen");
  test.setTimeout(120_000);
  const wanted = new Map<string, string>();
  for (const e of library) {
    const r = await request.get(e.path), html = await r.text();
    expect(r.status(), e.path).toBe(200);
    expect(html.match(/<h1/g), `${e.path} has one h1`).toHaveLength(1);
    if (e.date) expect(html, e.path).toContain(`dateTime="${e.date}"`);
    for (const [, href] of html.matchAll(/href="(\/[^"#?]*)(?:[#?][^"]*)?"/g)) if (!href.startsWith("/_next")) wanted.set(href, e.path);
    expect((await request.get(`/md${e.path}`)).headers()["content-type"], e.path).toContain("text/markdown");
  }
  for (const [href, from] of wanted) expect((await request.get(href)).status(), `${href}, linked from ${from}`).toBeLessThan(400);
});

test("library.json holds every page with its answer and its data", async ({ request }) => {
  const { entries } = await (await request.get("/library.json")).json();
  expect(entries.map((e: { page: string }) => new URL(e.page).pathname)).toEqual(library.map((e) => e.path));
});

test("search opens from the keyboard, finds a study and goes there", async ({ page }) => {
  await page.goto("/docs");
  const box = page.getByRole("combobox");
  // the first press can come before the page listens for keys
  await expect(async () => {
    if (!(await box.count())) await page.keyboard.press("/");
    await expect(box).toBeFocused({ timeout: 1000 });
  }).toPass();
  const s = studies.find((e) => e.slug === "depth")!;
  await box.fill(s.title.slice(0, 24));
  await expect(page.getByRole("option").first()).toContainText(s.title);
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`${s.path}$`));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(s.title);
});

test("an old address goes to where its section is now", async ({ page }) => {
  for (const [old, now] of [["/#language", "/docs"], ["/#findings", "/world"], ["/#symbols", "/genesis"], ["/#history", "/history"], ["/scoreboard", "/benchmarks"], ["/scoreboard#evolution", "/research"]]) {
    await page.goto("about:blank");
    await page.goto(old);
    await expect.poll(() => new URL(page.url()).pathname, old).toBe(now);
  }
});

test("the parts of a study a reader can work do what their record says", async ({ page }) => {
  await page.goto("/research/migration");
  const chart = page.locator("[data-switch]");
  await chart.getByRole("slider", { name: /Generations later/ }).press("Home");
  await expect(chart).toContainText("Nobody has switched yet.");
  await page.goto("/research/inheritance");
  const checks = page.locator("[data-checks]");
  await expect(checks).toContainText("Over all 132 decisions");
  await checks.getByLabel("What changes").selectOption({ index: 2 });
  await expect(checks).toContainText("Over all 72 decisions");
});

test("agents on the research page start with a language each and lose most of them", async ({ page }) => {
  await page.goto("/research#watch");
  const wall = page.locator("[data-population]"), left = async () => Number((await wall.innerText()).match(/(\d+) languages? left/)?.[1] ?? 0);
  await wall.scrollIntoViewIfNeeded();
  await expect.poll(left).toBeGreaterThan(5);
  const first = await left();
  await expect.poll(left, { timeout: 15_000 }).toBeLessThan(first);
  await wall.getByRole("button", { name: "Teach them yours" }).click();
  await expect(wall).toContainText(/\d+ speak yours/);
});

test("no write-up pushes the page sideways on the smallest phone", async ({ page }, info) => {
  test.skip(info.project.name !== "desktop", "sets its own viewport");
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 320, height: 640 });
  const wide: string[] = [];
  for (const { path } of library) {
    await page.goto(path, { waitUntil: "domcontentloaded" });
    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    if (width > 320) wide.push(`${path} is ${width}px`);
  }
  expect(wide).toEqual([]);
});

for (const scheme of ["light", "dark"] as const)
  test(`the new pages pass axe, ${scheme}`, async ({ page }) => {
    test.setTimeout(90_000);
    await page.emulateMedia({ colorScheme: scheme, reducedMotion: "reduce" });
    for (const path of ["/docs", "/docs/start", "/docs/shi001", "/benchmarks", "/research", "/research/depth", "/research/inheritance", "/research/migration", "/research/memory", "/proofs"]) {
      await page.goto(path);
      const { violations } = await new AxeBuilder({ page }).analyze();
      expect(violations.map((v) => `${path} ${v.id}: ${v.nodes[0].html.slice(0, 200)}`)).toEqual([]);
    }
  });
