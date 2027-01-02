import { strictEqual } from "node:assert/strict";
import {
  accessor, combinedTest, computed, computedGuard, computedTest, discard, erased, fallback, fields,
  guarded, nestedArgument, otherInput, section, selected, selectedLater, twoTests, whole, wildcard
} from "./output/Main/index.js";

const handler = {
  other: () => 99,
  run(n) {
    return this === handler ? n : -n;
  }
};

for (const test of [fields, whole, otherInput, guarded, section, discard, wildcard, nestedArgument]) {
  strictEqual(test(0)(true)(handler), 1);
  strictEqual(test(7)(false)(handler), -7);
}

for (const test of [erased, accessor, fallback, computedGuard]) {
  strictEqual(test(0)(true)(handler), 1);
  strictEqual(test(7)(false)(handler), 7);
}

strictEqual(computed(7)(() => false)(handler), 7);
strictEqual(computedTest(handler), 7);
strictEqual(combinedTest(handler), -7);
strictEqual(selected(handler), 7);
strictEqual(selectedLater(7)(false)(handler), -7);
strictEqual(twoTests(7)(handler), -7);
