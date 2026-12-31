import type { Json } from "@/generated/tock.js";
import { bodyOf, preflight, reply, runProgram, wrong } from "@/lib/use";

export const maxDuration = 15;

export async function POST(request: Request) {
  const body = await bodyOf(request);
  if (body === "size") return reply({ ok: false, reason: "size", error: "The request is too large." });
  if (typeof body?.program !== "string") return wrong('Send JSON: {"program": "fn main(input) { return input }", "input": 1}');
  return reply(await runProgram(body.program, (body.input ?? null) as Json));
}
export const OPTIONS = preflight;
