import { strictEqual } from "node:assert/strict";
import { computed, erased, fields, guarded, otherInput, whole } from "./output/Main/index.js";

const handler = {
  run(n) {
    return this === handler ? n : -n;
  }
};

for (const fallback of [fields, whole, otherInput, guarded]) {
  strictEqual(fallback(0)(true)(handler), 1);
  strictEqual(fallback(7)(false)(handler), -7);
}

strictEqual(computed(7)(() => false)(handler), 7);
strictEqual(erased(7)(false)(handler), 7);
