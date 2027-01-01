import { deepStrictEqual, throws } from "node:assert/strict";
import { choose, sample } from "./output/Main/index.js";

const seen = [];
const read = i => {
  seen.push(i);
  return 10 * i;
};
deepStrictEqual(sample(read), { values: [70, 12, 30], score: 15 });
deepStrictEqual(choose(read), [20, 40]);
deepStrictEqual(seen, [7, 3, 2, 4]);
throws(() => sample(i => {
  if (i === 3) throw new Error("last element");
  return i;
}), /last element/);
