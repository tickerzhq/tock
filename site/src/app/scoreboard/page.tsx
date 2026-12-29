// @generated from web/reading.shi by npm run web. Edit the .shi source.
import { Layout, Places, Outside, Pilot, Signals, Repair, Refusals, Views, Speed, Targets, Tools, Models } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/scoreboard",
  "title": "scoreboard",
  "description": "Can agents use less code and make fewer mistakes? Inspect the programs, agent replies and compiler checks behind the results."
});

export default function Page() {
  return (
    <Layout>
      <Places title={"Every language, every measure."} description={"The same 14 programs in 23 languages, each program written by one AI and every answer checked. The number is the place: 1 is best. tock here is the experimental one, not the one you install."} source={{"href":"https://github.com/tickerzhq/tock/tree/main/bench/compiler/hand/wide","label":"The numbers behind the places"}} />
      <Outside title={"Checked by people who didn’t write it."} description={"Other people wrote these tools and tests. We ran them on tock and kept every result, the losses too."} source={{"href":"https://github.com/tickerzhq/tock/blob/main/docs/outside.md","label":"Run every check yourself"}} />
      <Pilot />
      <Signals />
      <Repair />
      <Refusals />
      <Views />
      <Speed />
      <Targets />
      <Tools />
      <Models />
    </Layout>
  );
}
