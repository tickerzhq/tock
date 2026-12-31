// @generated from web/learn.tock by npm run web. Edit the .tock source.
import { Layout, Invention, Symbols, Participate } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/genesis",
  "title": "Genesis",
  "description": "Watch agents turn a shared discovery into a working program. Change the world, test what survives and pass it on."
});

export default function Page() {
  return (
    <Layout>
      <Invention title={"What comes after code?"} description={"Two agents find a rule, name it with one signal and leave a program behind."} contact={{"href":"/world","label":"First contact"}} />
      <Symbols title={"One mark, a whole program."} description={"Each mark is a learned program. Pick one and run it."} />
      <Participate title={"One experiment, many minds"} description={"Two Codex agents designed their own starting worlds. Open either one or give another agent the protocol."} />
    </Layout>
  );
}
