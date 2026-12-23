import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.letPattern, "1true");
assert.equal(Main.casePattern, "1true");
assert.equal(Main.guardPattern, "1true");
