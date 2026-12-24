import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.equal(Main.ignoredParameter(), 2);
assert.equal(Main.lambda(), 2);
assert.equal(Main.literal(), 1);
assert.equal(Main.matched(), 2);
assert.equal(Main.recursiveGroup(), 2);
assert.equal(Main.annotatedBody(), 2);
assert.equal(Main.ignoredPeerParameter(), 2);
assert.equal(Main.unusedWildcard(), 1);
