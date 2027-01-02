import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { pick } from "./output/Main/index.js";

const seen = [];
const xs = new Proxy([1, 3, 7], {
  get(array, key) {
    seen.push(key);
    return array[key];
  }
});
strictEqual(pick(xs)(1), -3);
deepStrictEqual(seen, ["length", "0", "length", "1", "length", "length", "2"]);
strictEqual(pick([1, 8, 2])(1), 8);
strictEqual(pick(xs)(-1), -6);
strictEqual(pick(xs)(3), -6);
strictEqual(pick([])(0), 0);
throws(() => pick(new Proxy([2, 4], {
  get(array, key) {
    if (key === "1") throw new Error("last");
    return array[key];
  }
}))(-1), /last/);
