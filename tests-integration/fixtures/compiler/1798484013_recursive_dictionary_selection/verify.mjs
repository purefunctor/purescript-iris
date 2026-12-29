import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { reduce, repeatStep, sumInts } from "./output/Main/index.js";

const calls = [];
const run = repeatStep({
  get step() {
    calls.push("select");
    return function (value) {
      strictEqual(this, undefined);
      calls.push(value);
      return value + 2;
    };
  }
});

strictEqual(run(0)(5), 5);
const twice = run(2);
deepStrictEqual(calls, []);
strictEqual(twice(1), 5);
deepStrictEqual(calls, ["select", 1, "select", 3]);

calls.length = 0;
const action = reduce({
  combine(x, y) {
    strictEqual(this, undefined);
    calls.push(x);
    return x + y;
  },
  finish() {
    strictEqual(this, undefined);
    calls.push("finish");
    return 3;
  }
})(2)(7);
deepStrictEqual(calls, []);
strictEqual(action(), 3);
deepStrictEqual(calls, ["finish", 7, "finish", 10, "finish"]);

strictEqual(sumInts(100000)(3)(4), 300004);
strictEqual(sumInts(2)(2147483647)(0), -2);
