import assert from "node:assert/strict";
import { calls } from "./output/Main/foreign.js";
import { adjust } from "./output/Main/index.js";

assert.deepEqual(calls, [7, 11]);
assert.deepEqual(adjust({ tag: "Tuple", _1: 4, _2: 9 }), { tag: "Tuple", _1: 5, _2: 7 });
