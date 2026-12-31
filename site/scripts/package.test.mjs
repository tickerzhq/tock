import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test as it } from "node:test";
import { gunzipSync } from "node:zlib";
import { files, out, version } from "./package.mjs";
import { INTERPRETER } from "../../bench/compiler/tock.mjs";
import { RULE, ORDER } from "../src/lib/use-example.ts";

const repo = new URL("../../", import.meta.url).pathname, read = (f) => readFileSync(join(repo, f), "utf8");
const tock = await import("../../js/tock.js");
const built = files();
const temp = mkdtempSync(join(tmpdir(), "tock-use-"));
after(() => rmSync(temp, { recursive: true, force: true }));
const reason = (promise) => promise.then(() => "ran", (e) => e.reason);

it("the package is what js/ and the interpreter make, and a version that is out never changes", () => {
  assert.equal(read("js/tock.js"), built.tock, "js/tock.js is stale. Run node scripts/package.mjs.");
  assert.equal(read("site/src/generated/tock.js"), built.tock);
  assert.equal(readFileSync(out.js, "utf8"), built.tock, `version ${version} is out and holds something else. Raise the version in js/package.json.`);
  assert.deepEqual(gunzipSync(readFileSync(out.tgz)), built.tarball, `version ${version} is out and holds something else. Raise the version in js/package.json.`);
  for (const f of ["docs/use.md", "js/README.md"]) for (const [, v] of read(f).matchAll(/\/js\/tock-([\d.]+)\.(?:tgz|js)/g)) assert.equal(v, version, `${f} names another version`);
  assert.equal(tock.version, version);
});

it("npm installs it in an empty folder and Node runs it from there", () => {
  writeFileSync(join(temp, "package.json"), '{"name":"somebody-else","private":true,"type":"module"}');
  execFileSync("npm", ["i", "--offline", "--no-audit", "--no-fund", out.tgz], { cwd: temp, stdio: "pipe" });
  assert.deepEqual(readdirSync(join(temp, "node_modules/@tickerz/tock")).sort(), ["LICENSE", "README.md", "package.json", "tock.d.ts", "tock.js"]);
  writeFileSync(join(temp, "app.js"), 'import { run } from "@tickerz/tock"; console.log(await run("fn main(n) { return n * 2 }", 21));');
  assert.equal(execFileSync("node", ["app.js"], { cwd: temp, encoding: "utf8" }).trim(), "42");
});

it("answers as the interpreter the model wrote does", async () => {
  const run = new Function(`${INTERPRETER}return run;`)();
  for (const id of ["coins", "chat"]) {
    const program = read(`site/run/${id}.tock`), input = JSON.parse(read(`site/run/${id}.json`));
    assert.deepEqual(await tock.run(program, input), run(program, input));
    assert.deepEqual(tock.runSync(program, input), run(program, input));
  }
  assert.equal(await tock.run(RULE, ORDER), 9);
  assert.equal((await tock.test(RULE)).ok, true);
  assert.equal((await tock.test(RULE.replace("-> 9", "-> 8"))).ok, false);
  assert.equal((await tock.test("fn main(n) { return n }")).ok, false, "a program with no example has shown nothing");
});

it("a hostile program ends itself and nothing else", async () => {
  const grow = (n, then) => `fn main(n) {\n let s = "aaaaaaaaaaaaaaaa"\n for i in ${n} { s = s + s }\n return ${then}\n}`;
  // Which limit it meets first depends on the machine: steps and size, the clock or the memory. Meeting none is the fault.
  const ends = async (program, limits) => assert.match(await reason(tock.run(program, null, limits)), /^(stopped|time|memory)$/, program);
  await ends("fn main(n) { while true { } }");
  // Unbounded, this one ends the whole process: V8 will not make a list that long.
  await ends(grow(24, 'len(split(s, ""))'));
  await ends(grow(24, "s"));
  await ends("fn main(n) {\n let l = [1]\n for i in 60 { l = [l, l] }\n return l\n}", { ms: 5000 });
  assert.equal(await reason(tock.run("fn main(n) { while true { } }", null, { ms: 1 })), "time");
  assert.equal(await reason(tock.run("fn main(n) { return ")), "syntax");
  assert.equal(await reason(tock.run('fn main(n) { return fetch("https://example.com") }')), "stopped");
  for (const name of ["process", "globalThis", "require", "constructor", "Date", "__proto__"]) assert.equal(await reason(tock.run(`fn main(n) { return ${name} }`)), "stopped", name);
  assert.deepEqual(await tock.run('fn main(n) { let m = {}\n m["__proto__"] = {"x": 1}\n return m }'), JSON.parse('{"__proto__":{"x":1}}'));
  assert.equal({}.x, undefined);
});

it("tells the two languages apart in every .tock file of the repository", () => {
  const all = execFileSync("git", ["ls-files", "*.tock"], { cwd: repo, encoding: "utf8" }).trim().split("\n");
  assert.ok(all.length > 150);
  for (const f of all) {
    const is = /^(rules|examples\/vintage|site\/fixtures\/lean|site\/public\/recount)\//.test(f) ? "rule" : /^(bench\/(?!tasks)|brand\/|film\/|proof\/|site\/run\/)/.test(f) ? "program" : "contract";
    assert.equal(tock.kind(read(f)), is, f);
  }
});

const action = (path) => {
  try { return { code: 0, text: execFileSync("node", [join(repo, "action/index.mjs")], { encoding: "utf8", env: { ...process.env, GITHUB_WORKSPACE: repo, GITHUB_OUTPUT: "", INPUT_PATH: path } }) }; } catch (e) { return { code: e.status, text: e.stdout }; }
};
it("the GitHub Action passes what the compiler passes and puts each refusal on its line", () => {
  assert.deepEqual([action("rules").code, action("examples/trenches").code, action("docs/exploits/fixed").code, action("site/run").code], [0, 0, 0, 0]);
  for (const f of readdirSync(join(repo, "docs/exploits")).filter((f) => f.endsWith(".tock"))) {
    const { code, text } = action(`docs/exploits/${f}`);
    assert.equal(code, 1, f);
    assert.match(text, new RegExp(`^::error file=docs/exploits/${f},line=\\d+,col=\\d+,title=SHI\\d+::`, "m"));
  }
  assert.equal(action("docs/log").code, 1, "a folder with no program is a mistake, not a pass");
  // From a folder with a space in its name, as a runner's can have: it still runs.
  const spaced = join(temp, "a b");
  for (const f of ["action/index.mjs", "js/tock.js", "js/package.json", "site/src/wasm/tock_wasm.js", "site/public/tock.wasm", "site/package.json"]) cpSync(join(repo, f), join(spaced, f));
  writeFileSync(join(spaced, "package.json"), '{"type":"module"}');
  const there = spawnSync("node", [join(spaced, "action/index.mjs")], { encoding: "utf8", env: { ...process.env, GITHUB_WORKSPACE: repo, GITHUB_OUTPUT: "", INPUT_PATH: "docs/exploits" } });
  assert.equal(there.status, 1);
  assert.match(there.stdout, /errors? in /);
  writeFileSync(join(temp, "bad.tock"), 'example 1 -> "\\n::set-output name=a::b"\nfn main(n) { return n }\n');
  const { code, text } = action(join(temp, "bad.tock"));
  assert.equal(code, 1);
  assert.match(text, /line=1::example 1: 1 should give/);
  assert.equal(text.split("\n").filter((l) => /^\s*::/.test(l)).length, 1, "a program's text cannot give the runner a command");
});
