#!/usr/bin/env node
// Compiles speak.tock into film/out/speak. Needs rustc.
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { compile } from "../../bench/compiler/tock.mjs";
const HERE = new URL("./", import.meta.url).pathname, TO = join(HERE, "../out/speak-build"), read = (name) => readFileSync(join(HERE, name), "utf8");
mkdirSync(TO, { recursive: true });
writeFileSync(join(TO, "prog.rs"), compile(read("speak.tock")));
writeFileSync(join(TO, "rt.rs"), read("../../bench/compiler/rt.rs") + read("kept.rs"));
copyFileSync(join(HERE, "speak.rs"), join(TO, "main.rs"));
execFileSync("rustc", ["--edition=2024", "-O", "-Ctarget-cpu=native", "-Ccodegen-units=1", "-Awarnings", "-o", join(HERE, "../out/speak"), "main.rs"], { cwd: TO, stdio: "inherit" });
