type Message = [number, string, string];
type Block = { who: string; from: number; to: number; text: string; reply: string | null };

export function solve(messages: Message[]) {
  const blocks: Block[] = [];
  for (const [at, who, full] of messages) {
    let text = full;
    let reply: string | null = null;
    if (full.startsWith("@")) {
      const space = full.indexOf(" ");
      if (space > 1) {
        reply = full.slice(1, space);
        text = full.slice(space + 1);
      }
    }
    const last = blocks[blocks.length - 1];
    if (reply === null && last !== undefined && last.who === who && at - last.to <= 5) {
      last.to = at;
      last.text += " / " + text;
    } else {
      blocks.push({ who, from: at, to: at, text, reply });
    }
  }
  return blocks;
}
