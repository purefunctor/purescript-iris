import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { append, callbacks, indexed } from "./output/Main/index.js";

deepStrictEqual(append([9, 1]), [9, 1, 3, 7]);
deepStrictEqual(append([]), [3, 7]);
deepStrictEqual(indexed([9, 1]), [9, 10, 1, 30, 7, 5, 8, 17, 18]);

const events = [];
const actions = callbacks((x) => events.push(x));
deepStrictEqual(events, []);
for (const action of actions) {
  strictEqual(action(5), undefined);
  strictEqual(action(1), undefined);
}
deepStrictEqual(events, [5, 1, 6, 2, 7, 3]);
