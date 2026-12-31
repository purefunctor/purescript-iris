import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { capture } from "./output/Main/index.js";

const calls = [];
const action = capture(n => {
  calls.push(n);
  return n + 2;
})(5);

deepStrictEqual(calls, [5, 7]);
strictEqual(action(), 5);
deepStrictEqual(calls, [5, 7]);

throws(() => capture(() => { throw new Error("strict"); })(5), /strict/);
