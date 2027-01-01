import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { discard, dynamic, rendered } from "./output/Main/index.js";

deepStrictEqual(rendered, [
  "42", "42.0", "1.25", "'π'", '"hi"', '"\\1\\&3"', '["one","two"]', "[#7,#8]", "[1,2]"
]);

const calls = [];
function read(i) {
  calls.push(i);
  return i * 2;
}
strictEqual(dynamic(read), "[6,2,10]");
strictEqual(discard(read), "4");
deepStrictEqual(calls, [3, 5, 9]);
throws(() => discard(() => { throw Error("read"); }), /read/);
