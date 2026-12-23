import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const two = Main.Succ(Main.Succ(Main.Zero));
const three = Main.Succ(two);

for (const isEven of [Main.equationEven, Main.whereEven, Main.letEven, Main.even(Main.evenNat)]) {
  assert.equal(isEven(two), true);
  assert.equal(isEven(three), false);
}
