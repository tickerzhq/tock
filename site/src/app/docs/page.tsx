// @generated from web/reading.tock by npm run web. Edit the .tock source.
import { Layout, Start, Guides, Language, Codes } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/docs",
  "title": "docs",
  "description": "Install tock, write a first program, look up a word or a check, and set it up for your AI."
});

export default function Page() {
  return (
    <Layout>
      <Start title={"Start here."} description={"Install it, or give it to your AI. Then take the tour or write in the playground."} install={"cargo install --git https://github.com/tickerzhq/tock"} skill={"npx skills add tickerzhq/tock"} links={[{"href":"/docs/start","label":"Get started"},{"href":"/tour","label":"Take the tour"},{"href":"/play","label":"Open the playground"}]} />
      <Guides title={"Guides and reference."} description={"Made from the files in the repository at every build."} />
      <Language title={"One program, three languages."} description={"English, code or JSON. Edit one and the other two follow."} trial={{"href":"/research#evolution","label":"Syntax pilot results"}} />
      <Codes title={"What the compiler checks."} description={"Each check has a page: the bug, the program it stops and the fix."} links={[{"href":"/exploits","label":"The hacks it refuses"},{"href":"/opinions","label":"Its opinions"},{"href":"/keywords","label":"Every word"}]} />
    </Layout>
  );
}
