// Pages with a Markdown twin: the same path with Accept: text/markdown gets /md/<path>.
// beforeFiles, because static pages are served before ordinary rewrites are tried.
const twins = [["/", "/md"], ["/methods", "/md/methods"], ["/inheritance", "/md/inheritance"], ["/quant", "/md/quant"], ["/distance", "/md/distance"]];
const markdown = [{type: "header", key: "accept", value: "(.*)text/markdown(.*)"}];
// Labs' pages are the Research section of tock.tickerz.com (Dec 29 2026). A reader goes there. A program that asks for Markdown,
// and every address under /api, every data file, results.md and llms.txt, stays here. Temporary, so one line brings the pages back.
const TOCK = "https://tock.tickerz.com";
const moved = [["/", "/research"], ["/methods", "/research/labs-methods"], ["/inheritance", "/research/inheritance"], ["/quant", "/research/quant"], ["/distance", "/research/distance"]];
export default {
  poweredByHeader: false,
  devIndicators: false,
  async redirects() {
    if (process.env.LABS_PAGES) return []; // the pages themselves, for their tests
    return moved.map(([source, path]) => ({source, destination: TOCK + path, permanent: false, missing: markdown}));
  },
  async rewrites() {
    return {beforeFiles: twins.map(([source, destination]) => ({source, destination, has: markdown}))};
  },
  async headers() {
    return [
      {source:"/:path*",headers:[
        {key:"X-Content-Type-Options",value:"nosniff"},
        {key:"Referrer-Policy",value:"strict-origin-when-cross-origin"},
        {key:"Access-Control-Allow-Origin",value:"*"}
      ]},
      ...twins.map(([source]) => ({source, headers: [{key: "Vary", value: "Accept"}]})),
    ];
  }
};
