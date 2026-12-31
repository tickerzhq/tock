import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import films from "../src/generated/films.json" with { type: "json" };

test("how it's built opens on the films, and loads one only when it is played", async ({ page }) => {
  const loaded: string[] = [];
  page.on("request", (r) => { if (r.url().includes(".mp4")) loaded.push(new URL(r.url()).pathname); });
  await page.goto("/built");
  const all = page.locator("#films video");
  await expect(all).toHaveCount(Object.keys(films).length);
  await all.first().scrollIntoViewIfNeeded();
  await expect.poll(() => all.first().evaluate((v: HTMLVideoElement) => fetch(v.poster).then((r) => r.status))).toBe(200);
  expect(loaded).toEqual([]);
  const { violations } = await new AxeBuilder({ page }).include("#films").analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
  await expect(all.first()).not.toHaveAttribute("controls", /.*/);
  await page.getByRole("button", { name: "Play The numbers" }).click();
  await expect(all.first()).toHaveAttribute("controls", /.*/);
  await expect(page.locator("#films").getByRole("button")).toHaveCount(Object.keys(films).length - 1);
  await expect.poll(() => loaded).toContain("/film/numbers.mp4");
  expect(loaded).not.toContain("/film/evolve.mp4");
  for (const [i, [id, { seconds, film }]] of Object.entries(films).entries()) {
    const head = await page.request.head(`/film/${id}.mp4?v=${film}`);
    expect(head.status()).toBe(200);
    expect(head.headers()["content-type"]).toBe("video/mp4");
    expect(head.headers()["cache-control"]).toContain("immutable");
    await expect(page.locator("#films figcaption").nth(i)).toContainText(`${seconds} seconds`);
  }
});
