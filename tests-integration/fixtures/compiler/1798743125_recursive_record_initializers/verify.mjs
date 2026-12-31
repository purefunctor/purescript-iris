import assert from "node:assert/strict";
import { counter } from "./output/Library/index.js";

const loop = counter(4);
assert.equal(loop.step(loop.start), 4);
await assert.rejects(import("./output/Main/index.js"), /loop was needed before it finished initializing/);
