import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { advance, doubleStep } from "./output/Main/index.js";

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
