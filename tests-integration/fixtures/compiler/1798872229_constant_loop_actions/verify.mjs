import { strictEqual, throws } from "node:assert/strict";
import { each, range } from "./output/Main/index.js";

const ref = { value: 0 };
let calls = 0;
const run = range(ref)(() => ++calls);
strictEqual(calls, 1);
run();
run();
strictEqual(ref.value, 6);
strictEqual(calls, 1);

const elements = [1, 2, 3];
Object.defineProperty(elements, 1, { get() { throw new Error("element"); } });
const visit = each(ref)(elements);
throws(visit, /element/);
strictEqual(ref.value, 7);
