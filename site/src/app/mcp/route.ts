// tock for any agent that speaks MCP: https://tock.tickerz.com/mcp. No key, no session, nothing kept.
import { createMcpHandler } from "mcp-handler";
import { z } from "zod";
import { primer, version, type Json } from "@/generated/tock.js";
import { checkSource, LIMITS, runProgram } from "@/lib/use";

export const maxDuration = 15;

const readOnly = { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false };
const say = (body: { ok: boolean }) => ({ content: [{ type: "text" as const, text: JSON.stringify(body) }], isError: !body.ok });
const program = z.string().min(1).max(LIMITS.program);

const handler = createMcpHandler((server) => {
  server.registerTool("learn_tock", {
    title: "Learn tock",
    description: "The whole language on one page. Read it once before writing a program for run_tock.",
    inputSchema: z.object({}),
    annotations: readOnly,
  }, async () => ({ content: [{ type: "text", text: primer }] }));
  server.registerTool("run_tock", {
    title: "Run a program",
    description: "Runs a tock program on one JSON input and returns its JSON answer. Use it for exact work a model gets wrong by hand: counting, dates, rules, schedules, parsing. A program has no files, network, clock or randomness, so the same input always gives the same answer. It stops after one second.",
    inputSchema: z.object({ program: program.describe("The program, with fn main(input) { ... }. Call learn_tock first if you have not."), input: z.unknown().optional().describe("Any JSON value, given to main") }),
    annotations: readOnly,
  }, async ({ program, input }) => say(await runProgram(program, (input ?? null) as Json)));
  server.registerTool("check_tock", {
    title: "Check a file",
    description: "Checks the text of any .tock file. A program: runs the examples written in it and says which came out wrong. A Solana contract (program name { ... }): compiles it, returns the Anchor Rust, or each error with its line and fix. A counting rule (rule NAME { ... }): returns it in plain English with its hash.",
    inputSchema: z.object({ source: program.describe("The text of the file") }),
    annotations: readOnly,
  }, async ({ source }) => say(await checkSource(source)));
}, {
  serverInfo: { name: "tock", version },
  instructions: "tock is a small language for exact work. Call learn_tock once, write a program with the examples you were given in it, check_tock it, then run_tock it on the real input.",
});

export { handler as GET, handler as POST, handler as DELETE };
