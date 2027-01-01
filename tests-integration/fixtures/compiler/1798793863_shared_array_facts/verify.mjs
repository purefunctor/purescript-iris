import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import {
  choose, inner, lookupCallback, lookupShared, miss, sample, selected, sharedCallback, size
} from "./output/Main/index.js";

const seen = [];
const read = i => {
  seen.push(i);
  return 10 * i;
};
deepStrictEqual(sample(read), { values: [70, 12, 30], score: 15 });
deepStrictEqual(choose(read), [20, 40]);
deepStrictEqual(seen, [7, 3, 2, 4]);
throws(() => sample(i => {
  if (i === 3) throw new Error("last element");
  return i;
}), /last element/);

seen.length = 0;
deepStrictEqual(lookupShared(read), [
  "Nothing", { tag: "Just", _1: 11 }, { tag: "Just", _1: 190 }, "Nothing"
]);
strictEqual(miss(read), "Nothing");
deepStrictEqual(seen, [8, 19, 4, 7]);
throws(() => miss(i => {
  if (i === 7) throw new Error("before miss");
  return i;
}), /before miss/);
strictEqual(selected._1, inner);
deepStrictEqual(size, { tag: "Just", _1: 3 });

const row = {
  run(value) {
    strictEqual(this, undefined);
    return value;
  }
};
strictEqual(lookupCallback(row), 7);
strictEqual(sharedCallback(read)(row), 9);
