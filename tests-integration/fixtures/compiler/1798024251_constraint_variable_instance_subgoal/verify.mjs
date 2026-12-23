import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.fromInstance, 42);
assert.equal(Main.fromGiven, 42);
