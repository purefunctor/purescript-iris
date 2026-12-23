import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.synonym, "12");
assert.equal(Main.literal, "12");
assert.deepEqual(Main.parameterised, [1]);
