import CopyButton from "@/components/CopyButton";

/** Code to take away: what file it is, a copy button, the code. */
export function Listing({ name, code }: { name: string; code: string }) {
  return (
    <figure className="m-0 min-w-0 overflow-hidden rounded-card border border-line bg-sunk">
      <figcaption className="flex min-h-11 items-center justify-between border-b border-line pl-4 font-mono text-code text-ink-2">
        <span className="min-w-0 py-2 [overflow-wrap:anywhere]">{name}</span>
        <CopyButton text={code} label={name} className="min-h-11 shrink-0 cursor-pointer border-0 bg-transparent px-4 text-small text-ink-2 hover:text-ink" />
      </figcaption>
      <pre tabIndex={0} aria-label={name} className="m-0 overflow-x-auto p-4 font-mono text-code leading-relaxed text-ink">{code.trimEnd()}</pre>
    </figure>
  );
}
