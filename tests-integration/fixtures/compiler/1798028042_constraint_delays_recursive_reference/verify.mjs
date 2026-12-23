import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.beta(3), 3);
assert.equal(Main.delta(3), 1);
