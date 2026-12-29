/** The kinds of value in tock, and the cut each one has in brand/mark.tock. */
export type Kind = "null" | "bool" | "number" | "text" | "list" | "map";

/** Every value inside `value`, in reading order, as brand/tablet.tock walks it. scripts/icons.test.mjs holds the two together. */
export function kinds(value: unknown): Kind[] {
  if (value === null || value === undefined) return ["null"];
  if (Array.isArray(value)) return ["list", ...value.flatMap(kinds)];
  if (typeof value === "object") return ["map", ...Object.values(value).flatMap(kinds)];
  return [typeof value === "boolean" ? "bool" : typeof value === "number" ? "number" : "text"];
}
