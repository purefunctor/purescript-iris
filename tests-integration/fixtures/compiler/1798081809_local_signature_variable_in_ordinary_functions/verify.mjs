import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.helper, [1, 2]);
assert.deepEqual(Main.chain, [2, 1]);
assert.equal(Main.usesConcreteVariable(3), 3);
assert.deepEqual(Main.mutuallyRecursive, [3]);
assert.equal(Main.callsSignature, 3);
assert.equal(Main.usedInSignedFunction, 2);
