import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { custom, every, some } from "./output/Main/index.js";

for (const [fold, initial] of [[every, true], [some, false]]) {
  const pairs = [];
  const run = fold(x => y => {
    pairs.push([x, y]);
    return x === 1 ? !initial : initial;
  })([1, 2, 3]);
  strictEqual(run([]), initial);
  strictEqual(run([7, 8]), !initial);
  deepStrictEqual(pairs, [[1, 7], [2, 8]]);

  throws(() => fold(x => y => {
    if (x === 2) throw new Error("second pair");
    return !initial;
  })([1, 2])([3, 4, 5]), /second pair/);
}

const log = [];
const predicate = n => { log.push(n); return false; };
const combine = x => y => { log.push(x); return x + y; };
strictEqual(custom(predicate)(combine)([1, 2])([7, 8, 9]), false);
deepStrictEqual(log, [1, 2, 8]);
