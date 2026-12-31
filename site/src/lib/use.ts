// What other people's code and agents can ask tock.tickerz.com to do: run a program, run its examples, check a contract, read a rule.
// Used by /api/run, /api/check and /mcp. Nothing asked here is stored or logged.
import { check, kind, run, test, TockError, type Json } from "@/generated/tock.js";
import { compileOnServer, ruleOnServer } from "./server-compile";
import type { Diag } from "./types";

export const LIMITS = { program: 64 * 1024, input: 256 * 1024, answer: 1024 * 1024, ms: 1000, mb: 64 } as const;
/** Threads at once in one server. A program can hold one for a second, so the rest wait their turn elsewhere. */
const SEATS = 8;
let taken = 0;

export type Trouble = { ok: false; reason: "syntax" | "stopped" | "time" | "memory" | "size" | "busy"; error: string };
const trouble = (reason: Trouble["reason"], error: string): Trouble => ({ ok: false, reason, error });
const bytes = (text: string) => Buffer.byteLength(text);

async function seated<T>(work: () => Promise<T>): Promise<T | Trouble> {
  if (taken >= SEATS) return trouble("busy", "Too many programs at once. Try again in a second, or run it in your own code: https://tock.tickerz.com/use");
  taken++;
  try { return await work(); } catch (e) {
    if (e instanceof TockError) return trouble(e.reason, e.message);
    throw e;
  } finally { taken--; }
}
const big = (program: string, input: Json = null) =>
  bytes(program) > LIMITS.program ? trouble("size", `A program can be ${LIMITS.program / 1024} KB here.`)
    : bytes(JSON.stringify(input)) > LIMITS.input ? trouble("size", `An input can be ${LIMITS.input / 1024} KB here.`) : null;
const tooBig = trouble("size", `An answer can be ${LIMITS.answer / 1024 / 1024} MB here.`);
const other = "This is a contract or a counting rule, which is checked, not run. Send it to check.";

export async function runProgram(program: string, input: Json = null) {
  const no = big(program, input);
  if (no) return no;
  if (kind(program) !== "program") return trouble("syntax", other);
  return seated(async () => {
    const answer = await run(program, input, LIMITS);
    if (bytes(JSON.stringify(answer)) > LIMITS.answer) return tooBig;
    return { ok: true as const, answer };
  });
}

type Problem = { line: number; column: number; code: string | null; message: string; help: string | null; text: string };
const problems = (diags: Diag[]): Problem[] =>
  diags.filter((d) => d.severity === "error").map((d) => ({ line: d.line, column: d.column, code: d.code, message: d.message, help: d.label, text: d.rendered }));

/** Says what a file is and whether it is right. A contract gets its Rust, a rule its words and hash, a program its examples run. */
export async function checkSource(source: string) {
  const no = big(source);
  if (no) return no;
  const language = kind(source);
  if (language === "rule") {
    const r = ruleOnServer(source);
    return { ok: r.ok, language, ticker: r.ticker, hash: r.hash, text: r.text, problems: problems(r.diags) };
  }
  if (language === "contract") {
    const r = compileOnServer(source);
    return { ok: r.ok, language, program: r.program, rust: r.ok ? r.rust : null, problems: problems(r.diags) };
  }
  const read = check(source);
  if (!read.ok) return { ok: false, language, examples: [], problems: [{ line: 0, column: 0, code: null, message: read.error!, help: null, text: read.error! }] };
  return seated(async () => {
    const { ok, examples } = await test(source, LIMITS);
    if (bytes(JSON.stringify(examples)) > LIMITS.answer) return tooBig;
    // With no example, nothing about the program has been shown to be right.
    const none = "It has no example, so nothing was checked. Write one above main: example INPUT -> OUTPUT";
    return { ok, language, examples, problems: examples.length ? [] : [{ line: 0, column: 0, code: null, message: none, help: null, text: none }] };
  });
}

const CORS = { "Access-Control-Allow-Origin": "*", "Access-Control-Allow-Methods": "POST, OPTIONS", "Access-Control-Allow-Headers": "Content-Type", "Cache-Control": "no-store", "X-Robots-Tag": "noindex" };
export const preflight = () => new Response(null, { status: 204, headers: { ...CORS, "Access-Control-Max-Age": "86400" } });
/** 200 for every answer about the program itself, a refusal too. The rest is the request: 400, 413, 429. */
export const reply = (body: object) => {
  const reason = "reason" in body ? body.reason : null;
  return Response.json(body, { status: reason === "size" ? 413 : reason === "busy" ? 429 : 200, headers: { ...CORS, ...(reason === "busy" ? { "Retry-After": "1" } : {}) } });
};
export const wrong = (error: string) => Response.json({ ok: false, reason: "request", error }, { status: 400, headers: CORS });

/** The JSON body of a request, read no further than it may be. Null when it is not an object. */
export async function bodyOf(request: Request): Promise<Record<string, unknown> | null | "size"> {
  const most = 2 * (LIMITS.program + LIMITS.input);
  const reader = request.body?.getReader();
  if (!reader) return null;
  const parts: Uint8Array[] = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    // Too much is read to its end and dropped: an answer sent before that cuts the caller's next request off.
    if (size > 16 * most) { await reader.cancel(); break; }
    if (size <= most) parts.push(value);
  }
  if (size > most) return "size";
  try {
    const body: unknown = JSON.parse(Buffer.concat(parts).toString("utf8"));
    return body && typeof body === "object" && !Array.isArray(body) ? (body as Record<string, unknown>) : null;
  } catch { return null; }
}
