import copy from "@/data/loop.json";
import { plainOnServer } from "./server-compile.ts";

// The loop at labs.tickerz.com: a program that runs experiments in tock and keeps the shorter programs it finds.
// Its rule for keeping one is `matches` in labs/worker/research.mjs: the same answer on all 256 inputs.
export const FEED = "https://tickerz-labs-research.tickerz.workers.dev/runs";

export type Loop = {
  rounds: number;
  kept: number;
  /** When the newest round ended. */
  at: string;
  /** The newest rounds first: whether each found a shorter program. */
  recent: boolean[];
  /** The biggest saving so far, in today's words: the record keeps the old spelling of early rounds. */
  best: { before: string; after: string };
};

const whole = (n: unknown): n is number => Number.isSafeInteger(n) && (n as number) >= 0;
const program = (s: unknown): s is string => typeof s === "string" && s.length > 0 && s.length < 400;

/** What the page shows of the feed, or null when the feed is not what we expect. */
export function readLoop(feed: unknown): Loop | null {
  const r = (feed as { research?: Record<string, unknown> } | null)?.research;
  const recent = r?.recent, best = r?.example as { previous?: unknown; source?: unknown } | undefined;
  if (!r || !whole(r.count) || !whole(r.adoptions) || !Array.isArray(recent) || !recent.length) return null;
  if (!recent.every((x) => whole(x?.adopted)) || Number.isNaN(Date.parse(recent[0].at))) return null;
  if (!program(best?.previous) || !program(best?.source) || best.source.length >= best.previous.length) return null;
  const [before, after] = [best.previous, best.source].map(plainOnServer);
  return { rounds: r.count, kept: r.adoptions, at: recent[0].at, recent: recent.map((x) => x.adopted > 0), best: { before, after } };
}

/** The loop now, or the copy in src/data/loop.json with its own date when the feed does not answer. */
export async function loop(): Promise<Loop> {
  try {
    const response = await fetch(FEED, { signal: AbortSignal.timeout(3500), next: { revalidate: 120 } });
    if (response.ok) return readLoop(await response.json()) ?? copy;
  } catch {
    /* The copy says when it is from. */
  }
  return copy;
}
