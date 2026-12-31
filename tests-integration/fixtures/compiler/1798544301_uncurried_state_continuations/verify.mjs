import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { advance } from "./output/Main/index.js";

const events = [];
const done = (state, value) => {
  events.push([state, value]);
  return "resumed";
};

strictEqual(advance(done, 7), "resumed");
strictEqual(advance(done, 2147483646), "resumed");
deepStrictEqual(events, [[10, undefined], [-2147483647, undefined]]);
