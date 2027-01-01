import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { destructured, guarded, plain } from "./output/Main/index.js";

strictEqual(plain(7), 7);
const seen = [];
const stop = guarded(i => {
  seen.push(i);
  return i === 3;
});
strictEqual(stop(2), 2);
strictEqual(stop(7), 3);
deepStrictEqual(seen, [0, 1, 0, 1, 2, 3]);

const steps = [];
strictEqual(destructured(i => {
  steps.push(i);
  return i + 2;
})(5), 3);
deepStrictEqual(steps, [0, 2, 4, 6]);

throws(() => plain(100000), RangeError);
throws(() => guarded(() => false)(100000), RangeError);
throws(() => destructured(i => i + 1)(100000), RangeError);
