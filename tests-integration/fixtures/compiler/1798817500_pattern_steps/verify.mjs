import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { after, guarded, nested, seeded } from "./output/Main/index.js";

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

throws(() => nested(i => i + 1)(100000), RangeError);
throws(() => after(i => i + 1)(100000), RangeError);
throws(() => guarded(i => i + 1)(100000), RangeError);
throws(() => seeded(100000)(7), RangeError);
