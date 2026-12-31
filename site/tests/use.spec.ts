import { expect, test } from "@playwright/test";

const rpc = (method: string, params: object, id = 1) => ({
  headers: { "Content-Type": "application/json", Accept: "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18" },
  data: { jsonrpc: "2.0", id, method, params },
});
/** A JSON-RPC answer, sent as JSON or as one event. */
const answer = (text: string) => JSON.parse(text.startsWith("{") ? text : text.split("\n").find((l) => l.startsWith("data:"))!.slice(5)).result;

test("a changed order is priced by the server, and a broken one says so", async ({ page }) => {
  await page.goto("/use");
  const order = page.getByLabel("The order"), send = page.getByRole("button", { name: "Send it" }), out = page.locator("output");
  await order.fill('{"total": 62, "items": 4}');
  await send.click();
  await expect(out).toHaveText('{"ok":true,"answer":0}');
  await order.fill("{");
  await order.press("Enter");
  await expect(out).toHaveText("The order is not JSON.");
  await order.fill('{"total": "x", "items": 1}');
  await send.click();
  await expect(out).toContainText('"ok":false');
});

test("the API runs a program, checks all three kinds of file and refuses the rest", async ({ request }) => {
  const run = (data: unknown) => request.post("/api/run", { data }), check = (source: string) => request.post("/api/check", { data: { source } });
  const r = await run({ program: "fn main(n) { return n * 2 }", input: 21 });
  expect(await r.json()).toEqual({ ok: true, answer: 42 });
  expect(r.headers()["access-control-allow-origin"]).toBe("*");
  // Which limit a program meets first depends on the server: steps and size, the clock or the memory.
  const ended = { ok: false, reason: expect.stringMatching(/^(stopped|time|memory)$/) };
  expect(await (await run({ program: "fn main(n) { while true { } }" })).json()).toMatchObject(ended);
  expect(await (await run({ program: 'fn main(n) {\n let s = "aaaaaaaaaaaaaaaa"\n for i in 24 { s = s + s }\n return len(split(s, ""))\n}' })).json()).toMatchObject(ended);
  expect((await run({ program: 7 })).status()).toBe(400);
  expect((await run([1])).status()).toBe(400);
  expect((await run({ program: "#".repeat(70_000) })).status()).toBe(413);
  expect((await run({ program: "fn main(n) { return n }", input: "x".repeat(800_000) })).status()).toBe(413);
  expect(await (await check("example 1 -> 3\nfn main(n) { return n * 2 }")).json()).toMatchObject({ ok: false, language: "program", examples: [{ ok: false, answer: 2 }] });
  // No example is not a pass, and an example's answer is held to the same size as a run's.
  expect(await (await check("fn main(n) { return n }")).json()).toMatchObject({ ok: false, language: "program", examples: [], problems: [{ message: expect.stringContaining("no example") }] });
  expect((await check("example 200000 -> []\nfn main(n) { return range(n) }")).status()).toBe(413);
  const contract = 'declare_id!("7PxhmDuhhe394QJgKyW1P7Ce4dPCfFPN2yKq4KCCj7Vj");\n\nprogram counter {\n    account Counter { owner: Pubkey, total: u64 }\n    accounts Add { #[account(mut)] counter: Account<Counter>, owner: Signer }\n    instruction fn add(ctx, amount: u64) -> Result<()> { add!(counter.total, amount); Ok(()) }\n}\n';
  const refused = await (await check(contract)).json();
  expect(refused).toMatchObject({ ok: false, language: "contract", rust: null });
  expect(refused.problems[0]).toMatchObject({ code: "SHI001" });
  const rule = await (await check(await (await request.get("/recount/perm.tock")).text())).json();
  expect(rule).toMatchObject({ ok: true, language: "rule", ticker: "PERM" });
  expect(rule.hash).toMatch(/^[0-9a-f]{64}$/);
});

test("an agent connects over MCP, learns the language and runs a program", async ({ request }) => {
  const call = async (method: string, params: object) => answer(await (await request.post("/mcp", rpc(method, params))).text());
  const hello = await call("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "test", version: "1" } });
  expect(hello.serverInfo.name).toBe("tock");
  const { tools } = await call("tools/list", {});
  expect(tools.map((t: { name: string }) => t.name)).toEqual(["learn_tock", "run_tock", "check_tock"]);
  expect((await call("tools/call", { name: "learn_tock", arguments: {} })).content[0].text).toContain("## Order of a program");
  const ran = await call("tools/call", { name: "run_tock", arguments: { program: "fn main(xs) { return sum(xs) }", input: [1, 2, 3] } });
  expect(JSON.parse(ran.content[0].text)).toEqual({ ok: true, answer: 6 });
  const bad = await call("tools/call", { name: "run_tock", arguments: { program: "fn main(xs) { return" } });
  expect(bad.isError).toBe(true);
});

test("the package is served as code that a page elsewhere can import", async ({ request }) => {
  const { paths } = await (await request.get("/openapi.json")).json();
  expect(Object.keys(paths)).toEqual(expect.arrayContaining(["/api/run", "/api/check"]));
  const url = (await (await request.get("/docs/use")).text()).match(/\/js\/tock-[\d.]+\.js/)![0];
  const r = await request.get(url);
  expect(r.status()).toBe(200);
  expect(r.headers()["content-type"]).toContain("javascript");
  expect(r.headers()["access-control-allow-origin"]).toBe("*");
});
