import {test,expect} from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import {readFileSync} from "node:fs";
// The number of codes comes from the committed data, so a new record does not break this test.
const distanceRecords=JSON.parse(readFileSync(new URL("../public/distance/records.json",import.meta.url),"utf8"));
// A file of Turgut's version 1.1.0 with the bytes of a version 1.0.0 file is the same code and has no row of its own.
const distanceCounted=distanceRecords.codes.filter((c:{same_bytes_as?:string})=>!c.same_bytes_as).length;
const distanceRun=distanceRecords.codes.filter((c:{same_bytes_as?:string,verdict:number|null})=>!c.same_bytes_as&&c.verdict!==null).length;
test("use the experiment at desktop and phone sizes",async({page})=>{
  const errors:string[]=[];
  page.on("pageerror",e=>errors.push(e.message));
  await page.emulateMedia({reducedMotion:"reduce"});
  await page.goto("/");
  for(const width of [320,390,768,901,1100,1440]){
    await page.setViewportSize({width,height:860});
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(width);
  }
  await page.getByRole("button",{name:"Play",exact:true}).click();await page.getByRole("button",{name:"Pause",exact:true}).click();
  await page.locator("#research > summary").click();
  await page.getByLabel(/Members who switch/).press("Home");
  await expect(page.locator("#research .takeaway")).toContainText("still helps");
  await page.goto("/?mix=50&g=1000#research");
  await expect(page.locator(".row strong")).toHaveText(["49","33","92"]);
  await page.locator("#research .details summary").click();
  expect(errors).toEqual([]);
  const axe=await new AxeBuilder({page}).withTags(["wcag2a","wcag2aa","wcag21aa"]).analyze();
  expect(axe.violations.map(v=>[v.id,v.nodes.map(n=>n.target).slice(0,4)])).toEqual([]);
});
test("API contract",async({request})=>{
  expect((await (await request.get("/api/score?seed=2&map=1302")).json()).route.hits).toBe(35814);
  expect((await request.get("/api/score?seed=2&map=1234")).status()).toBe(400);
  expect((await (await request.get("/api/experiments?seed=2")).json()).rule.passed).toBe(4);
  expect((await (await request.get("/api/challenge")).json()).examples.length).toBe(3);
});
test("navigation and the Tickerz grid",async({page})=>{
  await page.goto("/");
  for(const width of [320,390,768,920,1024,1100,1440,1920]){
    await page.setViewportSize({width,height:900});
    // The words, the population and the controls never share a pixel.
    const [head,field,foot]=await Promise.all([".pop-head",".pop-field",".pop-foot"].map(s=>page.locator(s).boundingBox()));
    expect(head!.y+head!.height).toBeLessThanOrEqual(field!.y+1);
    expect(field!.y+field!.height).toBeLessThanOrEqual(foot!.y+1);
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(width);
  }
  await page.getByRole("button",{name:"Search Labs"}).click();
  await page.getByLabel("Search topics").fill("memory");
  await page.getByRole("link",{name:/Memory and/}).click();
  await expect(page).toHaveURL(/#research$/);
  await page.keyboard.press("/");
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
});
test("results ledger and its Markdown twin",async({page,request})=>{
  await page.goto("/");
  const rows=page.locator(".lab-ledger>.drawer");
  await expect(rows).toHaveCount(9);
  for(const width of [390,1440]){
    await page.setViewportSize({width,height:900});
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(width);
  }
  await expect(rows.first().locator("summary strong")).toHaveText("3.05");
  const md=await request.get("/results.md");
  expect(md.headers()["content-type"]).toContain("text/markdown");
  const text=await md.text();
  for(const value of await rows.locator("summary strong").allTextContents())expect(text).toContain("Result: "+value+" ");
});
test("Markdown twins by path and by Accept header",async({request})=>{
  for(const [path,twin,words] of [["/","/md","Nobody gave them a language."],["/methods","/md/methods","## Can strangers understand each other?"],["/inheritance","/md/inheritance","## What the checks prove"],["/quant","/md/quant","## What runs now"],["/distance","/md/distance","## What you still trust"]]){
    const md=await request.get(twin);
    expect(md.headers()["content-type"]).toContain("text/markdown");
    const text=await md.text();
    expect(text).toContain(words);
    const negotiated=await request.get(path,{headers:{accept:"text/markdown"}});
    expect(negotiated.headers()["content-type"]).toContain("text/markdown");
    expect(await negotiated.text()).toBe(text);
    const html=await request.get(path);
    expect(html.headers()["content-type"]).toContain("text/html");
    expect(html.headers()["vary"]).toContain("Accept");
  }
  const llms=await (await request.get("/llms.txt")).text();
  expect(llms).toContain("](https://tock.tickerz.com)");
});
test("live rounds add up what the program inherited",async({page})=>{
  const round=(seed:number,learned:number,fresh:number,original:number)=>({at:"2026-12-15T00:00:00Z",seed,examples:[[0,1],[1,2],[2,3]],original:"0123",fresh:"0123",code:null,switched:false,conflicts:0,picked:"fresh",total:38400,hits:{original,fresh,direct:0,model:null,learned},neural:{chosen4:64,random4:8},rule:{passed:4}});
  const feed={count:3,recent:[round(1,30000,30000,20000),round(2,10000,10000,20000)],history:{"0":{original:{n:2,hits:38400},fresh:{n:2,hits:76800},direct:{n:2,hits:0},model:{n:1,hits:0}}}};
  await page.route("**/api/runs",r=>r.fulfill({json:feed}));
  await page.goto("/#rounds");
  const block=page.locator("#rounds .learned");
  await expect(block.getByRole("heading")).toHaveText("Across all 3 rounds");
  await expect(block.locator("tbody tr").first()).toHaveText(/0 of 3\s*2\s*50\.0%\s*100\.0%\s*0\.0%\s*0\.0%/);
  await expect(block).toContainText("it found 52.1% of routes");
  await expect(block).toContainText("would have found 65.1%");
  await expect(block).toContainText("matched that rule in 1 of 2");
});
test("result figures draw to their value when their number is opened, and start drawn with reduced motion",async({page})=>{
  const bar='#result-migration .lab-bars .hit i';
  const scale=()=>page.evaluate(s=>{const m=getComputedStyle(document.querySelector(s)!,"::after").transform;return m==="none"?1:+m.split("(")[1].split(",")[0]},bar);
  await page.setViewportSize({width:1440,height:900});
  await page.goto("/");
  await expect(page.locator("#result-migration .lab-fig")).toHaveAttribute("data-state","armed");
  expect(await scale()).toBe(0);
  await page.locator("#result-migration > summary").click();
  await expect.poll(scale,{timeout:4000}).toBeCloseTo(0.924,3);
  await expect(page.locator("#result-transfer .lab-ticks .hit")).toHaveCount(11);
  await page.emulateMedia({reducedMotion:"reduce"});
  await page.goto("/");
  await page.locator("#result-migration > summary").click();
  await expect(page.locator("#result-migration .lab-fig")).not.toHaveAttribute("data-state","armed");
  expect(await scale()).toBeCloseTo(0.924,3);
});
test("a population loses languages, and a visitor can add one",async({page})=>{
  await page.goto("/");
  const left=page.locator(".pop-count strong");
  await expect(left).toHaveText(/^\d+$/);
  await page.locator("#population").scrollIntoViewIfNeeded(); // they only talk while someone can see them
  const first=Number(await left.textContent());
  await expect.poll(async()=>Number(await left.textContent()),{timeout:20000}).toBeLessThan(first/2);
  await page.locator(".pop-field").click();
  await expect(page.locator(".pop-yours")).toContainText("speak yours");
});
test("the wall keeps what it was taught at any size",async({page})=>{
  await page.emulateMedia({reducedMotion:"reduce"});
  for(const [width,height] of [[1280,720],[1280,900],[390,664],[390,740]]){
    await page.setViewportSize({width,height});
    await page.goto("/");
    await expect(page.locator(".pop-field .tablet").first()).toBeAttached();
    await page.locator("#population").scrollIntoViewIfNeeded();
    const tall=()=>page.locator(".pop-field").evaluate(e=>e.clientHeight),before=await tall();
    await page.locator(".pop-field").click();
    await expect(page.locator(".pop-yours"),`${width} by ${height}`).toContainText("speak yours");
    expect(await tall(),`${width} by ${height}`).toBe(before);
  }
});
test("every page shares its own card, at the size it says, light enough for WhatsApp",async({request})=>{
  const seen=new Set<string>();
  for(const path of ["/","/inheritance","/methods","/quant","/distance","/proven"]){
    const html=await (await request.get(path)).text();
    const meta=(p:string)=>html.match(new RegExp(`<meta (?:property|name)="${p}" content="([^"]*)"`))?.[1];
    expect([meta("og:type"),meta("twitter:card"),meta("og:image:width"),meta("og:image:height")],path).toEqual(["website","summary_large_image","1200","630"]);
    expect(meta("og:image:alt"),path).toMatch(/^Tickerz Labs\. .+\.$/);
    expect(html,path).toContain('rel="manifest"');
    const card=await (await request.get(new URL(meta("og:image")!).pathname)).body();
    expect(card.length,path).toBeLessThan(300_000);
    seen.add(card.toString("base64"));
  }
  expect(seen.size).toBe(6);
});
test("the distance page shows every code at phone and desktop sizes",async({page})=>{
  const errors:string[]=[];
  page.on("pageerror",e=>errors.push(e.message));
  await page.goto("/distance");
  await expect(page.locator("h1")).toHaveText("Does the code catch every error?");
  await page.locator("#result > summary").click();
  await expect(page.locator('table[aria-label="Every code recounted"] tbody tr')).toHaveCount(distanceCounted);
  await page.locator("#exact > summary").click();
  await expect(page.locator('table[aria-label="Every code, exact distance"] tbody tr')).toHaveCount(distanceRun);
  for(const width of [320,390,768,1440]){
    await page.setViewportSize({width,height:900});
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(width);
  }
  expect((await (await page.request.get("/distance/records.json")).json()).codes.length).toBe(distanceRecords.codes.length);
  expect((await (await page.request.get("/distance/exact.json")).json()).summary.exact).toBe(distanceRun);
  expect(errors).toEqual([]);
  const axe=await new AxeBuilder({page}).withTags(["wcag2a","wcag2aa","wcag21aa"]).analyze();
  expect(axe.violations.map(v=>[v.id,v.nodes.map(n=>n.target).slice(0,4)])).toEqual([]);
});
