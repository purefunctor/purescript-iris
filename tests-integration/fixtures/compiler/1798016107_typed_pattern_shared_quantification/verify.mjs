import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.emptyArray, []);
assert.equal(Main.wildcard(0), 1);
assert.equal(Main.wildcard(1), 2);
assert.equal(Main.fallback(0), "1");
assert.equal(Main.fallback(1), "fallback");
assert.deepEqual(Main.equations, [1, 2]);
assert.deepEqual(Main.letPattern, []);
assert.deepEqual(Main.namedEquations, [1, 2]);
assert.deepEqual(Main.laterColumns, [1, 2]);
assert.deepEqual(Main.polymorphicSiblings, [[], []]);
