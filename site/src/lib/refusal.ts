/** The compiler's own message, taken apart: the line it refuses, the part it points at, why, and what to write instead. */
export type Refusal = { before: string; wrong: string; after: string; why: string; fix: string };

export function refusal(says: string): Refusal {
  const lines = says.split("\n"), at = lines.findIndex((l) => /^\s*\d+ \| /.test(l)), mark = lines[at + 1]?.match(/^(\s*\| )(\s*)(\^+) (.+)$/);
  const help = lines.find((l) => /^\s*= help: /.test(l));
  if (at < 0 || !mark || !help) throw new Error(`no line, mark or help in: ${lines[0]}`);
  const code = lines[at].slice(lines[at].indexOf("| ") + 2), from = mark[2].length, to = from + mark[3].length;
  // A mark on an opening quote is about the words inside it: the sentence the message repeats, or all of them.
  let start = from, end = to;
  if (code[from] === '"' && to === from + 1) {
    end = code.indexOf('"', to) + 1 || code.length;
    const said = code.slice(to, end - 1).split(/(?<=\.) /).find((x) => lines[0].toLowerCase().includes(x.toLowerCase().replace(/\.$/, "")));
    if (said) { start = code.indexOf(said, to); end = start + said.length; }
  }
  return { before: code.slice(0, start).trimStart(), wrong: code.slice(start, end), after: code.slice(end), why: mark[4], fix: help.replace(/^\s*= help: /, "") };
}

/** The compiler prints its reasons small, as compilers do. On a page they are sentences; a name in code keeps its case. */
export const sentence = (text: string) => text.replace(/^[a-z]+(?![a-z_])/, (w) => w[0].toUpperCase() + w.slice(1)).replace(/\. a /, ". A ").replace(/([^.!?])$/, "$1.");
