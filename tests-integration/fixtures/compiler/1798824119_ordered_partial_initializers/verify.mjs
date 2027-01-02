import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { calls } from "./output/Library/foreign.js";
import { eagerLength, inertLength, lookup, partial } from "./output/Main/index.js";

deepStrictEqual(calls, [20, 30, 40, 50]);
strictEqual(inertLength, 2);
strictEqual(eagerLength, 2);
strictEqual(partial(2)(9), -6);
strictEqual(lookup(1), 21);
deepStrictEqual(calls, [20, 30, 40, 50]);
