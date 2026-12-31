import { deepStrictEqual, strictEqual } from "node:assert/strict";
import * as Inherited from "./output/Inherited/index.js";
import * as Main from "./output/Main/index.js";

for (const module of [Main, Inherited]) {
  const calls = [];
  const distance = module.distance((x) => {
    calls.push(x);
    return x * x;
  });
  const partial = distance(7);
  deepStrictEqual(calls, []);
  strictEqual(partial(4), 33);
  strictEqual(partial(5), 24);
  deepStrictEqual(calls, [7, 4, 7, 5]);

  const select = module.select((x) => {
    calls.push("first");
    return (y) => x * 2 - y;
  })((x) => {
    calls.push("second");
    return x + 3;
  });
  strictEqual(select(8), 5);
  deepStrictEqual(calls.slice(4), ["first", "second"]);
}
strictEqual(Inherited.staged(() => true)(false), false);
strictEqual(Inherited.staged(() => false)(false), true);
strictEqual(Main.inherited, 12);
