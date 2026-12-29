// Suites other people wrote, with tock added: the pages say what the results files say, and every tock program is right on small inputs.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { compile } from "../compiler/tock.mjs";
import * as lang from "../outside/lang-bench/tables.mjs";
import * as plb from "../outside/plb2/tables.mjs";
const at = (p) => fileURLToPath(new URL(`../outside/${p}`, import.meta.url)), text = (p) => readFileSync(at(p), "utf8"), sh = promisify(execFile);

test("lang-bench: the page says what the results say, and nobody was left out", () => {
  const page = text("lang-bench/README.md"), r = JSON.parse(text("lang-bench/results.json")); assert.equal(lang.filled(page, r), page); assert.ok(!/[\u2013\u2014!]/.test(page.replace(/<!--|!=/g, "")));
  assert.equal(r.suite.commit, lang.COMMIT); assert.deepEqual(Object.keys(r.checks), lang.TASKS);
  for (const t of lang.TASKS) for (const l of lang.LANGS) {
    const [a, b] = r.checks[t][l].split("/"); assert.equal(a, b, `${t} ${l}`);
    for (const s of ["S", "M", "L"]) { const c = r.tasks[t][s][l]; if (c.stopped) { assert.equal(l, "tock"); continue; } assert.equal(c.time_ns.length, r.config.runs, `${t} ${s} ${l}`); assert.ok(c.min_ms <= c.q1_ms && c.q1_ms <= c.median_ms && c.median_ms <= c.q3_ms && c.q3_ms <= c.max_ms); }
  }
});
// ChaCha20: the example of RFC 8439, section 2.4.2.
const letter = "Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
const secret = Buffer.concat([Buffer.from([...Array(32).keys()]), Buffer.from("000000000000004a0000000001000000", "hex"), Buffer.from(letter)]);
const sealed = "6e2e359a2568f98041ba0728dd0d6981e97e7aec1d4360c20a27afccfd9fae0bf91b65c5524733ab8f593dabcd62b3571639d624e65152ab8f530c359f0861d807ca0dbf500d6a6156a38e088a22b65e52bc514d16ccf806818ce91ab77937365af90bbf74a35be6b40b8eedf2785e42874d";
const SMALL = {
  sieve: [["100\n", "25 97\n"], ["2\n", "1 2\n"]],
  base64: [["aGVsbG8gd29ybGQh", "hello world!"], ["", ""], ["AP//gIEK", Buffer.from("00ffff80810a", "hex")], ["aGV*", "invalid input\n"], ["aGVsb", "invalid input\n"]],
  "binary-trees": [["6\n", "stretch tree of depth 7\t check: 255\n64\t trees of depth 4\t check: 1984\n16\t trees of depth 6\t check: 2032\nlong lived tree of depth 6\t check: 127\n"]],
  "k-nucleotide": [["GGTATTTTAATTTATAGTGG", "T 50.000\nA 25.000\nG 25.000\n\nTT 26.316\nTA 21.053\nAT 15.789\nGG 10.526\nGT 10.526\nAA 5.263\nAG 5.263\nTG 5.263\n\n1\tGGT\n1\tGGTA\n1\tGGTATT\n1\tGGTATTTTAATT\n1\tGGTATTTTAATTTATAGT\n"]],
  chacha20: [[secret, Buffer.from(sealed, "hex")], [secret.subarray(0, 48), ""]],
};
test("lang-bench: every tock program, built as the suite builds it, is right on small inputs", async () => {
  assert.deepEqual(Object.keys(SMALL).sort(), [...lang.TASKS].sort()); const dir = mkdtempSync(join(tmpdir(), "outside-"));
  try {
    for (const t of lang.TASKS) {
      const src = join(dir, t), out = join(dir, `${t}.out`); cpSync(at(`lang-bench/${t}`), src, { recursive: true }); copyFileSync(at("lang-bench/front.rs"), join(src, "front.rs")); await sh("node", [at("lang-bench/run.mjs"), "build", join(src, "main.tock"), out]); assert.ok(existsSync(out));
      for (const [given, want] of SMALL[t]) { writeFileSync(join(dir, "in"), given); const r = await sh(out, [join(dir, "in")], { encoding: "buffer" }); assert.equal(r.stdout.toString("hex"), Buffer.from(want).toString("hex"), `${t}: ${r.stdout}`); assert.match(r.stderr.toString(), /^time_ns=\d+\n$/); }
    }
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
test("plb2: the page says what the results say, and tock printed what the C printed", () => {
  const page = text("plb2/README.md"), r = JSON.parse(text("plb2/results.json")); assert.equal(plb.filled(page, r), page); assert.ok(!/[\u2013\u2014!]/.test(page.replace(/<!--/g, "")));
  assert.equal(r.suite.commit, plb.COMMIT); assert.deepEqual(Object.keys(r.tasks), plb.TASKS); assert.equal(r.other.tock, undefined);
  // What the page says in its first lines.
  const all = (l) => plb.TASKS.reduce((n, t) => n + r.tasks[t][l].median_ms, 0); for (const l of ["node", "bun", "luajit"]) assert.ok(all("tock") < all(l), l); for (const l of ["c", "rust", "go", "nim", "swift", "julia"]) for (const t of plb.TASKS) assert.ok(r.tasks[t].tock.median_ms > r.tasks[t][l].median_ms, `${l} ${t}`);
  for (const t of plb.TASKS) { assert.ok(r.tasks[t].tock && r.tasks[t].c); for (const c of Object.values(r.tasks[t])) { assert.equal(c.ms.length, r.runs); assert.ok(c.min_ms <= c.median_ms && c.median_ms <= c.max_ms); } }
});
test("plb2: every tock program is right on a small size", async () => {
  // What the C programs of the suite print for the same sizes, at the pinned commit.
  const small = { nqueen: ["8", "92\n"], bedcov: ["1000", "245283\n"], sudoku: ["1", "f7c06b2be3a37de4d7c68770ae0eca3111d647e84c72bb7e7ec5c13d1bc9c481"] }, dir = mkdtempSync(join(tmpdir(), "outside-"));
  try {
    for (const t of plb.TASKS) {
      const d = join(dir, t); cpSync(at("../compiler/rt.rs"), join(d, "rt.rs")); copyFileSync(at("plb2/main.rs"), join(d, "main.rs")); writeFileSync(join(d, "prog.rs"), compile(text(`plb2/${t}.tock`), { steps: 2 ** 40 })); await sh("rustc", ["--edition=2024", "-O", "-Awarnings", "-o", "prog", "main.rs"], { cwd: d });
      const [given, want] = small[t], { stdout } = await sh(join(d, "prog"), [given]); assert.equal(t === "sudoku" ? createHash("sha256").update(stdout).digest("hex") : stdout, want, t);
    }
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
