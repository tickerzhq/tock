// @generated from web/reading.shi by npm run web. Edit the .shi source.
import { Layout, Refused, Says, Codes } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/opinions",
  "title": "opinions",
  "description": "The checks tock runs on every program: what each one refuses, the program it stops, and the six error codes that never change."
});

export default function Page() {
  return (
    <Layout>
      <Refused />
      <Says />
      <Codes />
    </Layout>
  );
}
