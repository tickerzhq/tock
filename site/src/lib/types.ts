export type Diag = {
  severity: "error" | "warning";
  message: string;
  label: string;
  /** 1-based. 0 means no location. */
  line: number;
  /** 0-based, in characters. */
  column: number;
  width: number;
  /** The check that refused it (`SHI006`), or null. `tock explain <code>` prints its page. */
  code: string | null;
  /** rustc-style, exactly what the CLI prints (without color). */
  rendered: string;
};

export type CompileResult = {
  ok: boolean;
  rust: string;
  program: string | null;
  fns: [string, number][];
  diags: Diag[];
  /** Wall time inside the compiler, in milliseconds. */
  ms: number;
};

export type LeanReplayRequest = { src: string; csv: string; since: string; today: string };

export type RuleResult = { ok: true; hash: string } | { ok: false; diags: Diag[] };

export type LeanReplayResult =
  | { ok: true; ticker: string; proof: string; readings: { period: string; value: string }[]; rule_hash: string; code_hash: string; source_hash: string }
  | { ok: false; error: string; diags: Diag[] };

export type Example = {
  id: string;
  title: string;
  blurb: string;
  path: string;
  source: string;
  ok: boolean;
  rustLines: number;
  diags: Pick<Diag, "severity" | "message" | "label" | "rendered">[];
};

/** A real exploit rewritten in tock (docs/exploits), and what the compiler says about it. */
/** A hack's program and its repair, without their headers. `says` is what the compiler prints for the hack, `bad` the line it points to, `good` the lines the repair adds. */
export type Repair = { change: string; says: string; broken: string; bad: number[]; fixed: string; good: number[] };

export type Exploit = {
  id: string;
  name: string;
  /** "on Base, in Solidity; ..." when the original wasn't a Solana program. */
  note: string | null;
  date: string;
  lost: string;
  check: string;
  checkTitle: string;
  source: string;
  what: string;
  program: string;
  rendered: string;
  repair: Repair;
  /** Millions of dollars lost, read from `lost`; 0 when it was counted in SOL. */
  usdM: number;
  /** The loss as the ledger shows it: `$320M`, `$230K`, `1,027 SOL`. */
  amount: string;
  /** The program, compressed, for a /play#code= link. */
  tryCode: string;
};

/** tock's own words, for the editor: from the VS Code grammar, and `WORDS` in src/dialect.rs. */
export type EditorWords = {
  macros: string[];
  attributes: string[];
  accounts: string[];
  /** Every word and where it is a keyword. Anywhere else it is an ordinary name. */
  places: [string, WordPlace][];
};

export type WordPlace = "Block" | "BareBlock" | "Alias" | "Fn" | "Macro" | "Attr";

/** `plain()` from the browser compiler. */
export type PlainResult = { ok: true; plain: string } | { ok: false; error: string };
