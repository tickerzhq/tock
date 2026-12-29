import { decode, encode, TEST, TRAIN, train } from "./signals.ts";
import { learnTranslation, selectMessages, shuffledTraining } from "./translate.ts";

/** The round of the loop at labs.tickerz.com that the film shows (film/round.json), and the thing it says first. */
export const ROUND = 14987663, THING = 117;
/** How many examples the stranger is shown at most. */
export const EXAMPLES = 4;

/** Two pairs of small networks, each with a signal of its own, and what a listener of the second makes of the first, after 0 to 4 examples. */
export function meet(seed: number) {
  const a = train(2 * seed), b = train(2 * seed + 1), pool = shuffledTraining(TRAIN, seed);
  const say = (thing: number) => encode(a.sender, thing);
  // An example is one thing said both ways. They are picked from the first pair's signals alone.
  const pairs = selectMessages(pool.map(say), EXAMPLES).map((i): [number, number] => [say(pool[i]), encode(b.sender, pool[i])]);
  const partner = (signal: number) => decode(a.receiver, signal);
  const stranger = Array.from({ length: EXAMPLES + 1 }, (_, n) => {
    const turn = n ? learnTranslation(pairs.slice(0, n)) : (signal: number) => signal;
    return (signal: number) => decode(b.receiver, turn(signal));
  });
  return { say, partner, stranger, understood: stranger.map((hears) => TEST.map((thing) => hears(say(thing)) === thing)) };
}
export const wrong = (a: number, b: number) => [...((a ^ b) & 255).toString(2)].filter((x) => x === "1").length;
