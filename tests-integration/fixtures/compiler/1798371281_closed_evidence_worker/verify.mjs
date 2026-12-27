import assert from "node:assert/strict";
import { capture, direct, escaped, forwarded, partial, records } from "./output/Main/index.js";

assert.deepEqual(direct(2)(7), [2, 7]);
const first = partial(3);
const second = partial(4);
assert.deepEqual(first(8), [3, 8]);
assert.deepEqual(second(9), [4, 9]);
assert.deepEqual(first(5), [3, 5]);
assert.deepEqual(escaped(1)(6), [1, 6]);

const seen = [];
const result = records(n => {
  seen.push(n);
  return n + 10;
});
assert.deepEqual(seen, [2, 7, 12, 3, 8, 13]);
assert.deepEqual(result, [{ n: 22, r: { z: 17 } }, { n: 23, r: { z: 18 } }]);

const captured = capture(3);
assert.deepEqual(captured({ y: 4 }), { n: 3, r: { y: 4 } });
assert.deepEqual(captured({ y: 8 }), { n: 3, r: { y: 8 } });
assert.deepEqual(forwarded(6), { n: 6, r: { z: 6 } });
