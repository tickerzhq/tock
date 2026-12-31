// @generated from web/use.tock by npm run web. Edit the .tock source.
import { Layout, Code, Agent, Anywhere, Checks } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/use",
  "title": "use tock",
  "description": "Run tock in your own code, give it to your AI agent, call it from any language, or check it on every push."
});

export default function Page() {
  return (
    <Layout>
      <Code title={"In your code."} description={"An AI writes the rule. Your app runs it, and nothing in it can reach your files, your network or your keys."} />
      <Agent title={"In your agent."} description={"Claude, Cursor or anything that speaks MCP learns tock, writes a program and runs it."} />
      <Anywhere title={"From any language."} description={"One request. Change the order and send it."} />
      <Checks title={"On every push."} description={"Each error lands on its own line of the pull request."} />
    </Layout>
  );
}
