import { FEED } from "./loop.ts";

// The other half of the loop at Labs (lib/loop.ts reads the first): each round two groups meet with three shared examples,
// and a program picks, before any score, which dictionary to trust. The feed keeps the totals of every round so far.
export const STRATEGIES = ["original", "fresh", "direct", "model"] as const;
export type Strategy = (typeof STRATEGIES)[number];
/** Trips in a round, the same in every round (labs/README.md). */
const TRIPS = 38400;

export type Rounds = {
  count: number; at: string;
  /** Rounds by how many of the three examples disagree with the old dictionary, with the share of trips each choice completed. */
  table: { disagree: number; rounds: number; share: Record<Strategy, number | null> }[];
  /** The last rounds: what the program's picks completed, what the best pick after the fact would have, and how often they were the same. */
  last: { rounds: number; picked: number; best: number; same: number };
};

type Totals = Record<string, Partial<Record<Strategy, { n: number; hits: number }>>>;
type Row = { at: string; total: number; hits: Partial<Record<Strategy | "learned", number | null>> };
const whole = (n: unknown): n is number => Number.isSafeInteger(n) && (n as number) >= 0;

/** What the page shows of the feed, or null when the feed is not what we expect. */
export function readRounds(feed: unknown): Rounds | null {
  const f = feed as { count?: unknown; recent?: Row[]; history?: Totals } | null;
  if (!f || !whole(f.count) || !f.history || !Array.isArray(f.recent) || !f.recent.length || Number.isNaN(Date.parse(f.recent[0].at))) return null;
  if (!f.recent.every((r) => whole(r.total) && r.total > 0 && whole(r.hits?.learned))) return null;
  const best = (r: Row) => Math.max(...STRATEGIES.map((s) => r.hits[s] ?? 0)), total = f.recent.reduce((n, r) => n + r.total, 0), share = (n: number) => (n * 100) / total;
  return {
    count: f.count, at: f.recent[0].at,
    table: Object.entries(f.history).sort(([a], [b]) => +a - +b).map(([disagree, row]) => ({
      disagree: Number(disagree), rounds: row.fresh?.n ?? 0,
      share: Object.fromEntries(STRATEGIES.map((s) => [s, row[s]?.n ? (row[s].hits * 100) / (row[s].n * TRIPS) : null])) as Record<Strategy, number | null>,
    })),
    last: { rounds: f.recent.length, picked: share(f.recent.reduce((n, r) => n + r.hits.learned!, 0)), best: share(f.recent.reduce((n, r) => n + best(r), 0)), same: f.recent.filter((r) => r.hits.learned === best(r)).length },
  };
}

/** The rounds now, or null when the feed does not answer: the study's own numbers are on the page either way. */
export async function rounds(): Promise<Rounds | null> {
  try {
    const response = await fetch(FEED, { signal: AbortSignal.timeout(3500), next: { revalidate: 120 } });
    return response.ok ? readRounds(await response.json()) : null;
  } catch {
    return null;
  }
}
