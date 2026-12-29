// @generated from web/built.tock by npm run web. Edit the .tock source.
import { Layout, Films, Source, Flow, Stack, Design, Checks, Open } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/built",
  "title": "how it's built",
  "description": "See how tock defines the pages of this Next.js site and how its Rust compiler runs in the browser."
});

export default function Page() {
  return (
    <Layout>
      <Films title={"tock drew these."} description={"Every pixel and every note came out of a tock program. No camera, no editor, no samples."} films={[{"id":"numbers","title":"The numbers","line":"Where tock stands among 23 languages, and what it refuses."},{"id":"evolve","title":"How it came to be","line":"Two networks agree on a signal. Then other AIs write in it, rewrite it and compile it."}]} source={{"href":"https://github.com/tickerzhq/tock/tree/main/film/launch","label":"Read the programs"}} />
      <Source />
      <Flow />
      <Stack />
      <Design />
      <Checks />
      <Open />
    </Layout>
  );
}
