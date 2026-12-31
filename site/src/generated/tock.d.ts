export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
export type Limits = {
  /** The most time a program may take, in milliseconds. 1000 when left out. */
  ms?: number;
  /** The most memory its thread may use, in MB. 64 when left out. Browsers cannot limit it. */
  mb?: number;
};
/** "syntax": it cannot be read. "stopped": its own mistake, or about 3 million steps. "time" and "memory": your limits. */
export type Reason = "syntax" | "stopped" | "time" | "memory";
export class TockError extends Error { reason: Reason }

/** Runs a program in a thread of its own. For programs somebody else wrote, an AI too. */
export function run<T = Json>(program: string, input?: Json, limits?: Limits): Promise<T>;
/** Runs a program right here, with no limit on time or memory. Only for programs you trust. */
export function runSync<T = Json>(program: string, input?: Json): T;
export type Example = { given: Json; expected: Json; ok: boolean; answer?: Json; error?: string };
/** Runs the examples a program carries. `ok` is false when one is wrong, and when there are none. */
export function test(program: string, limits?: Limits): Promise<{ ok: boolean; examples: Example[] }>;
/** Whether a program can be read, without running it. */
export function check(program: string): { ok: boolean; error: string | null; examples: number };
/** What a .tock file is. "rule" and "contract" belong to the compiler, `tock check`, and cannot be run here. */
export function kind(source: string): "program" | "rule" | "contract";
/** The language in one page. Put it in a model's prompt and the model can write tock. */
export const primer: string;
/** This package's version. */
export const version: string;
