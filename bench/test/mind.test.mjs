// The mind to mind study, counted again from its files. No model is asked.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { plain, score, tock } from "../mind/check.mjs";

const read = (f) => readFileSync(new URL(`../mind/${f}`, import.meta.url), "utf8"), data = (f) => JSON.parse(read(f));
const requests = data("requests.json"), results = data("results.json"), readme = read("README.md");
const code = (bits, made, sender = "qwen") => results.codes.find((c) => c.sender === sender && c.bits === bits && c.made === made);
const pct = (x) => `${(x * 100).toFixed(1)}%`;
const messages = plain(requests.map((r) => r.state));

test("message.tock makes the message the plain code makes", () => {
  const some = requests.filter((_, i) => i % 100 === 0);
  assert.deepEqual(tock(some.map((r) => r.state)), messages.filter((_, i) => i % 100 === 0));
});

test("the share each model got right is the one in results.json, and another request's message gives chance", () => {
  const { right, another } = score(messages, requests);
  assert.deepEqual(right, code(12, "evolved").right);
  for (const x of Object.values(another)) assert.ok(x < 0.02, String(x));
  assert.ok(readme.includes(`for ${Math.round(right.granite * 1500)} of 1,500 requests`));
});

test("no size gets more right than its number of messages allows", () => {
  const each = new Map();
  for (const r of requests) each.set(r.topic, (each.get(r.topic) ?? 0) + 1);
  assert.deepEqual([each.size, ...new Set(each.values())], [150, 10]);
  for (const c of results.codes) for (const x of [...Object.values(c.right), c.looked_up_with_the_answers]) assert.ok(x <= Math.min(1, 2 ** c.bits / 150), `${c.bits} bits, ${c.made}`);
});

test("the README's tables are the results", () => {
  const T = results.without_a_message, main = code(12, "evolved");
  for (const [row, x] of [["nothing about the request", T["its usual state"]], ["12 bits made for another request", main.right_with_another_requests_message], ["one word Qwen writes", T["one word from qwen"]], ["three words Qwen writes", T["three words from qwen"]], ["**12 bits from Qwen's state**", main.right], ["the request itself", T["reads the request"]]])
    assert.ok(readme.split("\n").some((l) => l.startsWith(`| ${row} |`) && l.includes(pct(x.granite))), row);
  for (const bits of [4, 6, 8, 10, 12]) {
    const all = ["evolved", "nearest of 2^k averages"].flatMap((made) => Object.values(code(bits, made).right).map(pct));
    assert.ok(readme.includes(`| ${bits} | ${all.join(" | ")} |`), `${bits}: ${all.join(" | ")}`);
  }
  assert.ok(readme.includes(`gave ${pct(code(12, "changed without the check").right.granite)}`));
  assert.ok(readme.includes(`the bits give Granite ${pct(results.by_requests_learned_from.granite["1000"][0])}`));
  const own = T["reads the request"];
  assert.ok(readme.includes(`SmolLM3, whose states the search did use, gets ${pct(main.right.smol)} from the same bits and ${pct(own.smol)} from the request. Qwen gets ${pct(main.right.qwen)} from its own bits and ${pct(own.qwen)} from the request.`));
  const four = results.codes.filter((c) => c.bits === 4).flatMap((c) => Object.values(c.right));
  assert.ok(readme.includes(`the best was ${pct(Math.max(...four))}`) && readme.includes(`at most ${pct(16 / 150)}`));
  assert.ok(readme.includes(`${Math.round(main.looked_up_with_the_answers * 100)}% of the time`));
  for (const n of ["one word", "three words"]) assert.ok(readme.includes(`about ${Math.round(results.bytes_of_text[n] * 8)} bits`), n);
});
