import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const pair = "[1](Tuple [] 2)";
const nested = "(Tuple [] 2)(Tuple [] 2)";
assert.deepEqual(Main.results, ["none", "[][]", pair, pair, "[][]", nested]);
