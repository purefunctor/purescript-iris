import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import {
  Found, aliased, capture, choose, combine, detached, direct, discarded, first, invoke, partial,
  relayed, select, share, view
} from "./output/Main/index.js";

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

seen.length = 0;
const row = {
  get bias() { return read(1); },
  get run() {
    read(2);
    return function (x) { return this === row ? x : -x; };
  }
};
strictEqual(relayed(row), -7);
strictEqual(aliased(row), -7);
strictEqual(direct(row), 7);
deepStrictEqual(seen, [1, 2, 2, 1, 2]);

seen.length = 0;
deepStrictEqual(choose(read), Found(3));
const shared = share(read);
strictEqual(shared.first, shared.second);
deepStrictEqual(seen, [3, 5, 9]);
throws(() => choose(i => {
  if (i === 5) throw new Error("audit");
  return i;
}), /audit/);
