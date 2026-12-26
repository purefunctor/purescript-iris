import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";
import { marks } from "./output/Main/foreign.js";

const counter = Main.fresh();

const countdown = Main.countdown(counter)(3);
deepStrictEqual(marks.splice(0), ["pure 3"]);
strictEqual(countdown(), 6);
deepStrictEqual(marks.splice(0), ["pure 2", "pure 1", "pure 0"]);
strictEqual(countdown(), 12);
deepStrictEqual(marks.splice(0), ["pure 2", "pure 1", "pure 0"]);

counter.value = 0;
strictEqual(Main.countdown(counter)(100_000)(), 705_082_704);
marks.splice(0);

const store = Main.closures();
Main.capture(store)(3)();
deepStrictEqual(store.value.map((closure) => closure()), [3, 2, 1]);

counter.value = 0;
strictEqual(Main.swap(counter)(1)(2)(3)(), 21);
strictEqual(Main.swap(counter)(1)(2)(4)(), 12);
strictEqual(counter.value, 7);

counter.value = 0;
strictEqual(Main.branches(counter)(4)(), 5);
const failing = Main.branches(counter)(7);
throws(failing, { message: "five" });
strictEqual(counter.value, 7);
throws(failing, { message: "five" });
strictEqual(counter.value, 9);

counter.value = 0;
strictEqual(Main.optionalFrom(counter)(4)(), 10);
