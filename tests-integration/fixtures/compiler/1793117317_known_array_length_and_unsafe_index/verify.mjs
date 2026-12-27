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
strictEqual(Main.firstOrEmpty([]), "");
strictEqual(Main.firstOrEmpty(values), "a");
