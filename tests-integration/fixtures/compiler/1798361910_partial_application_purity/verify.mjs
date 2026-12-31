import assert from "node:assert/strict";
import { calls } from "./output/Library/foreign.js";
import { partial, foreignPartial, strict, sharedPair } from "./output/Main/index.js";

assert.deepEqual(calls, [7, 9, 11, 11, 13, 19]);
assert.deepEqual(partial(6), [3, 6]);
assert.deepEqual(foreignPartial(6), [4, 5, 6]);
assert.deepEqual(strict(6), [7, 8, 6]);
assert.equal(sharedPair.a, sharedPair.b);
assert.deepEqual(sharedPair.a(6), [17, 6]);
assert.deepEqual(calls, [7, 9, 11, 11, 13, 19]);
