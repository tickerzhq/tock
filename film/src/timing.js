import beats from "./beats.json" with { type: "json" };
import data from "./data.json" with { type: "json" };

/** The clock the picture and the sound both read, in seconds. */
export const { fps, total, scenes } = beats;

/** When each drawing of the opening shows, by the edit it belongs to: quick inside an edit, a rest where it lands. */
const OPEN = 0.7, LAST = scenes.logo.dur - 0.9;
const weights = data.steps.map((s, i) => (i === 0 ? 0 : data.steps[i - 1].land ? 9 : 1));
const sum = weights.reduce((a, b) => a + b, 0);
let at = OPEN;
export const steps = data.steps.map((s, i) => ({ ...s, at: i === 0 ? 0 : (at += ((LAST - OPEN) * weights[i]) / sum) }));

/** Bars of the race: each language fills its lane in time with its own number, the slowest in `LANE` seconds. */
export const LANE = 3.4;
const slowest = data.before.geomean_us;
export const lanes = data.race.languages.map(({ id, name }) => {
  const us = id === "tock" ? data.before.geomean_us : data.race.all[id];
  return { id, name, us, finish: scenes.race.at + scenes.race.go + (LANE * us) / slowest };
}).sort((a, b) => a.us - b.us);
