import { deepStrictEqual, strictEqual } from "node:assert/strict";
import {
  applyAdapted, applyAfterCapture, applyAfterDiscard, applyAlias, applyArgument, applyCaptured,
  applyComputed, applyField, applyInside, applyLocal, applyNested, applyPartial, applyProjected,
  applyReturned, invoke, orElse, partial
} from "./output/Main/index.js";

const events = [];
const input = n => {
  events.push(n);
  return n + 1;
};

strictEqual(invoke(x => {
  events.push("start");
  return y => x - y;
})(input), -4);
deepStrictEqual(events, [3, 7, "start"]);

const subtract = partial((x, y) => x - y)(input);
deepStrictEqual(events, [3, 7, "start", 4]);
strictEqual(subtract(2), 3);
strictEqual(subtract(9), -4);
deepStrictEqual(events, [3, 7, "start", 4]);

const curried = { call: x => y => x - y };
strictEqual(applyField(curried), 3);
strictEqual(applyArgument(curried), 3);
strictEqual(applyLocal(() => curried), 3);
strictEqual(applyCaptured(() => curried), 3);
strictEqual(applyInside(() => curried), 3);
strictEqual(applyNested(() => curried), 3);
strictEqual(applyAfterDiscard(curried), 3);
strictEqual(applyAfterCapture(curried), 3);

const uncurried = { call: (x, y) => x - y };
strictEqual(applyComputed(curried.call)(input)(uncurried), -2);
strictEqual(applyProjected(curried.call)(uncurried), -4);
strictEqual(applyAdapted(uncurried), 3);
strictEqual(applyPartial(uncurried), 3);

for (const apply of [applyReturned, applyAlias]) {
  events.length = 0;
  strictEqual(apply(x => y => input(x + y))(uncurried), 3);
  deepStrictEqual(events, [3]);
}

const reject = (pos, _, err) => err(pos + 4);
const accept = (pos, ok) => ok(pos + 1, pos);
const success = (pos, value) => [pos, value];
const failure = pos => [pos];
deepStrictEqual(orElse(reject)(accept)(2, success, failure), [3, 2]);
deepStrictEqual(orElse(reject)(reject)(2, success, failure), [6]);
