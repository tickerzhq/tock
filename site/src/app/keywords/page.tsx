// @generated from web/reading.tock by npm run web. Edit the .tock source.
import { Layout, Words, How } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/keywords",
  "title": "keywords",
  "description": "Every word of tock, and the Rust or Anchor it becomes. Plus how the compiler works."
});

export default function Page() {
  return (
    <Layout>
      <Words />
      <How />
    </Layout>
  );
}
