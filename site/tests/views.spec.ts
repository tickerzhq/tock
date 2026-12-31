import { expect, test } from "@playwright/test";
import * as recorded from "../../bench/evolve/tree.mjs";
import content from "../src/generated/content.json" with { type: "json" };

test("English, code and JSON edits survive switching views in both directions", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/docs#views");
  const views = page.getByRole("region", { name: "Program views" });
  const input = views.getByRole("textbox");
  const preview = views.getByRole("region", { name: "Translated program" });
  const tab = (name: string) => views.getByRole("tab", { name });
  const hash = views.locator("[data-tree-id]");
  await expect(hash).toHaveAttribute("data-tree-id", /^[a-f0-9]{64}$/);
  const initialHash = (await hash.getAttribute("data-tree-id"))!;
  await tab("Code").click();
  await tab("JSON").click();
  await tab("English").click();
  await expect(hash).toHaveAttribute("data-tree-id", initialHash);
  await expect(input).toHaveValue(content.views.english.trimEnd());
  await expect(preview).toHaveText(content.views.code.trimEnd());
  await views.getByRole("button", { name: "Switch to withdrawal" }).click();
  await expect(input).toHaveValue(/Then subtract amount from position.usdc.\n  amount goes out of the vault./);
  await expect(preview).toContainText("set!(position.usdc = get!(position.usdc) - amount);");
  await expect(preview).toContainText("transfer!(vault_tokens => to, amount, vault);");
  await expect(hash).not.toHaveAttribute("data-tree-id", initialHash);
  await input.fill((await input.inputValue()).replaceAll("amount", "fee"));
  await expect(preview).toContainText("get!(position.usdc) - fee);");
  await tab("English").press("ArrowRight");
  await expect(tab("Code")).toHaveAttribute("aria-selected", "true");
  await expect(input).toHaveValue(/instruction fn withdraw\(ctx, fee: USDC\) -> Result<\(\)> \{/);
  await input.fill((await input.inputValue()).replaceAll("usdc", "cash"));
  await expect(preview).toContainText("Then subtract fee from position.cash.");
  await tab("JSON").click();
  const tree = JSON.parse(await input.inputValue());
  expect(tree.fns[0].steps[0]).toEqual({ op: "sub", target: "position.cash", arg: "fee" });
  tree.fns[0].accounts[0].tie = "public";
  await input.fill(JSON.stringify(tree));
  await expect(preview).toContainText("#[account(mut, public)]");
  await tab("JSON").press("Home");
  await expect(input).toHaveValue(/It writes position, a Position anyone may write./);
  await views.getByRole("button", { name: "Switch to deposit" }).click();
  await expect(preview).toContainText("transfer!(from => vault_tokens, fee, owner);");
  await views.getByRole("button", { name: "copy English program" }).click();
  await expect(views.getByText("copied")).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toEqual(await input.inputValue());
  await views.getByRole("button", { name: "Reset program" }).click();
  await expect(input).toHaveValue(content.views.english.trimEnd());
  await expect(hash).toHaveAttribute("data-tree-id", initialHash);
});

test("recorded syntax mutations preserve an edited tree and remain editable", async ({ page }) => {
  await page.goto("/docs#views");
  const views = page.getByRole("region", { name: "Program views" });
  const input = views.getByRole("textbox");
  const hash = views.locator("[data-tree-id]");
  const change = views.getByRole("button", { name: "Change syntax" });
  const preview = views.getByRole("region", { name: "Translated program" });
  await expect(hash).toBeVisible();
  const initial = (await hash.getAttribute("data-tree-id"))!;
  await change.click();
  await expect(preview).toContainText("account Position { owner: Pubkey, usdc: USDC }");
  await expect(views.getByRole("status")).toContainText("code/pilot19");
  await expect(hash).toHaveAttribute("data-tree-id", initial);
  await views.getByRole("tab", { name: "Code", exact: true }).click();
  await input.fill((await input.inputValue()).replaceAll("amount", "fee"));
  await expect(preview).toContainText("Then add fee to position.usdc.");
  await expect(hash).not.toHaveAttribute("data-tree-id", initial);
  const edited = (await hash.getAttribute("data-tree-id"))!;
  // Every syntax still offered writes the program differently, and all of them hold the same tree.
  const seen = new Set([await input.inputValue()]);
  for (let i = 0; i < content.syntaxTrials.length; i++) {
    await change.click();
    seen.add(await input.inputValue());
    await expect(hash).toHaveAttribute("data-tree-id", edited);
  }
  expect(seen.size).toBe(content.syntaxTrials.length + 1);
  await views.getByRole("tab", { name: "JSON" }).click();
  await change.click();
  await expect(preview).toContainText("account Position { owner: Pubkey, usdc: USDC }");
  await views.getByRole("link", { name: "How the experiment works" }).click();
  await expect(page.locator("#evolution")).toBeInViewport();
});

test("bad edits keep the draft and last valid program at phone width", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 720 });
  await page.goto("/docs#views");
  const views = page.getByRole("region", { name: "Program views" });
  const input = views.getByRole("textbox");
  const json = views.getByRole("tab", { name: "JSON" });
  await expect(views.locator("[data-tree-id]")).toBeVisible();
  await views.getByRole("button", { name: "Switch to withdrawal" }).click();
  await expect(input).toHaveValue(/Function withdraw/);
  await input.fill("please just add this");
  await expect(input).toHaveAttribute("aria-invalid", "true");
  await expect(input).toHaveValue("please just add this");
  await expect(json).toBeDisabled();
  await expect(views.getByRole("button", { name: "Change syntax" })).toBeDisabled();
  await expect(views.getByRole("region", { name: "Translated program" })).toContainText("set!(");
  await views.getByRole("button", { name: "Undo edit" }).click();
  await expect(input).toHaveValue(/Function withdraw/);
  await json.click();
  const value = await input.inputValue();
  for (const bad of ["{", "{}", value.replace('"op":"sub"', '"op":"bogus"'), JSON.stringify({ extra: 1, ...JSON.parse(value) })]) {
    await input.fill(bad);
    await expect(input).toHaveAttribute("aria-invalid", "true");
    await expect(input).toHaveValue(bad);
  }
  await views.getByRole("button", { name: "Undo edit" }).click();
  await expect(input).toHaveValue(value);
  await expect(input).toHaveCSS("font-size", "16px");
  expect(await views.locator("button").evaluateAll((buttons) => buttons.every((b) => b.getBoundingClientRect().height >= 44))).toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
});

test("a link opens the edited program in the same syntax and view", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/docs#views");
  const views = page.getByRole("region", { name: "Program views" });
  const input = views.getByRole("textbox");
  const share = views.getByRole("button", { name: "Copy program link" });
  const tree = views.locator("[data-tree-id]");
  await expect(tree).toBeVisible();
  const original = await tree.getAttribute("data-tree-id");
  await views.getByRole("button", { name: "Change syntax" }).click();
  await views.getByRole("button", { name: "Switch to withdrawal" }).click();
  await views.getByRole("tab", { name: "JSON" }).click();
  const source = (await input.inputValue()).replaceAll("amount", "fee");
  await input.fill(source);
  await expect(tree).toBeVisible();
  const id = (await tree.getAttribute("data-tree-id"))!;
  expect(id).not.toBe(original);
  await share.click();
  await expect(views.getByRole("status")).toContainText("Program link copied");
  const url = new URL(await page.evaluate(() => navigator.clipboard.readText()));
  expect(url.pathname + url.search).toBe("/");
  expect(url.hash.startsWith("#program=")).toBe(true);
  await page.goto("about:blank");
  await page.goto(url.href);
  await expect(tree).toHaveAttribute("data-tree-id", id);
  await expect(views.getByRole("tab", { name: "JSON" })).toHaveAttribute("aria-selected", "true");
  await expect(input).toHaveValue(source);
  await expect(views.getByRole("status")).toContainText("code/pilot19");
  await views.getByRole("button", { name: "Reset program" }).click();
  expect(new URL(page.url()).hash).toBe("");
  await expect(tree).toHaveAttribute("data-tree-id", original!);
  await page.goto("/docs#program=broken&view=english&syntax=code%2Fv0");
  await expect(views.getByRole("status")).toContainText("Couldn’t open");
  await expect(tree).toHaveAttribute("data-tree-id", original!);
  await input.fill("broken");
  await expect(share).toBeDisabled();
});

test("a program link from before the words changed opens the same program in today's words", async ({ page }) => {
  // The benchmark's own module still writes the words such a link holds, and a syntax that is gone.
  const program = recorded.renderCode(recorded.DEMO, recorded.BASE.code);
  expect(program).not.toBe(content.views.code);
  await page.goto(`/docs#${new URLSearchParams({ program, syntax: "code/g10", view: "code" })}`);
  const views = page.getByRole("region", { name: "Program views" });
  await expect(views.getByRole("tab", { name: "Code", exact: true })).toHaveAttribute("aria-selected", "true");
  await expect(views.getByRole("textbox")).toHaveValue(content.views.code.trimEnd());
  await expect(views.getByRole("status")).not.toContainText("Couldn’t open");
});
