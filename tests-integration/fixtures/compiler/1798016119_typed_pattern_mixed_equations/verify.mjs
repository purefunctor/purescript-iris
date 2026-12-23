import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

assert.deepEqual(Main.results, ["[1]", '[1]["text"]', "[1]", '[1]["text"]']);
