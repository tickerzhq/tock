import type { NextConfig } from "next";
import library from "./src/generated/library.json" with { type: "json" };
import web from "./src/generated/web.json" with { type: "json" };
import { MOVED } from "./src/lib/tour-moved.mjs";

// Pages with a Markdown twin, as on tickerz.com and Labs: the same path with Accept: text/markdown gets
// /md/<path>. beforeFiles, because static pages are served before ordinary rewrites are tried.
const twins = [...web.pages.filter((p) => "title" in p), ...library].map(({ path }) => [path, path === "/" ? "/md" : "/md" + path]);
const markdown = [{ type: "header" as const, key: "accept", value: "(.*)text/markdown(.*)" }];

const config: NextConfig = {
  reactStrictMode: true,
  poweredByHeader: false,
  // The language was called typeshi until December 2026. Its old address forwards for good, path and query kept.
  // Lessons took plain names the same month; an old lesson address goes to the lesson that teaches it now.
  async redirects() {
    return [...Object.entries(MOVED).flatMap(([from, to]) => ["/tour/", "/md/tour/"].map(base => ({ source: base + from, destination: base + to, permanent: true }))),
      // The scoreboard became the benchmarks, and the home's translator moved to First contact.
      { source: "/scoreboard", destination: "/benchmarks", permanent: true },
      { source: "/md/scoreboard", destination: "/md/benchmarks", permanent: true },
      { source: "/", has: [{ type: "query" as const, key: "signals" }], destination: "/world#findings", permanent: false },
      { source: "/:path*", has: [{ type: "host" as const, value: "typeshi\\.tickerz\\.com" }], destination: "https://tock.tickerz.com/:path*", permanent: true }];
  },
  async rewrites() {
    return { beforeFiles: twins.map(([source, destination]) => ({ source, destination, has: markdown })), afterFiles: [],
      // Published under this name until Dec 29 2026. The bytes, and the hash of the rule, are the same.
      fallback: [{ source: "/recount/:rule(perm|strpa).shi", destination: "/recount/:rule.tock" }] };
  },
  async headers() {
    return [
      ...twins.map(([source]) => ({ source, headers: [{ key: "Vary", value: "Accept" }] })),
      {
        source: "/.well-known/api-catalog",
        headers: [
          { key: "Content-Type", value: "application/linkset+json; charset=utf-8" },
          { key: "Access-Control-Allow-Origin", value: "*" },
        ],
      },
      ...["/openapi.json", "/lab/:path*.json"].map(source => ({
        source, headers: [{ key: "Access-Control-Allow-Origin", value: "*" }],
      })),
      {
        // The package people install (scripts/package.mjs). A version never changes what it holds, so it is kept for good.
        source: "/js/:file",
        headers: [
          { key: "Access-Control-Allow-Origin", value: "*" },
          { key: "Cache-Control", value: "public, max-age=31536000, immutable" },
        ],
      },
      {
        // The films of /built, /film/<name>?v=<content hash> (src/generated/films.json, written by scripts/films.mjs).
        source: "/film/:file",
        has: [{ type: "query", key: "v" }],
        headers: [{ key: "Cache-Control", value: "public, max-age=31536000, immutable" }],
      },
      {
        // The proof on /proofs and its checker, named by their content (src/generated/proof.json, written by scripts/proof.mjs).
        source: "/proof/:file",
        has: [{ type: "query", key: "v" }],
        headers: [{ key: "Cache-Control", value: "public, max-age=31536000, immutable" }],
      },
      {
        // The talking mark, /voice.wasm?v=<content hash> (src/generated/voice.json, written by scripts/voice.mjs).
        source: "/voice.wasm",
        has: [{ type: "query", key: "v" }],
        headers: [
          { key: "Content-Type", value: "application/wasm" },
          { key: "Cache-Control", value: "public, max-age=31536000, immutable" },
        ],
      },
      {
        // The site loads the compiler as /tock.wasm?v=<content hash> (src/generated/wasm.ts, written by
        // scripts/sync.mjs). A new build is a new URL, so that one is cached for good.
        source: "/tock.wasm",
        has: [{ type: "query", key: "v" }],
        headers: [
          { key: "Content-Type", value: "application/wasm" },
          { key: "Cache-Control", value: "public, max-age=31536000, immutable" },
        ],
      },
      {
        // Without the hash, always check: an old copy kept for an hour ran the previous compiler after a deploy.
        source: "/tock.wasm",
        missing: [{ type: "query", key: "v" }],
        headers: [
          { key: "Content-Type", value: "application/wasm" },
          { key: "Cache-Control", value: "public, max-age=0, must-revalidate" },
        ],
      },
    ];
  },
};

export default config;
