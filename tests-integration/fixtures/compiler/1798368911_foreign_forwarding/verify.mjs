import assert from "node:assert/strict";
import { calls } from "./output/Library/foreign.js";
import { direct, member, partial } from "./output/Main/index.js";

function subtract(x, y) {
  assert.equal(this, undefined);
  return x - y;
}

assert.equal(direct(subtract)(9)(4), 5);
const record = { get op() { calls.push("op"); return subtract; } };
assert.equal(member(record)(2)(7), -5);
const sub = partial(subtract)(13);
assert.deepEqual(calls, [9, 4, "op", 2, 7, 13]);
assert.equal(sub(5), 8);
assert.equal(sub(10), 3);
assert.deepEqual(calls, [9, 4, "op", 2, 7, 13]);
