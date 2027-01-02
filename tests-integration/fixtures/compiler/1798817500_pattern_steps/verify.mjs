import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { after, alias, guarded, nested, seeded } from "./output/Main/index.js";

const seen = [];
const next = i => {
  seen.push(i);
  return i + 1;
};

strictEqual(nested(next)(2), 2);
deepStrictEqual(seen, [0, 1, 1, 2, 2, 3]);
seen.length = 0;
strictEqual(guarded(next)(2), 2);
deepStrictEqual(seen, [0, 1, 2]);

strictEqual(nested(i => i + 1)(100000), 100000);
strictEqual(after(i => i + 1)(100000), 100001);
strictEqual(guarded(i => i + 1)(100000), 100000);
strictEqual(alias(100000), 100000);
const count = seeded(100000);
strictEqual(count(7), 100007);
strictEqual(count(-2), 99998);
