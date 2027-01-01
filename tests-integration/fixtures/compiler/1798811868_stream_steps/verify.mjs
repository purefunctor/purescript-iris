import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { consecutive, destructured, guarded, plain } from "./output/Main/index.js";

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

strictEqual(plain(100000), 100000);
strictEqual(guarded(() => false)(100000), 100000);
strictEqual(destructured(i => i + 1)(100000), 100000);

const tested = [];
const until = consecutive(i => {
  tested.push(i);
  return i !== 2;
});
strictEqual(until(1), 1);
strictEqual(until(5), 2);
deepStrictEqual(tested, [0, 0, 1, 2]);
strictEqual(consecutive(() => true)(100000), 100000);
