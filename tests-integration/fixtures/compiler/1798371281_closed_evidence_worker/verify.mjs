import assert from "node:assert/strict";
import { direct, escaped, partial } from "./output/Main/index.js";

assert.deepEqual(direct(2)(7), [2, 7]);
const first = partial(3);
const second = partial(4);
assert.deepEqual(first(8), [3, 8]);
assert.deepEqual(second(9), [4, 9]);
assert.deepEqual(first(5), [3, 5]);
assert.deepEqual(escaped(1)(6), [1, 6]);
