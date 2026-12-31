// @generated from web/reading.tock by npm run web. Edit the .tock source.
import { Layout, Studies, Watch, Labs, Worlds, Signals, Pilot, Repair } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/research",
  "title": "research",
  "description": "Can one AI teach another a language nobody wrote? Every experiment, with its question, its answer and its data, the failures too."
});

export default function Page() {
  return (
    <Layout>
      <Studies title={"Every question, and its answer."} description={"Newest first. A study that failed says so in its first line."} />
      <Watch title={"Everyone starts with their own."} description={"Each agent has its own mark for one thing. Neighbors talk until they agree. Touch the wall to teach them yours."} />
      <Labs title={"How learning passes on."} description={"Tickerz Labs tests what survives when one AI hands what it learned to the next."} />
      <Worlds title={"Try the experiments."} description={"These run in your browser. Change something and watch what the AIs do."} />
      <Signals />
      <Pilot />
      <Repair />
    </Layout>
  );
}
