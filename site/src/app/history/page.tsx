// @generated from web/reading.tock by npm run web. Edit the .tock source.
import { Layout, Intro, Compiler, Cases, Checks, Tour } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/history",
  "title": "history",
  "description": "Where tock started: a Solana language in crypto slang whose compiler refused the bugs behind 11 real exploits. The slang is gone, and one command rewrites an old program in the words of today."
});

export default function Page() {
  return (
    <Layout>
      <Intro title={"It started with money."} description={"The first version was a Solana language in crypto slang, called typeshi. One command rewrites its programs in the words of today."} />
      <Compiler title={"Playground"} href={"/play"} description={"Compile tock to Anchor Rust in your browser."} more={{"href":"/keywords","label":"See the keywords"}} />
      <Cases title={"Exploits"} href={"/exploits"} description={"The compiler rejects all 11 examples based on real incidents."} more={{"href":"/benchmarks","label":"See the benchmarks"}} />
      <Checks title={"The checks"} href={"https://github.com/tickerzhq/tock/tree/main/docs/checks"} />
      <Tour title={"Tour"} href={"/tour"} />
    </Layout>
  );
}
