import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { count, run, split, strict, token } from "./output/Main/index.js";

strictEqual(count, 18);
strictEqual(strict, 17);
strictEqual(token(0).index, 1);
strictEqual(token(0), token(1));

const seen = [];
strictEqual(split(i => {
  seen.push(i);
  return i * 3;
}), -6);
deepStrictEqual(seen, [1, 2]);
strictEqual(run(0), 3);
strictEqual(run(2), 691);
