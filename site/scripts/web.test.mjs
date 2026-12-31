import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import test from "node:test";
import { compileSite, sources } from "./web.mjs";

const files = sources();
const result = compileSite(files);
const manifest = (build) => JSON.parse(build.get("src/generated/web.json"));

test("all Next page modules come from the checked-in .tock sources", () => {
  for (const [file, code] of result) {
    assert.equal(readFileSync(new URL("../" + file, import.meta.url), "utf8"), code, file + " is stale. Run npm run web.");
  }
  const routes = readdirSync(new URL("../src/app/", import.meta.url), { recursive: true })
    .filter((file) => /(^|\/)page\.tsx$/.test(file));
  assert.equal(routes.length, manifest(result).pages.length);
  for (const file of routes) assert.ok(result.has("src/app/" + file), file);
  assert.equal(manifest(result).pages.find((p) => p.path === "/p/[code]").priority, 0);
});

test("an edit in .tock changes the page composition, content and navigation", () => {
  const changed = compileSite({
    ...files,
    "home.tock": files["home.tock"].replaceAll("A language that\"", "Example title\""),
    "built.tock": files["built.tock"].replace("Block::Source, Block::Flow", "Block::Flow, Block::Source"),
    "navigation.tock": files["navigation.tock"].replace('"Research"', '"Goals"'),
  });
  const built = changed.get("src/app/built/page.tsx");
  assert.ok(built.indexOf("<Flow />") < built.indexOf("<Source />"));
  assert.match(changed.get("src/app/page.tsx"), /<Hero title=\{"Example title"\}/);
  assert.equal(manifest(changed).nav.main.find((n) => n.href === "/research").label, "Goals");
  assert.notEqual(manifest(result).sourceHash, manifest(changed).sourceHash);
  assert.equal(changed.get("src/app/tour/page.tsx"), result.get("src/app/tour/page.tsx"));
});

test("bad page, block, data or menu bindings stop the web build", () => {
  const bad = (file, before, after, message) => {
    const source = files[file].replace(before, after);
    assert.notEqual(source, files[file]);
    assert.throws(() => compileSite({ ...files, [file]: source }), message);
  };
  bad("home.tock", "Block::Hero", "Block::Unknown", /unknown block/);
  bad("home.tock", "Block::Teach(", "Block::Teach(3,", /arguments/);
  bad("reading.tock", "{exploitCount}", "{other}", /unknown data field/);
  bad("built.tock", '"/built"', '"/"', /duplicate route/);
  bad("built.tock", '"/built"', '"/somewhere else"', /invalid route/);
  bad("built.tock", "Block::Checks", "Block::Source", /repeated block/);
  bad("learn.tock", '"/p\/[code]", 0', '"/p\/[code]", 50', /priority/);
  bad("navigation.tock", '"/play"', '"/missing"', /unknown link/);
  bad("navigation.tock", '"BookOpen"', '"Typo"', /unknown icon/);
  assert.throws(() => compileSite({ ...files, "copy.tock": files["home.tock"] }), /duplicate declaration/);
});

test("a new study does not change the proof the kernels accepted", async () => {
  const { webProof } = await import("./web-proof.mjs");
  const read = (file) => JSON.parse(readFileSync(new URL("../src/generated/" + file, import.meta.url), "utf8"));
  const site = manifest(result), content = read("content.json"), library = read("library.json");
  const proof = webProof(site, content, library);
  assert.equal(webProof(site, content, [{ section: "research", path: "/research/written-today" }, ...library]), proof);
  assert.ok(proof.includes('"/docs/start"'), "a write-up the menu links to is in it");
});
