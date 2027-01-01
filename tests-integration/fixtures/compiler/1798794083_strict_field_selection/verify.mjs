import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { combine, first, invoke, partial, select, view } from "./output/Main/index.js";

const seen = [];
const read = i => {
  seen.push(i);
  return i;
};
strictEqual(view({ get value() { return read(7); } }), 7);
strictEqual(first(read), 5);
strictEqual(combine(read), 14);
const add = partial(read);
deepStrictEqual(seen, [7, 5, 9, 2, 8, 1, 6]);
strictEqual(add(2), 3);
strictEqual(add(8), 9);
deepStrictEqual(select(read), { value: 7, config: { limit: 4 } });
deepStrictEqual(seen, [7, 5, 9, 2, 8, 1, 6, 7]);
throws(() => first(i => {
  if (i === 9) throw new Error("second field");
  return i;
}), /second field/);
strictEqual(invoke(n => function (x) { return this.bias + n * x; }), 10);
