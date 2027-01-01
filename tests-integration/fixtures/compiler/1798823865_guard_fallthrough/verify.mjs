import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { classify, fallthrough } from "./output/Main/index.js";

const seen = [];
const stop = i => {
  seen.push(["test", i]);
  return i === 2;
};
const next = i => {
  seen.push(["next", i]);
  return i + 1;
};

strictEqual(fallthrough(stop)(next)(5), 2);
deepStrictEqual(seen, [["test", 0], ["next", 0], ["test", 1], ["next", 1], ["test", 2]]);
seen.length = 0;
strictEqual(classify(stop)(next)(1), 9);
strictEqual(classify(stop)(next)(3), 1);
deepStrictEqual(seen, [["next", 1], ["test", 2], ["next", 3], ["test", 4]]);

seen.length = 0;
const fail = () => { throw new Error("guard"); };
strictEqual(fallthrough(fail)(next)(0), 0);
throws(() => fallthrough(fail)(next)(1), /guard/);
deepStrictEqual(seen, []);
strictEqual(fallthrough(() => false)(i => i + 1)(100000), 100000);
