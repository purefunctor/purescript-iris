import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.test, [42, 42]);
