import { strictEqual } from "node:assert/strict";
import {
  alias, conditional, folded, guarded, indirect, literalGuard, literalInput, operand, selected
} from "./output/Main/index.js";

const handler = {
  other: () => 99,
  run(n) {
    return this === handler ? n : -n;
  }
};

for (const test of [selected, conditional, guarded, alias, literalGuard, literalInput]) {
  strictEqual(test(handler), 7);
}

for (const test of [folded, indirect, operand]) {
  strictEqual(test(handler), -7);
}
