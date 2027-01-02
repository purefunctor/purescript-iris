import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { concrete, directed, flag, matches, ordered, records, rendered, sequence } from "./output/Main/index.js";

const events = [];
let count = 0;
const run = sequence(() => ++count)((value) => () => events.push(value));
deepStrictEqual(events, []);
strictEqual(run(), undefined);
strictEqual(run(), undefined);
deepStrictEqual(events, [2, 3]);

strictEqual(matches(1)(1)(1), true);
strictEqual(matches(1)(1)(2), false);
strictEqual(matches(1)(2)(2), false);

strictEqual(flag(true), "truefalse");
strictEqual(flag(false), "falsetrue");

strictEqual(records({ value: 1 })({ value: 2 }), "LT");
strictEqual(records({ value: 2 })({ value: 2 }), "EQ");
strictEqual(records({ value: 3 })({ value: 2 }), "GT");

deepStrictEqual(ordered(1)(2.5)("a")("b"), ["EQ", "GT", "LT"]);
strictEqual(rendered([1, 2]), "[1,2,1,2][1,2][[1,2]]");

const pair = concrete(7);
strictEqual(pair._1, 7);
strictEqual(pair._2, "label");

const shownArray = directed({ show: (x) => `<${x}>` })("a")([1, 2]);
strictEqual(shownArray._1, "[<a>]");
deepStrictEqual(shownArray._2, [1, 2]);
