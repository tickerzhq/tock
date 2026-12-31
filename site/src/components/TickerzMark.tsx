const OUTLINE = ["M 160 320 H 580 A 50 50 0 0 1 630 370 V 830 A 50 50 0 0 1 530 830 V 420 H 160 A 50 50 0 0 1 160 320 Z", "M 726.675 805.041 L 991.675 345.041 A 50 50 0 0 1 1078.325 394.959 L 813.325 854.959 A 50 50 0 0 1 726.675 805.041 Z"];
const LINES = [328.333, 361.666, 395, 428.333, 461.666, 495, 528.333, 561.667, 595, 628.333, 661.667, 695, 728.333, 761.667, 795, 828.333, 861.667];

/** Tickerz's mark as tickerz.com and Labs (labs/app/Plate.tsx) draw it. `id` names its clip, one for each place it is drawn. */
export default function TickerzMark({ id, className = "h-6 w-auto" }: { id: string; className?: string }) {
  return (
    <svg aria-hidden="true" viewBox="12.5 222.5 1170 755" className={`${className} shrink-0`}>
      <defs><clipPath id={id}>{OUTLINE.map((d) => <path key={d} d={d} />)}</clipPath></defs>
      <g clipPath={`url(#${id})`} fill="currentColor">{LINES.map((y) => <rect key={y} x="100" y={y} width="995" height="16.667" />)}</g>
    </svg>
  );
}
