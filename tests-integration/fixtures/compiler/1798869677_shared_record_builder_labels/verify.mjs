import { deepStrictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const color = Object.freeze({ red: 1, green: 3, blue: 7 });
const stages = [];
const observe = f => n => {
  stages.push(n);
  return f(n);
};
const adjust = Main.adjust(observe(n => n + 1))(observe(n => n * 3))(observe(n => n - 2));
deepStrictEqual(adjust(color), { red: 4, green: 10, blue: 22 });
deepStrictEqual(stages, [1, 3, 7, 2, 4, 8, 6, 12, 24]);
