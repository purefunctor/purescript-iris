import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { countTable, countWhere, search, skip } from "./output/Main/index.js";

const seen = [];
const count = countWhere(i => {
  seen.push(i);
  return i % 3 === 1;
});
strictEqual(count(0), 0);
strictEqual(count(5), 2);
deepStrictEqual(seen, [1, 2, 3, 4, 5]);
for (const first of [search, skip]) {
  strictEqual(first(() => 0), -1);
  strictEqual(first(i => i), 2);
}
throws(() => countWhere(() => true)(100000), RangeError);
throws(() => countWhere(() => false)(100000), RangeError);
throws(() => countTable(() => false), RangeError);
