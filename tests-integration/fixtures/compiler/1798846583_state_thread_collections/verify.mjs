import { deepStrictEqual, notStrictEqual, strictEqual, throws } from "node:assert/strict";
import { append, build, copy, deferred, empty, prepend, reuse, snapshots, views } from "./output/Main/index.js";

notStrictEqual(empty(), empty());
deepStrictEqual(build(x => x * 2), { first: 6, last: 2 });
deepStrictEqual(prepend(42), [12, 42, 2]);
deepStrictEqual(reuse(4), { left: [4, 9], right: [4] });
deepStrictEqual(views(5), { live: { n: 5 }, frozen: {} });

const input = [7];
deepStrictEqual(snapshots(input), { frozen: [7, 7], cloned: [7, 13], size: 3 });
deepStrictEqual(copy(input), [7, 19]);
deepStrictEqual(input, [7]);
strictEqual(append(x => x + 10)(input), input);
deepStrictEqual(input, [7, 13, 12]);

const values = [];
throws(() => append(x => {
  if (x === 1) throw new Error("stop");
  return x;
})(values), /stop/);
deepStrictEqual(values, [3]);

const reads = [];
const action = deferred(n => {
  reads.push(n);
  return values;
});
deepStrictEqual(reads, [1]);
const first = action();
values.push(7);
const second = action();
deepStrictEqual(reads, [1]);
deepStrictEqual(first, [3]);
deepStrictEqual(second, [3, 7]);
notStrictEqual(second, values);
