import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { refusal } from "../src/lib/refusal";
import content from "../src/generated/content.json" with { type: "json" };

const term = (page: Page) => page.getByRole("log", { name: "compiler output" });
const source = (page: Page) => page.getByRole("textbox", { name: /tock source/ });
const isPhone = (page: Page) => (page.viewportSize()?.width ?? 1000) < 860;

async function showRust(page: Page) {
  if (isPhone(page)) await page.getByRole("tab", { name: "lib.rs" }).click();
}

test("the real compiler loads and compiles the starter program", async ({ page }) => {
  await page.goto("/history");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  await showRust(page);
  // CodeMirror only renders the lines on screen, so check what's at the top.
  const rust = page.getByRole("textbox", { name: /generated Anchor Rust/ });
  await expect(rust).toContainText('declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj")');
  await expect(rust).toContainText("pub struct Counter");
  await expect(page.getByText("compiles", { exact: true })).toBeVisible();
});

test("copies Rust for the current program", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/play");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  await showRust(page);
  const copy = page.getByRole("button", { name: "copy generated Rust", exact: true });
  await copy.click();
  await expect(page.getByRole("button", { name: "copied generated Rust", exact: true })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain("pub mod counter");

  await page.getByLabel("example program").selectOption("print_feed");
  await expect(page.getByRole("textbox", { name: /generated Anchor Rust/ })).toContainText("pub struct Feed");
  await copy.click();
  await expect(page.getByRole("button", { name: "copied generated Rust", exact: true })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain("pub mod print_feed");

  await page.reload();
  await expect(term(page)).toContainText(/\bok\b/);
  await showRust(page);
  await copy.click();
  await expect(page.getByRole("button", { name: "copied generated Rust", exact: true })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain("pub mod print_feed");
});

test("a mistake is refused, with the reason and the line", async ({ page }) => {
  await page.goto("/history");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  const editor = source(page);
  await editor.click();
  await page.keyboard.press("ControlOrMeta+End");
  // Put a call to a macro that does not exist inside the last function, before its last two lines.
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("End");
  await page.keyboard.type("\nset!(counter.count);");
  await expect(term(page)).toContainText("error: ");
  await expect(term(page)).toContainText("--> lib.tock:");
  await expect(term(page)).toContainText(/\bfailed\b/);
  await expect(page.locator(".cm-lintRange-error").first()).toBeVisible();
});

test("build says the same thing every time", async ({ page }) => {
  await page.goto("/history");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  await page.getByLabel("example program").selectOption("open_vault");
  const build = page.getByRole("button", { name: /^build/ });
  await build.click();
  await expect(term(page)).toContainText("$ tock build");
  await expect(term(page)).toContainText("error[SHI001]");
  const said = await term(page).innerText();
  await build.click();
  await expect(term(page)).toContainText("$ tock build");
  expect(await term(page).innerText()).toBe(said);
});

test("every example compiles exactly as the CLI says it does", async ({ page }) => {
  await page.goto("/play");
  await expect(term(page)).toContainText(/\b(ok|failed)\b/, { timeout: 15_000 });
  for (const [id, verdict] of [
    ["desk", /\bok\b/],
    ["print_feed", /\bok\b/],
    ["open_vault", "error[SHI001]"],
    ["mixed_units", "error[SHI002]"],
    ["edit_a_print", /\bfailed\b/],
    ["moves_money", "// moves money"],
  ] as const) {
    await page.getByLabel("example program").selectOption(id);
    await expect(term(page)).toContainText(verdict);
  }
});

test("a share link carries the program", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/play");
  await expect(term(page)).toContainText(/\b(ok|failed)\b/, { timeout: 15_000 });
  await page.getByLabel("example program").selectOption("open_vault");
  await page.getByRole("button", { name: "share" }).click();
  await expect(page.getByText("link copied")).toBeVisible();
  const url = await page.evaluate(() => navigator.clipboard.readText());
  expect(url).toMatch(/\/p\/[A-Za-z0-9_-]+$/);

  const fresh = await context.newPage();
  await fresh.goto(url);
  await expect(term(fresh)).toContainText("error[SHI001]", { timeout: 15_000 });
});

test("the page has no accessibility violations", async ({ page }) => {
  await page.goto("/history");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  const results = await new AxeBuilder({ page }).disableRules(["scrollable-region-focusable"]).analyze();
  expect(results.violations.map((v) => `${v.id}: ${v.nodes.length} (${v.help})`)).toEqual([]);
});

test("no horizontal scroll and no console errors", async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  page.on("pageerror", (e) => errors.push(e.message));
  for (const path of ["/history", "/play"]) {
    await page.goto(path);
    await expect(term(page)).toContainText(/\b(ok|failed)\b/, { timeout: 15_000 });
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow, `${path} scrolls sideways`).toBeLessThanOrEqual(0);
  }
  expect(errors).toEqual([]);
});

test("the terminal is actually visible, not squeezed to nothing", async ({ page }) => {
  for (const path of ["/history", "/play"]) {
    await page.goto(path);
    await expect(term(page)).toContainText(/\b(ok|failed)\b/, { timeout: 15_000 });
    await term(page).scrollIntoViewIfNeeded();
    const box = await term(page).boundingBox();
    expect(box?.height ?? 0, `${path} terminal height`).toBeGreaterThan(80);
  }
});

test("a broken example never shows another program's Rust", async ({ page }) => {
  await page.goto("/play");
  await expect(term(page)).toContainText(/\bok\b/, { timeout: 15_000 });
  await page.getByLabel("example program").selectOption("open_vault");
  await expect(term(page)).toContainText(/\bfailed\b/);
  await showRust(page);
  const rust = page.getByRole("textbox", { name: /generated Anchor Rust/ });
  await expect(rust).toContainText("lib.tock doesn't compile");
  await expect(rust).not.toContainText("pub mod counter");
});

test("every check's try-it link opens a program the compiler refuses with that check", async ({ page }) => {
  await page.goto("/opinions");
  const links = page.locator("#checks-h").getByRole("link", { name: /^try it/i, includeHidden: true });
  const hrefs = await links.evaluateAll((as) => as.map((a) => a.getAttribute("href")!));
  const programs = content.checks.filter((c) => c.tryCode);
  expect(hrefs).toEqual(programs.map((c) => `/play#code=${c.tryCode}`));
  for (const { code, tryCode } of programs) {
    await page.goto("about:blank");
    await page.goto(`/play#code=${tryCode}`);
    await expect(term(page)).toContainText(`error[${code}]`, { timeout: 15_000 });
    await expect(term(page)).toContainText(/\bfailed\b/);
  }
});

test("the proofs page checks an edited index rule and shows the compiler’s real outputs", async ({ page }) => {
  await page.goto("/#recount"); // where it was until Dec 29 2026
  await expect(page).toHaveURL(/\/proofs#recount$/);
  const tabs = page.getByRole("tablist", { name: "what the compiler does" });
  const panel = (name: string) => tabs.locator("..").getByRole("tabpanel", { name });
  await tabs.getByRole("tab", { name: "Rules" }).click();
  const rule = panel("Rules");
  await expect(rule.getByRole("link", { name: /final Nov 28/ })).toHaveAttribute("href", content.layoffsReport.url);
  await expect(rule).toContainText("181,457 claims");
  const day = rule.getByRole("combobox", { name: "The week ends" });
  const result = rule.getByRole("status");
  const hash = content.rule.hash.slice(0, 12);
  await expect(day).toHaveValue("Saturday");
  await expect(result).toContainText(hash);
  for (const file of new Set(content.rule.copies.map((copy) => copy.file))) {
    await expect(result.locator(`a[href$="/${file}"]`)).toBeVisible();
  }
  await day.selectOption("Friday");
  await expect(result).toContainText(content.rule.drift.message);
  await expect(result).not.toContainText(hash);
  await day.selectOption("Wednesday");
  await expect(result).toContainText(/SHI009.*Wednesday.*Saturday/);
  await day.selectOption("Saturday");
  await expect(result).toContainText(hash);

  await tabs.getByRole("tab", { name: "Proofs" }).click();
  const proof = panel("Proofs");
  await expect(proof).toContainText("$PERM");
  await expect(proof.getByRole("cell")).toHaveText(["2026-12-05", "9", "2026-12-07", "23"]);
  await expect(proof.getByRole("link")).toHaveAttribute("href", "/play/lean");

  await page.keyboard.press("ArrowRight");
  await expect(tabs.getByRole("tab", { name: "Solana" })).toHaveAttribute("aria-selected", "true");
  for (const [tock, rs] of content.phrasebook) {
    await expect(panel("Solana")).toContainText(tock);
    await expect(panel("Solana")).toContainText(rs);
  }
  await page.keyboard.press("ArrowRight");
  await expect(panel("Agents")).toContainText(content.allowance.cap);
  await expect(panel("Agents")).toContainText(content.allowance.error);
  await page.getByRole("link", { name: "Try a proof" }).click();
  await expect(page.getByRole("heading", { name: "Proof, not trust." })).toBeVisible();
});

test("spot the hack: every line it wants is the line the compiler points to, and three wrong ones end a round", async ({ page }) => {
  const size = (e: (typeof content.exploits)[number]) => e.repair.broken.split("\n").length;
  const hacks = [...content.exploits].sort((a, b) => size(a) - size(b));
  await page.goto("/exploits#spot");
  const game = page.locator("#spot"), code = game.locator("[data-program]");
  await game.getByRole("button", { name: `Start with ${hacks[0].name}` }).click();
  for (const [i, h] of hacks.entries()) {
    const lines = h.repair.broken.split("\n"), bad = h.repair.bad[0];
    const wrong = lines.map((l, j) => j).filter((j) => lines[j].trim() && !lines[j].startsWith("declare_id!") && j !== bad), line = (j: number) => code.locator(`[data-line="${j}"]`);
    if (i === 0) {
      // the arrow keys walk the lines
      await code.getByRole("button").first().focus();
      await page.keyboard.press("ArrowDown");
      await expect(line(wrong[1])).toBeFocused();
    }
    for (const j of i === 1 ? wrong.slice(0, 3) : []) await line(j).click();
    if (i !== 1) await line(bad).click();
    await expect(game.getByRole("status")).toBeInViewport();
    await expect(game.getByRole("status")).toContainText(i === 1 ? "It was the marked line." : "Found, in");
    await expect(game.getByRole("status")).toContainText("tock took", { timeout: 15_000 });
    await expect(code.locator("[data-bad]")).toHaveText(lines[bad].trim());
    await game.getByRole("button", { name: i + 1 < hacks.length ? `Next: ${hacks[i + 1].name}` : "Your score" }).click();
  }
  await expect(game.getByRole("status")).toContainText(`You found ${hacks.length - 1} of ${hacks.length}, ${hacks.length - 1} on the first try.`);
  await expect(game.getByRole("link", { name: "Post your score" })).toHaveAttribute("href", /x\.com\/intent\/post\?text=I%20found/);
});

test("the exploit and opinion pages show the compiler’s own output", async ({ page }) => {
  const top = content.exploits[0];
  await page.goto(`/exploits#${top.id}`);
  await expect(page.locator(`#${top.id} pre`)).toContainText(top.rendered.split("\n")[0]);
  await page.goto("/opinions");
  // Every check shows the line it refuses, the reason and the way out, as the compiler prints them, with nothing to open first.
  for (const { code, says } of content.checks) {
    const row = page.locator(`#${code}`), no = refusal(says);
    await expect(row.locator("code").first()).toHaveText(no.before + no.wrong + no.after);
    expect(says).toContain(no.before + no.wrong + no.after);
    await expect(row).toContainText(no.why.replaceAll("`", ""), { ignoreCase: true });
    await expect(row).toContainText(no.fix.replaceAll("`", ""), { ignoreCase: true });
  }
  const { code } = content.checks[0];
  await page.getByRole("link", { name: new RegExp(`Try it ?: ${code}`) }).click();
  await expect(term(page)).toContainText(`error[${code}]`, { timeout: 15_000 });
});

test("the home stays short: the docs live on their own pages", async ({ page, isMobile }) => {
  await page.goto("/");
  const tall = await page.evaluate(() => document.documentElement.scrollHeight);
  // Objects first, everything else closed (Dec 25 2026). A program to run and the race joined them (Dec 28 2026), then the loop (Dec 29 2026),
  // then how the language came to be (Dec 29 2026), which is two to three screens of the total.
  // The proofs and the newest studies have a section each since tock and Labs became one site, and the footer lists every page.
  expect(tall).toBeLessThanOrEqual((isMobile ? 13 : 9.5) * page.viewportSize()!.height);
  await page.goto("about:blank");
  await page.goto("/#history"); // an old address
  await expect(page).toHaveURL(/\/history$/);
  // the archive keeps the Solana blocks, each leading to its page
  for (const [id, name, path] of [["exploits", "Open exploits", "/exploits"], ["tour", "Open tour", "/tour"]] as const) {
    await page.goto("about:blank"); // opened fresh, as an old link is: a jump inside a page that is still starting is lost by the router
    await page.goto(`/history#${id}`);
    await page.getByRole("link", { name }).click();
    await expect(page).toHaveURL(new RegExp(`${path}$`));
  }
  await page.goto("/history");
  await page.getByRole("link", { name: "See the keywords" }).click();
  await expect(page).toHaveURL(/\/keywords$/);
  await page.getByRole("button", { name: `All ${content.keywords.length}` }).click();
  await expect(page.getByRole("row")).toHaveCount(content.keywords.length + 1);
});
