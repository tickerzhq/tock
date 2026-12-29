// Capture the playground compiling its first program, in both GitHub themes. Requires the built site and Chromium.
// BASE_URL=http://localhost:3100 node scripts/readme-shot.mjs
import { chromium, expect } from "@playwright/test";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const base = process.env.BASE_URL ?? "http://localhost:3100";
const brand = join(dirname(fileURLToPath(import.meta.url)), "../../brand");
const browser = await chromium.launch(process.env.PW_CHROMIUM ? { executablePath: process.env.PW_CHROMIUM } : {});
try {
  for (const theme of ["dark", "light"]) {
    const page = await browser.newPage({
      viewport: { width: 1280, height: 703 }, deviceScaleFactor: 2, reducedMotion: "reduce",
    });
    await page.addInitScript((value) => localStorage.setItem("tock:theme", value), theme);
    await page.goto(`${base}/play`);
    const main = page.getByRole("main");
    await expect(main).toContainText("anchor_lang");
    await main.getByRole("button", { name: /^build/ }).click();
    await expect(main).toContainText("tock build");
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: join(brand, `playground-${theme}.png`), animations: "disabled", caret: "hide" });
    await page.close();
  }
} finally {
  await browser.close();
}
