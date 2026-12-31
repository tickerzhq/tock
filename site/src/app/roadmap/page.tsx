// @generated from web/reading.tock by npm run web. Edit the .tock source.
import { Layout, Horizons, Vision } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/roadmap",
  "title": "roadmap",
  "description": "What tock does today, what it is building next, the targets measured in public, and clearly labeled projections from five to forty years out."
});

export default function Page() {
  return (
    <Layout>
      <Horizons />
      <Vision />
    </Layout>
  );
}
