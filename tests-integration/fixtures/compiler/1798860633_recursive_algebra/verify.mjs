import { strictEqual, throws } from "node:assert/strict";
import { Fork, Leaf, evaluate } from "./output/Main/index.js";

strictEqual(evaluate(Fork(Leaf(9))(Fork(Leaf(2))(Leaf(5)))), 12);
strictEqual(evaluate(Fork(Leaf(-2147483648))(Leaf(1))), 2147483647);

let right = 0;
throws(() => evaluate({
  tag: "Fork",
  get _1() { throw new Error("left"); },
  get _2() { right++; return Leaf(0); }
}), /left/);
strictEqual(right, 0);
