import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { calls } from "./output/Library/foreign.js";
import { lookup, partial } from "./output/Main/index.js";

deepStrictEqual(calls, [20, 30]);
strictEqual(partial(2)(9), -6);
strictEqual(lookup(1), 21);
deepStrictEqual(calls, [20, 30]);
