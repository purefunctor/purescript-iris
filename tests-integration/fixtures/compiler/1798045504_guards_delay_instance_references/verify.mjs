import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.walked, [1, 2, 3]);
