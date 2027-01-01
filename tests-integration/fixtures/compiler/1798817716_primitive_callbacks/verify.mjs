import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";
import * as Override from "./output/Override/index.js";

deepStrictEqual(Main.ascending, [true, false, false]);
deepStrictEqual(Main.inclusive, [false, true, true]);
deepStrictEqual(Main.descending, [false, true, false]);
deepStrictEqual(Main.overridden, [true, false]);
deepStrictEqual(Main.floating(NaN), [true, true, true]);
strictEqual(Main.partial(3)(7), true);
strictEqual(Main.partial(7)(3), false);

strictEqual(Override.equal(3), true);
strictEqual(Override.equal(4), false);
strictEqual(Override.older(3)(7), 7);
strictEqual(Override.first("z")("a"), "a");

deepStrictEqual(Main.both, [false, false, true]);
deepStrictEqual(Main.either, [true, true, false]);
for (const run of [Main.andThen, Main.orElse]) {
  throws(() => run(() => { throw new Error("strict operand"); }), /strict operand/);
}

const limit = 100000;
strictEqual(Main.lessLoop(limit)(0), limit);
strictEqual(Main.addLoop(limit)(0), -limit);
strictEqual(Main.bothLoop(limit)(0), 7);
let count = 0;
strictEqual(Main.genericLoop(() => { count++; return true; })(limit)(0), 7);
strictEqual(count, limit + 1);

const order = [];
strictEqual(Main.ordered(i => { order.push(i); return i === 2; }), false);
deepStrictEqual(order, [1, 2]);
