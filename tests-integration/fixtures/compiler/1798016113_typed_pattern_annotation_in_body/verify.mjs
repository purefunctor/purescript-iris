import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.equations, ["zero", "nothing"]);
assert.equal(Main.branch(0), "zero");
assert.equal(Main.branch(1), "empty");
assert.deepEqual(Main.siblings, Array(5).fill("Nothing"));
