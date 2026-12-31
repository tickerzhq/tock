import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { last } from "../../film/launch/program.mjs";
import { hash, STILLS } from "./films.mjs";

const site = join(import.meta.dirname, "..");

test("the films /built plays are the ones on record, as long as their programs, and small", () => {
  const record = JSON.parse(readFileSync(join(site, "src/generated/films.json"), "utf8"));
  assert.deepEqual(Object.keys(record), Object.keys(STILLS));
  for (const [id, it] of Object.entries(record)) {
    const film = join(site, "public/film", `${id}.mp4`);
    assert.equal(hash(film), it.film);
    assert.equal(hash(join(site, "public/film", `${id}.webp`)), it.still);
    assert.equal(it.seconds, Math.round(last(id) / 1000));
    assert.ok(statSync(film).size < 5 * 1024 * 1024, `${id} is over 5 MB`);
  }
});
