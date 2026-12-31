import { readFileSync } from "node:fs";
import { deflateRawSync } from "node:zlib";
import { expect, type Page, test } from "@playwright/test";
import content from "../src/generated/content.json" with { type: "json" };
import { MOVED } from "../src/lib/tour-moved.mjs";

// There is one set of words. A link, a draft or a saved lesson from before December 2026 holds the old ones
// (docs/old-words.md): the page opens it in today's words, through the compiler's own rewrite.
const term = (page: Page) => page.getByRole("log", { name: "compiler output" });
const source = (page: Page) => page.getByRole("textbox", { name: /tock source/ });
const draft = (page: Page) => page.evaluate(() => localStorage.getItem("tock:draft") ?? "");
const fixture = (path: string) => readFileSync(`../tests/fixtures/old/${path}`, "utf8");
const [old, now] = [fixture("print_feed.shi"), fixture("now/print_feed.shi")];
const code = deflateRawSync(old).toString("base64url");

test("a program shared in the old words opens in today's words and compiles", async ({ page, request }) => {
  for (const path of [`/p/${code}`, `/play#code=${code}`]) {
    await page.goto("about:blank");
    await page.goto(path);
    await expect(term(page), path).toContainText(/\b(ok|failed)\b/, { timeout: 15_000 });
    await expect(source(page), path).toContainText("declare_id!(");
    await expect(term(page), path).not.toContainText("SHI011");
    await expect(page.getByText("compiles", { exact: true })).toBeVisible();
  }
  const html = await (await request.get(`/p/${code}`)).text();
  expect(html).toContain("program print_feed {");
});

test("a draft saved in the old words comes back in today's words", async ({ page }) => {
  await page.goto("/tokens");
  await page.evaluate((doc) => localStorage.setItem("tock:draft", doc), old);
  await page.goto("/play");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  await expect(source(page)).toContainText("program print_feed {");
  // Any edit saves the whole program, which is the rewrite and the edit.
  await source(page).click();
  await page.keyboard.press("ControlOrMeta+Home");
  await page.keyboard.type(" ");
  await expect.poll(() => draft(page)).toBe(` ${now}`);
});

test("an old word typed today is refused by name", async ({ page }) => {
  await page.goto("/play");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  await source(page).click();
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.insertText(old);
  await expect(term(page)).toContainText("error[SHI011]");
  await expect(term(page)).toContainText("is an old word");
  await expect(term(page)).toContainText(/\bfailed\b/);
});

test("the editor colors a word only where the compiler reads it as one", async ({ page }) => {
  await page.goto("/play");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  await source(page).click();
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.insertText("program hello {\naccount Counter {\nunit: u64,\n}\n}\n");
  await expect(source(page).locator(".cm-tock-word", { hasText: /^program$/ })).toBeVisible();
  await expect(source(page).locator(".cm-tock-word", { hasText: /^account$/ })).toBeVisible();
  await expect(source(page).locator(".cm-tock-word", { hasText: /^unit$/ })).toHaveCount(0);
});

test("nothing offers a second set of words", async ({ page }) => {
  for (const path of ["/play", "/history", `/tour/${content.tour[1].slug}`]) {
    await page.goto(path);
    await expect(term(page)).toContainText(/\b(ok|failed)\b/, { timeout: 15_000 });
    await expect(page.getByRole("radiogroup")).toHaveCount(0);
  }
});

test("a lesson's old address goes to its new one, for good", async ({ request }) => {
  const slugs = new Set(content.tour.map((l) => l.slug));
  for (const [from, to] of Object.entries(MOVED)) {
    expect(slugs.has(to), to).toBe(true);
    for (const base of ["/tour", "/md/tour"]) {
      const res = await request.get(`${base}/${from}`, { maxRedirects: 0 });
      expect(res.status(), `${base}/${from}`).toBe(308);
      expect(res.headers().location).toBe(`${base}/${to}`);
    }
  }
});
