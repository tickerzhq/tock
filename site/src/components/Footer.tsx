import Link from "next/link";
import ThemeToggle from "@/components/ThemeToggle";
import { GROUPS } from "@/lib/pages";

/** The foot: the whole map, open, then whose it is and what a machine should read. */
export default function Footer() {
  return (
    <footer className="foot">
      <div className="frame">
        <nav aria-label="footer" className="foot-groups">
          {GROUPS.map((g) => (
            <div key={g.label}>
              <p>{g.label}</p>
              <ul>{g.links.map(([href, label, does]) => <li key={href}>{href.startsWith("/") && !/\.\w+$/.test(href) ? <Link href={href} prefetch={false}>{label}</Link> : <a href={href}>{does ? <><small>{does}</small>{" "}</> : null}{label}</a>}</li>)}</ul>
            </div>
          ))}
        </nav>
        <div className="foot-end">
          <span>tock and Labs are part of <a href="https://tickerz.com">Tickerz</a></span>
          <span>MIT</span>
          <span>Not affiliated with TypeScript or Microsoft</span>
          <ThemeToggle className="ml-auto grid size-(--size-target) cursor-pointer place-items-center rounded-control border-0 bg-transparent p-0 text-ink" />
        </div>
      </div>
    </footer>
  );
}
