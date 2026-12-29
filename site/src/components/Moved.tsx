"use client";

import { useEffect } from "react";

/** Sections that left this page. An old address with one of their names goes to where they are now, its query and its data kept. */
export default function Moved({ to }: { to: Record<string, string> }) {
  useEffect(() => {
    const go = () => {
      const [name, data] = location.hash.slice(1).split(/=(.*)/s);
      if (!Object.hasOwn(to, name)) return;
      const [path, hash] = to[name].split("#");
      location.replace(path + location.search + (hash ? `#${hash}${data === undefined ? "" : "=" + data}` : ""));
    };
    go();
    addEventListener("hashchange", go);
    return () => removeEventListener("hashchange", go);
  }, [to]);
  return null;
}
