import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { allMatch, anyMatch, beforeOr, subtractSum, updated, withCase } from "./output/Main/index.js";

const calls = [];
const mark = value => {
  calls.push(value);
  return value;
};

strictEqual(updated(mark)({ value: 10 }), -3);
deepStrictEqual(calls, [0, 1, 2]);

calls.length = 0;
strictEqual(withCase(mark), -6);
deepStrictEqual(calls, [0, 1, 2, 3]);

calls.length = 0;
strictEqual(beforeOr(value => mark(value) === 2)({ value: false }), false);
deepStrictEqual(calls, [0, 1, 2]);

const operands = Array.from({ length: 36 }, (_, index) => index);
calls.length = 0;
strictEqual(subtractSum(mark), -595);
deepStrictEqual(calls, operands.slice(0, 35));

for (const stop of [0, 1, 2, 3, 32, 33, 34, 35, 36]) {
  calls.length = 0;
  strictEqual(allMatch(value => mark(value) !== stop), stop === operands.length);
  deepStrictEqual(calls, operands.slice(0, stop + 1));

  calls.length = 0;
  strictEqual(anyMatch(value => mark(value) === stop), stop < operands.length);
  deepStrictEqual(calls, operands.slice(0, stop + 1));
}
