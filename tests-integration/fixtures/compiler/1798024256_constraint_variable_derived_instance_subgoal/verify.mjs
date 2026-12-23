import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.fromDerived, true);
assert.equal(Main.fromSuperclass, true);
assert.equal(Main.fromNewtype, true);
