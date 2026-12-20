import { deepStrictEqual } from "node:assert/strict";
import { register, run } from "./output/Main/index.js";

const exit = await new Promise(resolve => run(result => () => resolve(result))());
deepStrictEqual(exit, {
  tag: "Succeeded",
  _1: { won: true, lost: false, first: 42, last: 42, late: 42 },
});

let complete;
const events = [];
register(callback => () => { complete = callback; })(value => () => {
  events.push(value, complete());
})();
deepStrictEqual(events, []);
deepStrictEqual(complete(), true);
deepStrictEqual(events, [42, false, 42, false]);
