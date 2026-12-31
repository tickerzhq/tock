import Link from "next/link";
import ThemeToggle from "@/components/ThemeToggle";
import { GROUPS } from "@/lib/pages";

/** The foot: the whole map, open, then who made it and what a machine should read. */
export default function Footer() {
  return (
    <footer className="foot">
      <div className="frame">
        <nav aria-label="footer" className="foot-groups">
          {GROUPS.map((g) => (
            <div key={g.label}>
              <p>{g.label}</p>
              <ul>{g.links.map(([href, label]) => <li key={href}>{href.startsWith("/") && !/\.\w+$/.test(href) ? <Link href={href} prefetch={false}>{label}</Link> : <a href={href}>{label}</a>}</li>)}</ul>
            </div>
          ))}
        </nav>
        <div className="foot-end">
          <span>tock, a <a href="https://tickerz.com">Tickerz</a> project</span>
          <span>MIT</span>
          <span>Not affiliated with TypeScript or Microsoft</span>
          <ThemeToggle className="ml-auto grid size-(--size-target) cursor-pointer place-items-center rounded-control border-0 bg-transparent p-0 text-ink" />
        </div>
      </div>
    </footer>
  );
}
