import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { advance, read, resumeWith } from "./output/Main/index.js";

const events = [];
const done = (state, value, log) => {
  events.push([state, value, log]);
  return state - value;
};
const action = advance(state => {
  events.push(state);
  return state + 3;
});

const resume = action(undefined, 7, k => k, done);
deepStrictEqual(events, []);
strictEqual(resume(), 3);
strictEqual(resume(), 3);
strictEqual(read(undefined, 2, k => k(), done), 0);
deepStrictEqual(events, [7, [10, 7, undefined], 7, [10, 7, undefined], [2, 2, undefined]]);

strictEqual(resumeWith({ callback(x, y) {
  strictEqual(this, undefined);
  return x + y;
} }), 10);
