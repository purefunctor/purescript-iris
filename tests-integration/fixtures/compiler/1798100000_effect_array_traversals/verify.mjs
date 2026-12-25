import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";
import { marks } from "./output/Main/foreign.js";

const counter = Main.fresh();

const forConstruction = Main.forConstruction(counter)([1, 2, 3]);
deepStrictEqual(marks.splice(0), ["elements", "element 3", "element 2", "element 1"]);
forConstruction();
strictEqual(counter.value, 6);
forConstruction();
strictEqual(counter.value, 12);
deepStrictEqual(marks.splice(0), []);

const seen = [];
const ordered = Main.traverseArgumentOrder((element) => () => seen.push(element))([4, 5]);
deepStrictEqual(marks.splice(0), ["function", "elements"]);
ordered();
deepStrictEqual(seen, [4, 5]);

counter.value = 0;
Main.traverseResults(counter)([1, 2, 3])();
strictEqual(counter.value, 6);
const partial = Main.traversePartial(counter);
partial([10])();
partial([20, 30])();
strictEqual(counter.value, 66);

const sequenced = [];
const sequence = Main.sequenceSaturated([() => sequenced.push("a"), () => sequenced.push("b")]);
sequence();
sequence();
deepStrictEqual(sequenced, ["a", "b", "a", "b"]);

counter.value = 0;
throws(() => Main.forThrows(counter)(), { message: "two" });
strictEqual(counter.value, 1);

counter.value = 0;
Main.forRange(counter)(100_000)();
strictEqual(counter.value, 705_082_704);

strictEqual(Main.stSum([1, 2, 3, 4]), 10);
