import {Bar,Chapters,End,Plate} from "../Plate";
import {blocks,description,title as heading} from "../content/distance";
const title = heading + " · Tickerz Labs";
export const metadata = {title, description, alternates: {canonical: "/distance", types: {"text/markdown": "/md/distance"}}, openGraph: {title, description, url: "/distance", type: "website", siteName: "Tickerz Labs"}, twitter: {card: "summary_large_image", title, description}};
export default function Distance() {
  return <><Bar/><main id="main">
    <Plate page="/distance" go="#read" label="See every code">{description}</Plate>
    <div id="read"><Chapters blocks={blocks}/></div>
  </main><End from="/distance"/></>;
}
