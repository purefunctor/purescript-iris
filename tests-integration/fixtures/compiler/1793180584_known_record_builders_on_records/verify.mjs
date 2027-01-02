import { deepStrictEqual } from "node:assert/strict";
import * as Record_Builder from "./output/Record.Builder/index.js";
import * as Main from "./output/Main/index.js";

const point = { x: 1, y: 2 };
deepStrictEqual(Main.withZ(3)(point), { x: 1, y: 2, z: 3 });
deepStrictEqual(Main.shifted(point), { x: 2, y: 4 });
deepStrictEqual(Main.insertedThenModified(point), { x: 1, y: 2, z: 6 });
deepStrictEqual(Main.mergedOnto(point), { x: 1, y: 20, z: 30 });
deepStrictEqual(Main.withoutY(point), { x: 1 });
deepStrictEqual(point, { x: 1, y: 2 });

const swap = (record) => ({ x: record.y, y: record.x });
deepStrictEqual(Main.unknownBuilder(swap)(point), { x: 2, y: 1 });
deepStrictEqual(Record_Builder.build(swap)(point), { x: 2, y: 1 });

const reads = [];
const source = Object.freeze({
  get x() { return reads.push("x"); },
  get y() { return reads.push("y"); },
});
deepStrictEqual(Main.shifted(source), { x: 2, y: 4 });
deepStrictEqual(reads, ["x", "y"]);

const color = Object.freeze({ red: 1, green: 3, blue: 7 });
const stages = [];
const observe = f => n => {
  stages.push(n);
  return f(n);
};
const adjust = Main.adjust(observe(n => n + 1))(observe(n => n * 3))(observe(n => n - 2));
deepStrictEqual(adjust(color), { red: 4, green: 10, blue: 22 });
deepStrictEqual(stages, [1, 3, 7, 2, 4, 8, 6, 12, 24]);
