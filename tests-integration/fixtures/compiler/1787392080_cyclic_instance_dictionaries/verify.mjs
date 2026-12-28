import assert from "node:assert/strict";
import { Box, initialized, result, seed, seedBox, step, stepBox } from "./output/Main/index.js";

assert.equal(result, 42);
assert.equal(stepBox.Seed0(), seedBox);
assert.deepEqual(seed(seedBox), Box(7));
assert.equal(step(stepBox)(Box(0)), seed(seedBox));
assert.equal(initialized, 19);
