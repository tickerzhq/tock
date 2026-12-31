// The GitHub Action: checks every .tock file under a path and puts each error on its line in the pull request.
// The compiler is the one the site runs (site/public/tock.wasm), so nothing is built or downloaded. A folder is read as `tock check`
// reads it. Programs of the experimental language, which `tock check` passes over, run the examples written in them.
import { appendFileSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { kind, check, test } from "../js/tock.js";
import { initSync, rule, transpile } from "../site/src/wasm/tock_wasm.js";

const named = /\.(tock|shi)$/, SKIP = new Set(["target", "node_modules", ".git", ".anchor"]);
export function programs(at) {
  if (!statSync(at).isDirectory()) return named.test(at) ? [at] : [];
  return readdirSync(at, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1)).flatMap((e) => {
    const path = join(at, e.name);
    return e.isDirectory() ? (SKIP.has(e.name) ? [] : programs(path)) : e.isFile() && named.test(e.name) ? [path] : [];
  });
}

const show = (v) => { const t = JSON.stringify(v); return t.length > 200 ? `${t.slice(0, 200)}...` : t; };
/** The problems in one file: line and column count from 1, and 0 is no place. */
export async function problems(source, name) {
  const language = kind(source);
  if (language === "program") {
    const read = check(source);
    // A file of helpers for other programs has no main. That is not a mistake.
    if (read.error === "no main") return [];
    if (!read.ok) return [{ severity: "error", line: 0, column: 0, message: read.error, text: `${name}: ${read.error}\n` }];
    const lines = source.split("\n").flatMap((l, i) => (/^\s*example\s/.test(l) ? [i + 1] : []));
    return (await test(source, { ms: 5000 })).examples.flatMap((x, i) => {
      if (x.ok) return [];
      const message = `example ${i + 1}: ${show(x.given)} should give ${show(x.expected)}, and gave ${"error" in x ? `an error: ${x.error}` : show(x.answer)}`;
      return [{ severity: "error", line: lines[i] ?? 0, column: 0, message, text: `${name}: ${message}\n` }];
    });
  }
  const { diags } = JSON.parse(language === "rule" ? rule(source, name) : transpile(source, false));
  return diags.map((d) => ({ severity: d.severity, line: d.line, column: d.line ? d.column + 1 : 0, message: `${d.message}${d.label ? ` ${d.label}` : ""}`, title: d.code, text: d.rendered }));
}

const safe = (s) => String(s).replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");
const field = (s) => safe(s).replace(/:/g, "%3A").replace(/,/g, "%2C");

async function main() {
  const home = process.env.GITHUB_WORKSPACE ?? process.cwd(), path = resolve(home, process.env.INPUT_PATH || ".");
  initSync({ module: readFileSync(new URL("../site/public/tock.wasm", import.meta.url)) });
  let files;
  try { files = programs(path); } catch { files = []; }
  let errors = 0;
  if (!files.length) { errors = 1; console.log(`::error::no tock programs under ${safe(process.env.INPUT_PATH || ".")}`); }
  for (const file of files) {
    const name = relative(home, file).split(sep).join("/");
    for (const p of await problems(readFileSync(file, "utf8"), name).catch((e) => [{ severity: "error", line: 0, message: e.message, text: `${name}: ${e.message}\n` }])) {
      if (p.severity === "error") errors++;
      // The text is the file's own, so it is printed where a line of it cannot be read as a command.
      const at = [`file=${field(name)}`, p.line && `line=${p.line}`, p.column && `col=${p.column}`, p.title && `title=${field(p.title)}`].filter(Boolean).join(",");
      console.log(`::${p.severity === "error" ? "error" : "warning"} ${at}::${safe(p.message)}`);
      console.log(p.text.replace(/^(\s*)::/gm, "$1: :").replace(/##\[/g, "## ["));
    }
  }
  const s = (n, w) => `${n} ${w}${n === 1 ? "" : "s"}`;
  console.log(errors ? `${s(errors, "error")} in ${s(files.length, "file")}.` : `ok. ${s(files.length, "file")}.`);
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `files=${files.length}\nerrors=${errors}\n`);
  process.exitCode = errors ? 1 : 0;
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
