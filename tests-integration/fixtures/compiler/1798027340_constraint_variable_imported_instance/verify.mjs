import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.fromInstance, [1, 2, 3]);
assert.deepEqual(Main.fromGiven, [1, 2, 3]);
