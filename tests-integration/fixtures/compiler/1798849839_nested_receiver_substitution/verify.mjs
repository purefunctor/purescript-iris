import { strictEqual } from "node:assert/strict";
import { alias, conditional, guarded, operand, selected } from "./output/Main/index.js";

const handler = {
  run(n) {
    return this === handler ? n : -n;
  }
};

for (const test of [selected, conditional, guarded, alias]) {
  strictEqual(test(handler), 7);
}

strictEqual(operand(handler), -7);
