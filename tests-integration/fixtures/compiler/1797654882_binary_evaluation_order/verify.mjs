import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { anyMatch, subtractSum, updated } from "./output/Main/index.js";

const calls = [];
const mark = value => {
  calls.push(value);
  return value;
};

strictEqual(updated(mark)({ value: 10 }), -3);
deepStrictEqual(calls, [0, 1, 2]);

const operands = Array.from({ length: 36 }, (_, index) => index);
calls.length = 0;
strictEqual(subtractSum(mark), -630);
deepStrictEqual(calls, operands);

for (const stop of [0, 1, 2, 3, 34, 35, 36]) {
  calls.length = 0;
  strictEqual(anyMatch(value => mark(value) === stop), stop < operands.length);
  deepStrictEqual(calls, operands.slice(0, stop + 1));
}
