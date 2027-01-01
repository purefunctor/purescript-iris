import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { advance, doubleStep, fresh, guarded, shared } from "./output/Main/index.js";

const seen = [];
strictEqual(advance(i => {
  seen.push(i);
  return i === 1 ? { tag: "Just", _1: 3 } : "Nothing";
})(5), 3);
deepStrictEqual(seen, [0, 1, 4]);

let reads = 0;
strictEqual(doubleStep({
  get step() {
    reads++;
    return function (i) {
      strictEqual(this, undefined);
      return i + 1;
    };
  }
})(100000), 50000);
strictEqual(reads, 50000);

for (const count of [shared, fresh, guarded]) {
  let previous;
  let calls = 0;
  function test(i) {
    strictEqual(this.test, test);
    if (i > 0) strictEqual(this === previous, count === shared);
    previous = this;
    strictEqual(i, calls++);
    return i < 40000;
  }
  strictEqual(count(test)(50000), 40000);
  strictEqual(calls, 40001);
}
