// Two questions asked of Virgil, the engine that forecasts Tickerz's daily counts. Every number is read from the two files
// tickerz committed with each score (tests/virgil.test.mjs pins them). Both rules were committed before a 2026 score was read.
import stranger from "../../public/virgil-stranger.json" with {type: "json"};
import surprise from "../../public/virgil-surprise.json" with {type: "json"};
import type {Block} from "./blocks.ts";

const format = (x: number) => x.toLocaleString("en-US");
const pct = (x: number) => (x * 100).toFixed(1) + "%";
const main = stranger.parts.main, holiday = stranger.parts.holiday;
const error = (arm: keyof typeof main.arms, part: {arms: typeof main.arms} = main) => part.arms[arm].error;
const [low, high] = stranger.against_plain.publisher;
/** The words below say the first test failed on publishers alone and the second found nothing. A new file that says otherwise needs new words. */
export const asWritten = !stranger.passed && !stranger.checks.better && stranger.checks.ranges && stranger.checks.holidays && low < 0 && high > 0
  && stranger.against_plain.change < 0 && !surprise.persistence.persists && !surprise.use.of_use && surprise.use.share === 0;

export const lower = pct(-stranger.against_plain.change);
export const forecasts = format(main.mornings);
export const compare = `Error ${error("stranger")}, against ${error("plain")} for the plain average of the models it starts from and ${error("weekday")} for a same weekday rule. Drawing the publishers again puts the difference anywhere from ${low} to ${high}.`;
export const rows: [string, number][] = [["Virgil, publisher left out", error("stranger")], ["Average of its models", error("plain")], ["Same weekday rule", error("weekday")]];
export const method = `${format(main.publishers)} publishers dealt into five groups. Each group is forecast by a Virgil that never saw its answers or its half-posted days, on ${forecasts} forecasts for past days of 2026.`;

export const carry: Block[] = [
  {h2: "Does what Virgil learns carry to a new publisher?", id: "new-publisher"},
  {p: "Virgil forecasts daily counts from public datasets. It trains again each month on the answers known by then. A public record is often half posted on the morning it is needed, so part of what Virgil learns is how each publisher fills in late."},
  {p: `Many series do not say when each row was posted, so Virgil cannot learn from them. We asked whether what it learned elsewhere still helps there. We dealt ${main.publishers} publishers into five groups and forecast each group with a Virgil that had none of its answers and none of its half-posted days. It could still read the settled counts.`},
  {table: {label: "Error on publishers Virgil never learned from, in units of a series' usual change", head: ["Forecaster", "Ordinary days", "Holidays"], rows: (["stranger", "plain", "weekday"] as const).map((k, i) => [rows[i][0], String(error(k)), String(error(k, holiday))])}},
  {p: `Its error was ${lower} below the average of the models it starts from, over ${forecasts} forecasts, and its 8 in 10 range held ${pct(main.arms.stranger.inside)} of the counts. The rule asked for more: a gain that holds whichever publishers are drawn. Drawing whole publishers again puts the difference between ${low} and ${high}, which includes no gain at all. The test failed, so series without posting dates get no forecast from it.`},
  {p: "Virgil's test against nine open models is a separate one. There, a program written in tock works out both errors a second time, and the result is published only if the two agree. It checks the arithmetic. It cannot tell whether a forecast was made without seeing the answer."},
  {links: [["Scores", "/virgil-stranger.json"], ["Virgil's public record", "https://tickerz.com/virgil"], ["The tock judge", "https://github.com/tickerzhq/tock/tree/main/bench/judge"]]},
];

const p = surprise.persistence;
export const held: Block[] = [
  {h2: "Asked again of Virgil"},
  {p: `The study above compares a number with its own normal, so what persists there may be no more than a good forecast already holds. We asked Virgil's 2026 forecasts. After a count landed outside the 8 in 10 range, the next one missed the same way ${pct(p.same_way)} of the time, against ${pct(p.by_chance)} by chance, over ${format(p.mornings)} forecasts of ${p.series} daily series. Moving the next forecast toward the last miss did not help in a trial on 2025, by any share we tried.`},
  {p: "So Virgil already holds what a surprise says about the next count. These are counts of public records. No price was read, and it says nothing about a market."},
];
