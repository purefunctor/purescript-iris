import { strictEqual } from "node:assert/strict";
import {
  direct,
  guarded,
  initialLeft,
  initialRight,
  isEven,
  isOdd,
  parityInt,
  seedInt,
  testInt,
  total,
} from "./output/Main/index.js";

strictEqual(direct, 19);
strictEqual(testInt.check(0), 19);
strictEqual(guarded, 4);
strictEqual(initialLeft, 4);
strictEqual(initialRight, 15);
strictEqual(seedInt.seed, 4);
strictEqual(isEven(10), true);
strictEqual(isOdd(7), true);
strictEqual(parityInt.even(3), false);
strictEqual(total, 7);
