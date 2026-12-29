// A link or a draft from before December 2026 holds the old words (docs/old-words.md). The page opens it
// in today's words, through the compiler's own rewrite.
import { compiler } from "./compiler";

/** `doc` in today's words. A program the rewrite cannot read stays as it is, and the compiler says why. */
export async function inPlainWords(doc: string): Promise<string> {
  const r = await compiler().plain(doc);
  return r.ok ? r.plain : doc;
}
