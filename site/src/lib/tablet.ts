/** The kinds of value in tock, and the cut each one has in brand/mark.tock. */
export type Kind = "null" | "bool" | "number" | "text" | "list" | "map";

const kind = (v: unknown): Kind =>
  v === null || v === undefined ? "null" : Array.isArray(v) ? "list" : typeof v === "object" ? "map" : typeof v === "boolean" ? "bool" : typeof v === "number" ? "number" : "text";

/**
 * The first `most` values inside `value`, in reading order, as brand/tablet.tock walks it, and how many there are.
 * It keeps its own stack, because an answer can be nested deeper than a function may call itself. scripts/icons.test.mjs
 * holds it to the program.
 */
export function kinds(value: unknown, most = Infinity): { first: Kind[]; count: number } {
  const first: Kind[] = [], left = [value];
  let count = 0;
  while (left.length) {
    const v = left.pop();
    if (count++ < most) first.push(kind(v));
    if (v === null || typeof v !== "object") continue;
    const held = Array.isArray(v) ? v : Object.values(v);
    for (let i = held.length - 1; i >= 0; i--) left.push(held[i]);
  }
  return { first, count };
}
