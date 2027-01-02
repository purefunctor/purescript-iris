import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.arrayLength([]), 0);
strictEqual(Main.arrayLength(["a", "b", "c"]), 3);
strictEqual(Main.firstValue(["a", "b", "c"]), "a");
strictEqual(Main.lastValue(["a", "b", "c"]), "c");
strictEqual(Main.firstValue([]), undefined);
strictEqual(Main.lastValue([]), undefined);
strictEqual(Main.indexWith({})(["a", "b"])(1), "b");

let reads = 0;
const values = ["a", "b"];
Object.defineProperty(values, 1, { get: () => String(++reads) });
strictEqual(Main.readTwice(values)(-1), "missing");
strictEqual(Main.readTwice(values)(2), "missing");
values[NaN] = "n";
strictEqual(Main.readTwice(values)(NaN), "nn");
strictEqual(Main.readTwice(values)(1), "11");
strictEqual(reads, 1);

function callback(x) {
  strictEqual(this, undefined);
  return x + 1;
}

strictEqual(Main.callAt([callback])(0), 8);
strictEqual(Main.callPair([function (x, y) {
  strictEqual(this, undefined);
  return x - y;
}])(0), -4);

let accessed = false;
const handlers = {
  get run() {
    strictEqual(accessed, false);
    accessed = true;
    return callback;
  }
};
strictEqual(Main.callKey(handlers)("run")(x => {
  strictEqual(accessed, true);
  return x;
}), 4);

const record = { key: 1 };
const lookup = Main.lookupKey(record);
record.key = 2;
strictEqual(lookup("key"), 2);
