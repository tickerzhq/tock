// @generated from web/learn.tock by npm run web. Edit the .tock source.
import { Layout, Heading, Lessons } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/tour",
  "title": "tour",
  "description": "Learn tock in 25 short lessons, each checked by the real compiler in your browser."
});

export default function Page() {
  return (
    <Layout>
      <Heading title={"Learn by breaking it."} description={"25 small lessons. The compiler checks as you type."} />
      <Lessons />
    </Layout>
  );
}
