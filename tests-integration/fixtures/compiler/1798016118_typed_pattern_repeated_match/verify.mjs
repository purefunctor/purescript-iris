import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.results, Array(3).fill("[1]empty"));
