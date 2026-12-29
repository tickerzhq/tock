// Lessons that changed their address in December 2026, when the lessons took plain names. next.config.ts
// redirects the old address for good; TourLesson keeps a reader's progress. The last two lessons teach
// something else now, so their old addresses go to them and their old progress is not kept.

/** @type {Record<string, string>} */
export const MOVED = {
  gm: "program-id",
  frame: "account",
  "cap-table": "accounts",
  "number-go-up": "instruction",
  "ape-fn": "entry",
  deadass: "constants",
  "rent-free": "init",
  "mark-to-market": "get-and-set",
  "golden-parachute": "close",
  graduate: "resize",
  "on-god": "immutable",
  "bull-bear": "if-else",
  cope: "errors",
  rekt: "fail",
  "frens-only": "allowlist",
  wen: "time",
  "few-understand": "internal",
  seethe: "or-fail",
  "not-financial-advice": "moves-money",
  bags: "lamports",
  "printer-go-brrr": "mint",
  "alpha-leak": "events",
  "trust-the-dev": "owners",
  "banned-moves": "units",
};

/** Lessons with a new subject: finishing the old one is not finishing this one. */
export const NEW_SUBJECT = ["owners", "units"];
