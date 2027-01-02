import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { chain, update } from "./output/Main/index.js";

const events = [];
const object = { old: 1 };
const action = update(i => {
  events.push(i);
  return i === 1 ? "next" : "old";
})(i => {
  events.push(i);
  return 42;
})(i => {
  events.push(i);
  return object;
});

deepStrictEqual(events, [1, 2, 3]);
deepStrictEqual(object, { old: 1 });
strictEqual(action(), object);
deepStrictEqual(object, { next: 42 });
object.old = 7;
strictEqual(action(), object);
deepStrictEqual(object, { next: 42 });
deepStrictEqual(events, [1, 2, 3, 4, 4]);

deepStrictEqual(chain(x => x), { b: 1 });
throws(() => chain(() => { throw new Error("stop"); }), /stop/);
