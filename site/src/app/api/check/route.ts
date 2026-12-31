import { bodyOf, checkSource, preflight, reply, wrong } from "@/lib/use";

export const maxDuration = 15;

export async function POST(request: Request) {
  const body = await bodyOf(request);
  if (body === "size") return reply({ ok: false, reason: "size", error: "The request is too large." });
  if (typeof body?.source !== "string") return wrong('Send JSON: {"source": "the text of a .tock file"}');
  return reply(await checkSource(body.source));
}
export const OPTIONS = preflight;
