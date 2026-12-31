import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { contains, nested, observe, send, skip, twice } from "./output/Main/index.js";

strictEqual(nested(5), 24);
strictEqual(twice(5), 36);

const calls = [];
strictEqual(observe(x => {
  calls.push(x);
  return x;
}), 21);
deepStrictEqual(calls, [7, 2, 5]);

strictEqual(skip(() => { throw new Error(); }), 42);
strictEqual(contains(new Set([16]))(x => x + 3), true);

const events = [];
const target = {
  get emit() {
    events.push("read");
    return function (x, y) {
      strictEqual(this, target);
      return x - y;
    };
  }
};
strictEqual(send(target)(x => {
  events.push(x);
  return x;
}), -4);
deepStrictEqual(events, ["read", 2, 3]);
