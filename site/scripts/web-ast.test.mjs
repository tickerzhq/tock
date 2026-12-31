import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { readShi } from "./web-ast.mjs";

const read = (src) => readShi(src, "home.tock");

test("web: the real compiler preserves declaration order, nested blocks and string literals", () => {
  const source = String.raw`
    // Strings can contain punctuation, comments and the declaration keyword.
    pub const HOME: Page = Page::new("/", 100, "title", "description", &[
      Block::Hero("pub const \"hello\"\n東京 // ;) \\"),
      Block::Tour,
      Block::Grid(&[Idea::new("a", "b"), Idea::new("c", "d")]),
    ]);
    /* Empty lists and zero are values. */
    pub const NAV: Nav = Nav::new(Links::new(0, &[]));
  `;
  assert.deepEqual(read(source), [
    {
      name: "HOME", type: "Page",
      value: { call: "Page::new", args: ["/", 100, "title", "description", [
        { call: "Block::Hero", args: ['pub const "hello"\n東京 // ;) \\'] },
        { call: "Block::Tour", args: [] },
        { call: "Block::Grid", args: [[{ call: "Idea::new", args: ["a", "b"] }, { call: "Idea::new", args: ["c", "d"] }]] },
      ]] },
    },
    { name: "NAV", type: "Nav", value: { call: "Nav::new", args: [{ call: "Links::new", args: [0, []] }] } },
  ]);
});

test("web: tock diagnostics retain the source filename and location", () => {
  assert.throws(() => read("\npub const HOME: Page = Page::new(add!());"), /add!`[\s\S]*home\.tock:2:/);
  assert.throws(() => read("pub const HOME: Page = ;"), /home\.tock: tock rejected/);
});

test("web: refuse duplicate declarations, extra code and rules erased by the compiler", () => {
  const page = "pub const HOME: Page = Block::Tour;";
  assert.throws(() => read(page + page), /duplicate declaration HOME/);
  const rule = readFileSync(new URL("../fixtures/lean/perm.tock", import.meta.url), "utf8");
  for (const extra of [rule, "fn run() {}", "const OTHER: Page = Block::Tour;", "use anchor_lang::prelude::*;"])
    assert.throws(() => read(page + "\n" + extra), /home\.tock/, extra);
  assert.throws(() => read("// no page"), /expected only pub const/);
  assert.throws(() => read("pub const HOME: Page<T> = Block::Tour;"), /expected pub const/);
});

test("web: only literal data and scoped constructors are valid, including inside arrays", () => {
  for (const expr of [
    "unknown", "run()", "Block::Tour.render()", "include_str!(\"data\")", "1 + 2",
    "-1", "1.5", "9007199254740992", "2u64", "true", "[0]", "&mut [0]", "&[0; 2]",
    "r#\"raw\"#", '"\\x20"', "{ Block::Tour }",
  ]) {
    assert.throws(() => read(`pub const HOME: Page = Page::new(&[Block::Hero(${expr})]);`), /home\.tock/, expr);
  }
});
