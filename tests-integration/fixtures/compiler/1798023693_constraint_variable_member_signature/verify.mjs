import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.test, 7);
assert.equal(Main.testRun, 4);
