import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { run, split } from "./output/Main/index.js";

const seen = [];
strictEqual(split(i => {
  seen.push(i);
  return i * 3;
}), -6);
deepStrictEqual(seen, [1, 2]);
strictEqual(run(0), 3);
strictEqual(run(2), 691);
