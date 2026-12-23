import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.fromInstance, [1, 42, 0]);
assert.equal(Main.fromGiven, 42);
