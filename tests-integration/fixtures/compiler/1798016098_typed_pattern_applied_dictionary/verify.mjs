import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.letPattern, "1");
assert.equal(Main.casePattern, "1");
assert.equal(Main.guardPattern, "1");
assert.equal(Main.laterBranch(1), "1");
assert.equal(Main.namedPattern, "1");
