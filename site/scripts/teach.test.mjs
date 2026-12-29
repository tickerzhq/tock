import assert from "node:assert/strict";
import test from "node:test";
import { EXAMPLES, meet, ROUND, THING, wrong } from "../src/lib/teach.ts";

const count = (xs) => xs.filter(Boolean).length;

test("the round the page opens on: a stranger understands 0 of 64, and all 64 after four examples", () => {
  const round = meet(ROUND);
  assert.deepEqual(round.understood.map(count), [0, 0, 0, 6, 64]);
  assert.equal(round.partner(round.say(THING)), THING);
  assert.ok(wrong(round.stranger[0](round.say(THING)), THING) > 0);
  assert.equal(round.stranger[EXAMPLES](round.say(THING)), THING);
});

test("the rounds after it: strangers start near nothing and end near everything", () => {
  for (let seed = ROUND + 1; seed <= ROUND + 40; seed++) {
    const [first, , , , last] = meet(seed).understood.map(count);
    assert.ok(first <= 6 && last >= 48, `round ${seed}: ${first} and then ${last} of 64`);
  }
});
