import { strictEqual } from "node:assert/strict";
import { alias, conditional, folded, guarded, indirect, operand, selected } from "./output/Main/index.js";

const handler = {
  run(n) {
    return this === handler ? n : -n;
  }
};

for (const test of [selected, conditional, guarded, alias]) {
  strictEqual(test(handler), 7);
}

for (const test of [folded, indirect, operand]) {
  strictEqual(test(handler), -7);
}
