import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { countTable, countWhere, countWith, search, skip } from "./output/Main/index.js";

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
strictEqual(countWhere(() => true)(100000), 100000);
strictEqual(countWhere(() => false)(100000), 0);
strictEqual(countTable(() => false), 0);
strictEqual(countWith("Nothing")(100000), 100000);
strictEqual(countWith({ tag: "Just", _1: i => i > 5 })(100000), 99995);
