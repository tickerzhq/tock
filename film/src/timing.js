import beats from "./beats.json" with { type: "json" };
import data from "./data.json" with { type: "json" };

/** The clock the picture and the sound both read, in seconds. */
export const { fps, total, scenes } = beats;

/** When each drawing of the opening shows, in the seconds the scene leaves for them. */
const OPEN = 0.7, LAST = scenes.logo.dur - 0.9;
export const steps = data.steps.map((s, i) => ({ ...s, at: i === 0 ? 0 : OPEN + (LAST - OPEN) * s.when }));

/** Bars of the race: each language fills its lane in time with its own number, the slowest in `LANE` seconds. */
export const LANE = 3.4;
export const slowest = Math.max(data.before.geomean_us, ...Object.values(data.race.all));
export const lanes = data.race.languages.map(({ id, name }) => {
  const us = id === "tock" ? data.before.geomean_us : data.race.all[id];
  return { id, name, us, finish: scenes.race.at + scenes.race.go + (LANE * us) / slowest };
}).sort((a, b) => a.us - b.us);
