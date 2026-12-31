// @generated from web/reading.tock by npm run web. Edit the .tock source.
import { Layout, Places, Outside, Reports, Speed, Views, Targets, Tools, Models } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/benchmarks",
  "title": "benchmarks",
  "description": "tock beside 22 other languages on eight measures, on other people’s test suites, and every run with its date, its machine and what it loses."
});

export default function Page() {
  return (
    <Layout>
      <Places title={"Every language, every measure."} description={"The same 14 programs in 23 languages, each written by one AI and every answer checked. The number is the place: 1 is best. This is the experimental tock, not the one you install."} source={{"href":"/benchmarks/languages","label":"The numbers, and what may be unfair"}} />
      <Outside title={"Checked by people who didn’t write it."} description={"Other people wrote these tools and tests. We ran them on tock and kept every result, the losses too."} source={{"href":"/docs/outside","label":"Run every check yourself"}} />
      <Reports title={"Every run, written up."} description={"What was timed, on what machine, and what we would not claim from it."} />
      <Speed />
      <Views />
      <Targets />
      <Tools />
      <Models />
    </Layout>
  );
}
