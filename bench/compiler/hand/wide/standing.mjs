// Where a run puts tock on time, in words, made from the numbers so that no page has to be told when they change.
// Two languages within EVEN of each other are level: one shared machine cannot tell them apart.
export const EVEN = 1.05;
const and = (names) => (names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`);
const ORDINAL = ["First", "Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Eighth", "Ninth", "Tenth"];
const short = (name) => name.split(/,| on /)[0];

/** `time`: microseconds by language id. `languages`: their names by id. */
export function standing(time, languages) {
  const others = Object.keys(time).filter((id) => id !== "tock").sort((a, b) => time[a] - time[b]);
  const level = others.filter((id) => Math.max(time[id], time.tock) / Math.min(time[id], time.tock) < EVEN), faster = others.filter((id) => time[id] < time.tock && !level.includes(id));
  const behind = others.length - level.length - faster.length;
  return { level: level.map((id) => short(languages[id])), faster: faster.map((id) => short(languages[id])), behind, count: others.length + 1, place: faster.length + 1 };
}

/** The headline: `Level with C and Zig. Ahead of 20 others.` */
export function headline(time, languages) {
  const { level, faster, behind, count, place } = standing(time, languages);
  if (!faster.length) return level.length ? `Level with ${and(level)}. Ahead of ${behind} other${behind === 1 ? "" : "s"}.` : `First of ${count} languages on time.`;
  return `${ORDINAL[place - 1] ?? `${place}th`} of ${count} languages. ${faster.length > 3 ? `${faster[0]} is first` : `Only ${and(faster)} ${faster.length === 1 ? "is" : "are"} faster`}.`;
}

/** How many times as long tock takes as C on the programs its compiler was not worked on with (fresh/results.json). */
export const onFresh = (fresh) => Math.exp(Object.values(fresh.tasks).reduce((s, t) => s + Math.log(t.tock / t.c), 0) / Object.keys(fresh.tasks).length);

/** The answer a write-up opens with. */
export function answer(time, languages, fresh) {
  const { level, faster, behind } = standing(time, languages), r = onFresh(fresh), n = Object.keys(fresh.tasks).length;
  const here = `${faster.length ? `${and(faster)} ${faster.length === 1 ? "is" : "are"} faster than tock` : level.length ? `tock is level with ${and(level)}` : "tock is the fastest"}, and ahead of ${behind} languages`;
  return `On these programs ${here}. On ${n} programs its compiler was never worked on with, ${r > EVEN ? `C is ${r.toFixed(1)} times as fast` : r < 1 / EVEN ? `it is ${(1 / r).toFixed(1)} times as fast as C` : "it is level with C"}.`;
}
