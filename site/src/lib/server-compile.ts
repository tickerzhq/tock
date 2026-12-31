// Use the browser's compiler on the server for shared programs and the homepage replay.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { inflateRawSync } from "node:zlib";
import { initSync, lean_replay, plain, rule, transpile } from "../wasm/tock_wasm.js";
import type { CompileResult, Diag, LeanReplayRequest, LeanReplayResult } from "./types";

let ready = false;

function ensureReady() {
  if (!ready) {
    initSync({ module: readFileSync(join(process.cwd(), "public", "tock.wasm")) });
    ready = true;
  }
}

export function compileOnServer(src: string): Omit<CompileResult, "ms"> {
  ensureReady();
  return JSON.parse(transpile(src, false));
}

/** A counting rule in plain English, with the hash of its canonical form. */
export function ruleOnServer(src: string): { ok: boolean; ticker: string | null; hash: string | null; text: string; diags: Diag[] } {
  ensureReady();
  return JSON.parse(rule(src, "rule.tock"));
}

/** A program in today's words, through the compiler's own rewrite. A program it cannot read stays as it is. */
export function plainOnServer(src: string): string {
  ensureReady();
  const r = JSON.parse(plain(src));
  return r.ok ? r.plain : src;
}

export function replayOnServer({ src, csv, since, today }: LeanReplayRequest): LeanReplayResult {
  ensureReady();
  return JSON.parse(lean_replay(src, csv, since, today));
}

/** A share link's program: deflate-raw, base64url (lib/share.ts), in today's words. Null if the link doesn't hold one. */
export function decodeShared(code: string): string | null {
  if (!/^[A-Za-z0-9_-]{4,12000}$/.test(code)) return null;
  try {
    const out = inflateRawSync(Buffer.from(code, "base64url"), { maxOutputLength: 64 * 1024 }).toString("utf8");
    return out.trim() ? plainOnServer(out) : null;
  } catch {
    return null;
  }
}

/** What a link preview and the page title say about a program: its name and the compiler's verdict. */
export function verdict(src: string) {
  const r = compileOnServer(src);
  const firstError = r.diags.find((d) => d.severity === "error");
  return {
    ok: r.ok,
    program: r.program ?? src.match(/\bprogram\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{/)?.[1] ?? null,
    headline: r.ok ? "compiles" : firstError ? `error: ${firstError.message}` : "does not compile",
    line: firstError?.line ?? 0,
    /** The first error exactly as the CLI prints it, for the link preview. */
    rendered: firstError?.rendered ?? null,
  };
}
