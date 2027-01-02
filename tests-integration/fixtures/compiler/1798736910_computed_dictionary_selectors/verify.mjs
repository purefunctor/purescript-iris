import assert from "node:assert/strict";
import { calls } from "./output/Library/foreign.js";
import { describe, same, order, shared } from "./output/Main/index.js";

const week = { mon: 1, tue: 2, wed: 3, thu: 4, fri: 5, sat: 6, sun: 7 };
const next = { ...week, wed: 8 };
assert.deepEqual(calls, [7]);
assert.equal(same(week)(next), false);
assert.equal(same(week)(week), true);
assert.equal(order(week)(next), "LT");
assert.equal(order(next)(week), "GT");
assert.equal(describe(week), "{ fri: 5, mon: 1, sat: 6, sun: 7, thu: 4, tue: 2, wed: 3 }");
assert.equal(shared.describe(next), describe(next));
if (!process.argv.includes("--unoptimized")) {
  assert.equal(shared.describe, describe);
}
