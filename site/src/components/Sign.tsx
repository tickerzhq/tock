import drawing from "@/generated/mark.json";

export type Cut = keyof typeof drawing.cuts;

/** Tock's mark, or the cut of one kind of value, as brand/mark.tock draws it: a disk cut into a piece and its socket. */
export default function Sign({ cut = "mark", className = "size-6" }: { cut?: Cut; className?: string }) {
  const { piece, socket } = drawing.cuts[cut];
  return (
    <svg aria-hidden="true" viewBox={`0 0 ${drawing.side} ${drawing.side}`} className={`sign ${className} shrink-0`}>
      <path className="sign-piece" d={piece} fill="var(--mark-piece)" />
      <path d={socket} fill="var(--mark-socket)" />
    </svg>
  );
}
