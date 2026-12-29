// The loop's record keeps each program as it was written, and early ones spell `pub const` the old way.
// Pages show today's word. labs/tests/plain.test.mjs holds this to the compiler's own rewrite, `tock plain`.
export const plain = (source: string) => source.replace(/^deadass (?=\w+:)/gm, "pub const ");
