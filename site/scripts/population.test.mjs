import assert from "node:assert/strict";
import test from "node:test";
import { census, gather, talk } from "../src/lib/population.ts";

test("every mark an agent knows is counted, not only its first", () => {
  const { languages, most, speakers } = census({ knows: [[1, 2], [2], [3, 2]] });
  assert.equal(languages, 3);
  assert.equal(most, 2);
  assert.deepEqual([...speakers].sort(), [[1, 1], [2, 3], [3, 1]]);
});

test("one language is left only when nobody remembers another", () => {
  const people = gather(6, 6, 1);
  let rounds = 0;
  while (census(people).languages > 1 && rounds++ < 5000) talk(people);
  const [[mark]] = people.knows;
  assert.ok(people.knows.every(k => k.length === 1 && k[0] === mark), `after ${rounds} rounds`);
});
