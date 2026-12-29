import { readFileSync } from "node:fs";
import { join } from "node:path";

/** Trips completed out of 100 with no dictionary, the original one and an updated one: by the share of members who switched groups, then by generation. */
export type Rates = { generations: number[]; percentages: number[]; rates: number[][][] };

const file = (name: string) => readFileSync(join(process.cwd(), "../labs", name), "utf8");

/** labs/app/rates.ts is made from public/migration.json by labs/scripts/rates.mjs. */
export function switchRates(): Rates {
  const text = file("app/rates.ts"), get = (name: string) => JSON.parse(text.match(new RegExp(`export const ${name} = (.+);`))![1]);
  return { generations: get("generations"), percentages: get("percentages"), rates: get("rates") };
}

export type Decision = { name: string; date: string; previous: number; answer: number; asked: { last: number[]; fresh: number[] } };
export type Decisions = { label: string; task: string; rows: Decision[] };

type Row = { domain: string; date: string; name: string; previous: number; answer: number; traces: Record<string, number[]> };
const BASKET = "How many whole baskets does €100 buy, when one costs what €1 bought in January 2025?";
const GROUPS = [["Holdout", "Later rates", BASKET, "Fixed tree"], ["Budget", "Early rates", BASKET, "Binary"], ["Meeting", "Time zones", "Which is the last ten-minute slot, in UTC, that starts by 6 pm local time?", "Binary"]] as const;

/** Every decision of labs/public/inheritance.json, with the questions asked from the last answer and from nothing. */
export function decisions(): Decisions[] {
  const rows = JSON.parse(file("public/inheritance.json")) as Row[];
  return GROUPS.map(([domain, label, task, fresh]) => ({
    label, task,
    rows: rows.filter((r) => r.domain === domain).map(({ name, date, previous, answer, traces }) => ({ name, date, previous, answer, asked: { last: traces.Previous, fresh: traces[fresh] } })),
  }));
}
