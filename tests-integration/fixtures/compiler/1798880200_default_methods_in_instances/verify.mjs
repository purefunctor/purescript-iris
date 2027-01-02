import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { applyLazy, combined, force, functorLazy, incremented } from "./output/Main/index.js";

const lazy = (value) => () => value;

strictEqual(force(incremented(lazy(4))), 5);
strictEqual(force(combined(lazy(2))(lazy(3))), 5);
strictEqual(force(functorLazy.map((x) => x * 2)(lazy(6))), 12);
strictEqual(force(applyLazy.apply(lazy((x) => x - 1))(lazy(8))), 7);

const calls = [];
const counted = (value) => () => {
  calls.push(value);
  return value;
};
const result = combined(counted(1))(counted(2));
deepStrictEqual(calls, [1, 2]);
strictEqual(force(result), 3);
deepStrictEqual(calls, [1, 2]);
