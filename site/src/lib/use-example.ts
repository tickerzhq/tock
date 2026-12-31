/** The one program /use shows in every place it can run. scripts/package.test.mjs runs its examples. */
export const RULE = `# Orders of 50 or more ship free.
# Otherwise 5, plus 2 for each item after the first.
example {"total": 62, "items": 4} -> 0
example {"total": 20, "items": 3} -> 9

fn main(order) {
  if order["total"] >= 50 { return 0 }
  return 5 + 2 * (order["items"] - 1)
}
`;
export const ORDER = { total: 20, items: 3 };
