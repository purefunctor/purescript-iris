import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.result, "ok");
assert.equal(Main.polymorphicValue, 1);
