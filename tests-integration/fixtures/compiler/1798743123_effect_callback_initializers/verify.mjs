import assert from "node:assert/strict";
import { calls } from "./output/Main/foreign.js";
import { deferred } from "./output/Main/index.js";

assert.deepEqual(calls, [5]);
assert.equal(deferred(), 6);
assert.equal(deferred(), 6);
assert.deepEqual(calls, [5, "run", "run"]);
