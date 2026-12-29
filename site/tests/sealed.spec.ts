import { expect, test } from "@playwright/test";

test("/proofs checks the auction's proof on the reader's device, and refuses a changed price", async ({ page }) => {
  const asked: string[] = [];
  page.on("request", (r) => { if (r.url().includes("/proof/")) asked.push(new URL(r.url()).pathname); });
  await page.goto("/proofs");
  const box = page.locator("[data-sealed]");
  await expect(box).toHaveText("Who won?");
  expect(asked, "nothing is loaded before it is asked for").toEqual([]);
  await page.getByRole("button", { name: "Check the proof" }).click();
  await expect(box).toHaveAttribute("data-sealed", "holds", { timeout: 20_000 });
  await expect(box).toContainText(/wins and pays [\d,]+\./);
  await page.getByRole("button", { name: "Check a changed price" }).click();
  await expect(box).toHaveAttribute("data-sealed", "refused", { timeout: 20_000 });
  expect(asked.sort()).toEqual(["/proof/auction.json", "/proof/check.wasm"]);
});

test("/proofs says so when the checker does not load, and works on the next try", async ({ page }) => {
  await page.route("**/proof/check.wasm*", (r) => r.abort());
  await page.goto("/proofs");
  await page.getByRole("button", { name: "Check the proof" }).click();
  await expect(page.locator("[data-sealed]")).toHaveAttribute("data-sealed", "failed");
  await page.unroute("**/proof/check.wasm*");
  await page.getByRole("button", { name: "Check the proof" }).click();
  await expect(page.locator("[data-sealed]")).toHaveAttribute("data-sealed", "holds", { timeout: 20_000 });
});
