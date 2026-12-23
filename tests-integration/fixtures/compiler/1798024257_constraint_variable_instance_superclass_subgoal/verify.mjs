import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.test, 42);
assert.equal(Main.belowInt(Main.valueInt).below("Dict")(1), 1);
