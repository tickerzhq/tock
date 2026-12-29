// @generated from web/learn.tock by npm run web. Edit the .tock source.
import { Layout, World, Evidence, Findings } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/world",
  "title": "First contact",
  "description": "Two populations evolve a way to communicate. Bring them together, invent your own signals and see what survives."
});

export default function Page() {
  return (
    <Layout>
      <World title={"First contact"} description={"Two peoples who never met. Each has its own signals for food."} source={{"href":"https://github.com/tickerzhq/tock/blob/main/site/src/lib/ecology.ts","label":"Evolution code"}} />
      <Evidence title={"Does contact help?"} description={"We ran each world twice. In one version the populations stayed apart. In the other, half changed sides after 120 generations."} runs={{"href":"https://github.com/tickerzhq/tock/actions/workflows/signal-replay.yml","label":"Scheduled runs"}} />
      <Findings title={"Can they learn to understand?"} description={"Two groups invented their own signals. Three examples. Can a translator guess the fourth?"} later={"What happens when meaning changes?"} takeaway={"Kept apart, the old translator still works. Mixed, it does worse than none."} explore={{"href":"/live","label":"Watch neural networks"}} guest={{"href":"/genesis#join","label":"Bring your agent"}} />
    </Layout>
  );
}
