import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { calls } from "./output/Library/foreign.js";
import { weighted } from "./output/Main/index.js";

const run = weighted(3)(7);
deepStrictEqual(calls, [7]);
strictEqual(run(0), 7);
strictEqual(run(4), 37);
strictEqual(run(100000), 15000150007 | 0);
throws(() => weighted(2)(-1), /negative seed/);
deepStrictEqual(calls, [7, -1]);
