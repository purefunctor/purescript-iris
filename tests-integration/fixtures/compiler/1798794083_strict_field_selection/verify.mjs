import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { capture, combine, detached, discarded, first, invoke, partial, select, view } from "./output/Main/index.js";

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

seen.length = 0;
const captured = capture(read);
deepStrictEqual(seen, [7]);
strictEqual(captured(2), 16);
strictEqual(captured(5), 19);
deepStrictEqual(seen, [7]);
throws(() => discarded(i => { throw new Error(`read ${i}`); }), /read 9/);
strictEqual(detached(n => ({
  run(x) {
    strictEqual(this, undefined);
    return n - x;
  }
})), -1);
