import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { codes, discard, dynamic } from "./output/Main/index.js";

deepStrictEqual(codes, [0, 233, 57344, 65535]);

const calls = [];
function read(i) {
  calls.push(i);
  return "π";
}
strictEqual(dynamic(read), 960);
strictEqual(discard(read), 97);
deepStrictEqual(calls, [3, 4]);
throws(() => discard(() => { throw Error("read"); }), /read/);
