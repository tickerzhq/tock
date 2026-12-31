import Link from "next/link";
import { day, type Entry } from "@/lib/library";

/** Write-ups as rows: the day, the question, the answer. */
export function Studies({ list }: { list: Entry[] }) {
  return (
    <ul className="rows">
      {list.map((e) => (
        <li key={e.path}>
          <Link href={e.path}>
            {e.date ? <time dateTime={e.date}>{day(e.date)}</time> : <span className="code">{e.slug}</span>}
            <strong>{e.title}</strong>
            <span>{e.summary}</span>
          </Link>
        </li>
      ))}
    </ul>
  );
}
